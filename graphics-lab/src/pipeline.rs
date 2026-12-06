//! 齐次空间裁剪、透视除法与三角形重心坐标光栅化。
//!
//! 每个三角形先经 MVP 进入裁剪空间，在除以 `w` 之前用六个齐次平面
//! `x±w`、`y±w`、`z±w` 做 Sutherland–Hodgman 裁剪；裁剪后的多边形
//! 扇形拆成若干屏幕空间三角形，再进行背面剔除与 Z-buffer 填充。
//! 单次 `draw_mesh` 只使用栈上的定长多边形缓冲，不会为三角形分配堆内存。

use crate::canvas::Canvas;
use crate::geom3d::Mat4;
use crate::mesh::Mesh;

/// 齐次裁剪平面数量：左右上下近远。
const CLIP_PLANES: usize = 6;
/// 三角形被六个平面裁剪后最多 9 个顶点；留出余量便于安全推入。
const POLY_CAPACITY: usize = 16;
/// 内置调色板按输入三角形编号循环使用。
const DEFAULT_PALETTE: [u32; 6] = [
    0x00FF_796C,
    0x006F_E3A1,
    0x00FF_D166,
    0x0057_D3FF,
    0x00DD_E6F2,
    0x00A7_8BFA,
];

/// 一次网格绘制的开关与投影参数。
#[derive(Clone, Copy, Debug)]
pub struct DrawOptions {
    /// 按 NDC 中的逆时针为正面做背面剔除。
    pub backface_cull: bool,
    /// 矩阵镜像翻转绕序时设为 true，保持原模型正面定义。
    pub flip_winding: bool,
    /// 开启 Z-buffer 比较；关闭时按绘制顺序覆盖。
    pub depth_test: bool,
    /// 从最后一个三角形开始绘制。
    pub reverse_order: bool,
    /// 与调用方投影矩阵一致的近平面距离，用于透视除法的最小 `w` 保护。
    pub near: f64,
    /// 与调用方投影矩阵一致的远平面距离。
    pub far: f64,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            backface_cull: false,
            depth_test: true,
            flip_winding: false,
            reverse_order: false,
            near: 0.1,
            far: 100.0,
        }
    }
}

/// 本次绘制的统计。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawStats {
    /// 裁剪后实际提交给填充阶段的三角形数量；扇形拆分会让它大于输入数。
    pub triangles: usize,
    /// 因背面朝向而被剔除的输入三角形数量。
    pub culled: usize,
}

/// 固定视口尺寸的深度缓冲与三角形光栅化器。
pub struct Rasterizer {
    width: usize,
    height: usize,
    depth: Vec<f64>,
}

impl Rasterizer {
    /// 创建指定视口大小的光栅化器，深度缓冲初始化为无穷远。
    pub fn new(width: usize, height: usize) -> Self {
        let len = width
            .checked_mul(height)
            .unwrap_or_else(|| panic!("光栅化尺寸溢出: {width}x{height}"));
        Self {
            width,
            height,
            depth: vec![f64::INFINITY; len],
        }
    }

    /// 清空深度缓冲；颜色画布不受影响。
    pub fn clear_depth(&mut self) {
        self.depth.fill(f64::INFINITY);
    }

    /// 将一个网格绘制到画布 `(left, top)` 起始的视口中。
    ///
    /// 三角形颜色由内置调色板按输入三角形编号循环分配。
    /// 返回的统计中 `triangles` 按裁剪后的扇形三角形计数。
    pub fn draw_mesh(
        &mut self,
        canvas: &mut Canvas,
        left: i32,
        top: i32,
        mesh: &Mesh,
        mvp: Mat4,
        options: DrawOptions,
    ) -> DrawStats {
        let mut stats = DrawStats::default();
        if self.width == 0 || self.height == 0 || mesh.triangles.is_empty() {
            return stats;
        }

        // 极大/极小的 near/far 不应破坏除法；只把其数量级作为 w 的安全阈值。
        let near_far_scale = options.near.abs().max(options.far.abs());
        let w_epsilon = if near_far_scale.is_finite() {
            (near_far_scale.max(1.0) * f64::EPSILON).min(1e-9)
        } else {
            f64::EPSILON
        };

        let triangle_count = mesh.triangles.len();
        for step in 0..triangle_count {
            let triangle_index = if options.reverse_order {
                triangle_count - 1 - step
            } else {
                step
            };
            let [i0, i1, i2] = mesh.triangles[triangle_index];
            let (Some(&p0), Some(&p1), Some(&p2)) = (
                mesh.vertices.get(i0),
                mesh.vertices.get(i1),
                mesh.vertices.get(i2),
            ) else {
                // 网格被外部直接改坏时跳过，而不是越界 panic。
                continue;
            };

            let clip0 = mvp.apply([p0[0], p0[1], p0[2], 1.0]);
            let clip1 = mvp.apply([p1[0], p1[1], p1[2], 1.0]);
            let clip2 = mvp.apply([p2[0], p2[1], p2[2], 1.0]);
            if !finite4(clip0) || !finite4(clip1) || !finite4(clip2) {
                continue;
            }

            let mut polygon = [[0.0; 4]; POLY_CAPACITY];
            polygon[0] = clip0;
            polygon[1] = clip1;
            polygon[2] = clip2;
            let mut polygon_len = 3;

            if !all_planes_inside(&polygon, polygon_len) {
                let mut scratch = [[0.0; 4]; POLY_CAPACITY];
                for plane in 0..CLIP_PLANES {
                    polygon_len = clip_against_plane(&polygon, polygon_len, plane, &mut scratch);
                    if polygon_len < 3 {
                        break;
                    }
                    polygon[..polygon_len].copy_from_slice(&scratch[..polygon_len]);
                }
            }
            if polygon_len < 3 {
                continue;
            }

            let mut ndc = [[0.0; 3]; POLY_CAPACITY];
            let mut screen = [[0.0; 3]; POLY_CAPACITY];
            let mut valid = true;
            for i in 0..polygon_len {
                let [x, y, z, w] = polygon[i];
                if !w.is_finite() || w <= w_epsilon {
                    valid = false;
                    break;
                }
                let inverse_w = 1.0 / w;
                let nx = x * inverse_w;
                let ny = y * inverse_w;
                let nz = z * inverse_w;
                if !nx.is_finite() || !ny.is_finite() || !nz.is_finite() {
                    valid = false;
                    break;
                }
                ndc[i] = [nx, ny, nz];
                screen[i] = [
                    (nx * 0.5 + 0.5) * self.width as f64,
                    (0.5 - ny * 0.5) * self.height as f64,
                    nz,
                ];
            }
            if !valid {
                continue;
            }

            // 用闭合多边形面积判断朝向；NDC 为 y 向上，正面积即逆时针正面。
            let mut area_ndc = 0.0;
            let mut area_screen = 0.0;
            for i in 0..polygon_len {
                let j = (i + 1) % polygon_len;
                area_ndc += ndc[i][0] * ndc[j][1] - ndc[j][0] * ndc[i][1];
                area_screen += screen[i][0] * screen[j][1] - screen[j][0] * screen[i][1];
            }
            if !area_ndc.is_finite() || !area_screen.is_finite() || area_screen.abs() <= 1e-12 {
                // 面积为零或数值退化，没有可填充的像素。
                continue;
            }
            let front_area = if options.flip_winding {
                -area_ndc
            } else {
                area_ndc
            };
            if options.backface_cull && front_area < 0.0 {
                stats.culled += 1;
                continue;
            }

            let color = DEFAULT_PALETTE[triangle_index % DEFAULT_PALETTE.len()];
            // 凸多边形扇形三角化：裁剪后 n 个顶点产生 n-2 个三角形。
            stats.triangles += polygon_len - 2;
            for i in 1..polygon_len - 1 {
                self.raster_triangle(
                    canvas,
                    left,
                    top,
                    [screen[0], screen[i], screen[i + 1]],
                    color,
                    options.depth_test,
                );
            }
        }
        stats
    }

    fn raster_triangle(
        &mut self,
        canvas: &mut Canvas,
        left: i32,
        top: i32,
        vertices: [[f64; 3]; 3],
        color: u32,
        depth_test: bool,
    ) {
        let [a, b, c] = vertices;
        let area = edge(a, b, c);
        if !area.is_finite() || area.abs() <= 1e-12 {
            return;
        }

        let min_x = a[0].min(b[0]).min(c[0]);
        let max_x = a[0].max(b[0]).max(c[0]);
        let min_y = a[1].min(b[1]).min(c[1]);
        let max_y = a[1].max(b[1]).max(c[1]);
        if !min_x.is_finite() || !max_x.is_finite() || !min_y.is_finite() || !max_y.is_finite() {
            return;
        }

        // 只遍历像素中心可能落入包围盒的行列，再夹到视口内部。
        let last_x = self.width as i64 - 1;
        let last_y = self.height as i64 - 1;
        let x0 = ((min_x - 0.5).ceil() as i64).max(0);
        let x1 = ((max_x - 0.5).floor() as i64).min(last_x);
        let y0 = ((min_y - 0.5).ceil() as i64).max(0);
        let y1 = ((max_y - 0.5).floor() as i64).min(last_y);
        if x0 > x1 || y0 > y1 {
            return;
        }

        let positive = area > 0.0;
        let color = color & 0x00FF_FFFF;

        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                let edge_ab = edge(a, b, [px, py, 0.0]);
                let edge_bc = edge(b, c, [px, py, 0.0]);
                let edge_ca = edge(c, a, [px, py, 0.0]);
                let inside = if positive {
                    edge_ab > 0.0 || (edge_ab == 0.0 && is_top_left(a, b))
                } else {
                    edge_ab < 0.0 || (edge_ab == 0.0 && is_top_left(b, a))
                } && if positive {
                    edge_bc > 0.0 || (edge_bc == 0.0 && is_top_left(b, c))
                } else {
                    edge_bc < 0.0 || (edge_bc == 0.0 && is_top_left(c, b))
                } && if positive {
                    edge_ca > 0.0 || (edge_ca == 0.0 && is_top_left(c, a))
                } else {
                    edge_ca < 0.0 || (edge_ca == 0.0 && is_top_left(a, c))
                };
                if !inside {
                    continue;
                }

                // 三个边函数恰好是顶点 A/B/C 的重心坐标乘以面积。
                let z = (edge_bc * a[2] + edge_ca * b[2] + edge_ab * c[2]) / area;
                if !z.is_finite() {
                    continue;
                }

                let depth_index = y as usize * self.width + x as usize;
                if depth_test {
                    if z >= self.depth[depth_index] {
                        continue;
                    }
                    self.depth[depth_index] = z;
                }

                let canvas_x = left as i64 + x;
                let canvas_y = top as i64 + y;
                if canvas_x < 0
                    || canvas_y < 0
                    || canvas_x >= canvas.width as i64
                    || canvas_y >= canvas.height as i64
                {
                    continue;
                }
                let index = canvas_y as usize * canvas.width + canvas_x as usize;
                if index < canvas.pixels.len() {
                    canvas.pixels[index] = color;
                }
            }
        }
    }
}

fn finite4(value: [f64; 4]) -> bool {
    value.into_iter().all(f64::is_finite)
}

/// 点在六个齐次平面内的有符号距离；非负表示保留。
fn plane_distance(vertex: [f64; 4], plane: usize) -> f64 {
    match plane {
        0 => vertex[0] + vertex[3],
        1 => vertex[3] - vertex[0],
        2 => vertex[1] + vertex[3],
        3 => vertex[3] - vertex[1],
        4 => vertex[2] + vertex[3],
        _ => vertex[3] - vertex[2],
    }
}

fn all_planes_inside(polygon: &[[f64; 4]; POLY_CAPACITY], count: usize) -> bool {
    for vertex in polygon.iter().take(count) {
        for plane in 0..CLIP_PLANES {
            let distance = plane_distance(*vertex, plane);
            if !distance.is_finite() || distance < 0.0 {
                return false;
            }
        }
    }
    true
}

/// 用单个齐次平面对凸多边形做一步 Sutherland–Hodgman 裁剪。
fn clip_against_plane(
    input: &[[f64; 4]; POLY_CAPACITY],
    count: usize,
    plane: usize,
    output: &mut [[f64; 4]; POLY_CAPACITY],
) -> usize {
    if count == 0 {
        return 0;
    }

    let mut output_len = 0;
    let mut previous = input[count - 1];
    let mut previous_distance = plane_distance(previous, plane);
    if !previous_distance.is_finite() {
        return 0;
    }

    for &current in input.iter().take(count) {
        let current_distance = plane_distance(current, plane);
        if !current_distance.is_finite() {
            return 0;
        }
        let previous_inside = previous_distance >= 0.0;
        let current_inside = current_distance >= 0.0;

        if previous_inside != current_inside {
            let denominator = previous_distance - current_distance;
            if !denominator.is_finite() || denominator == 0.0 {
                return 0;
            }
            let t = (previous_distance / denominator).clamp(0.0, 1.0);
            if output_len >= POLY_CAPACITY {
                return 0;
            }
            let intersection = [
                previous[0] + (current[0] - previous[0]) * t,
                previous[1] + (current[1] - previous[1]) * t,
                previous[2] + (current[2] - previous[2]) * t,
                previous[3] + (current[3] - previous[3]) * t,
            ];
            if !finite4(intersection) {
                return 0;
            }
            output[output_len] = intersection;
            output_len += 1;
        }

        if current_inside {
            if output_len >= POLY_CAPACITY {
                return 0;
            }
            output[output_len] = current;
            output_len += 1;
        }

        previous = current;
        previous_distance = current_distance;
    }
    output_len
}

/// 屏幕空间有符号边函数；A、B、P 共线时为零。
fn edge(a: [f64; 3], b: [f64; 3], p: [f64; 3]) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// 屏幕坐标 y 向下；对正向多边形，向上或向右的边归当前三角形所有。
fn is_top_left(a: [f64; 3], b: [f64; 3]) -> bool {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    dy < 0.0 || (dy == 0.0 && dx > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(backface_cull: bool, depth_test: bool, reverse_order: bool) -> DrawOptions {
        DrawOptions {
            backface_cull,
            flip_winding: false,
            depth_test,
            reverse_order,
            near: 0.1,
            far: 100.0,
        }
    }

    fn triangle_mesh(vertices: Vec<[f64; 3]>, triangle: [usize; 3]) -> Mesh {
        Mesh {
            vertices,
            triangles: vec![triangle],
        }
    }

    fn center(canvas: &Canvas) -> u32 {
        canvas.pixels[(canvas.height / 2) * canvas.width + canvas.width / 2]
    }

    #[test]
    fn winding_controls_backface_culling() {
        let vertices = vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.0, 0.5, 0.0]];
        let mut front = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut front,
            0,
            0,
            &triangle_mesh(vertices.clone(), [0, 1, 2]),
            Mat4::IDENTITY,
            options(true, true, false),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 1,
                culled: 0
            }
        );
        assert_eq!(center(&front), DEFAULT_PALETTE[0]);

        let mut back = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut back,
            0,
            0,
            &triangle_mesh(vertices.clone(), [0, 2, 1]),
            Mat4::IDENTITY,
            options(true, true, false),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 0,
                culled: 1
            }
        );
        assert_eq!(center(&back), 0);

        // 关闭背面剔除后，同一个顺时针三角形应当可以填充。
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut back,
            0,
            0,
            &triangle_mesh(vertices, [0, 2, 1]),
            Mat4::IDENTITY,
            options(false, true, false),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 1,
                culled: 0
            }
        );
        assert_eq!(center(&back), DEFAULT_PALETTE[0]);
    }

    #[test]
    fn mirrored_front_face_remains_visible_when_culling_is_enabled() {
        let mesh = triangle_mesh(
            vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.0, 0.5, 0.0]],
            [0, 1, 2],
        );
        let mut canvas = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        let mut draw = options(true, true, false);
        draw.flip_winding = true;
        let stats = rasterizer.draw_mesh(&mut canvas, 0, 0, &mesh, Mat4::reflect(0), draw);

        assert_eq!(stats.culled, 0);
        assert_eq!(stats.triangles, 1);
        assert_eq!(center(&canvas), DEFAULT_PALETTE[0]);
    }

    #[test]
    fn adjacent_triangles_have_order_independent_shared_edges() {
        let mesh = Mesh {
            vertices: vec![[-1., 1., 0.], [1., 1., 0.], [1., -1., 0.], [-1., -1., 0.]],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        };
        let mut forward = Canvas::new(16, 16);
        let mut reversed = Canvas::new(16, 16);
        let mut first = Rasterizer::new(16, 16);
        let mut second = Rasterizer::new(16, 16);
        first.draw_mesh(
            &mut forward,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(false, true, false),
        );
        second.draw_mesh(
            &mut reversed,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(false, true, true),
        );

        assert_eq!(forward.pixels, reversed.pixels);
        assert!(forward
            .pixels
            .iter()
            .any(|&pixel| pixel == DEFAULT_PALETTE[0]));
        assert!(forward
            .pixels
            .iter()
            .any(|&pixel| pixel == DEFAULT_PALETTE[1]));
    }

    #[test]
    fn near_plane_clips_instead_of_dropping_the_triangle() {
        // 两个顶点位于 z=-1 近平面之外，只有顶点 C 在裁剪体内。
        let mesh = triangle_mesh(
            vec![[-0.5, -0.5, -2.0], [0.5, -0.5, -2.0], [0.0, 0.5, -0.2]],
            [0, 1, 2],
        );
        let mut canvas = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut canvas,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(false, true, false),
        );

        assert_eq!(stats.culled, 0);
        assert!(stats.triangles >= 1);
        assert!(canvas
            .pixels
            .iter()
            .any(|&pixel| pixel == DEFAULT_PALETTE[0]));

        // 完全位于近平面之外的三角形不应产生片元。
        let beyond = triangle_mesh(
            vec![[-0.5, -0.5, -2.0], [0.5, -0.5, -2.0], [0.0, 0.5, -3.0]],
            [0, 1, 2],
        );
        let stats = rasterizer.draw_mesh(
            &mut canvas,
            0,
            0,
            &beyond,
            Mat4::IDENTITY,
            options(false, true, false),
        );
        assert_eq!(stats, DrawStats::default());
    }

    #[test]
    fn perspective_near_plane_renders_the_visible_part() {
        let mesh = Mesh {
            vertices: vec![[-1.0, -1.0, -2.0], [1.0, -1.0, -2.0], [0.0, 1.0, -0.05]],
            triangles: vec![[0, 1, 2]],
        };
        let mut canvas = Canvas::new(32, 32);
        let mut rasterizer = Rasterizer::new(32, 32);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut canvas,
            0,
            0,
            &mesh,
            Mat4::perspective(std::f64::consts::FRAC_PI_2, 1.0, 0.1, 100.0),
            options(false, true, false),
        );
        assert!(stats.triangles >= 1);
        assert!(canvas
            .pixels
            .iter()
            .any(|&pixel| pixel == DEFAULT_PALETTE[0]));
    }

    #[test]
    fn reverse_order_changes_painter_overlap() {
        let mesh = triangle_mesh(
            vec![[-0.8, -0.8, 0.0], [0.8, -0.8, 0.0], [0.0, 0.8, 0.0]],
            // 同一个三角形绘制两次，颜色由输入三角形编号决定。
            [0, 1, 2],
        );
        let mesh = Mesh {
            triangles: vec![[0, 1, 2], [0, 1, 2]],
            ..mesh
        };

        let mut normal = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut normal,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(true, false, false),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 2,
                culled: 0
            }
        );
        assert_eq!(center(&normal), DEFAULT_PALETTE[1]);

        let mut reversed = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut reversed,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(true, false, true),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 2,
                culled: 0
            }
        );
        assert_eq!(center(&reversed), DEFAULT_PALETTE[0]);
    }

    #[test]
    fn depth_test_keeps_the_nearer_triangle() {
        let mesh = Mesh {
            vertices: vec![
                [-0.8, -0.8, 0.5],
                [0.8, -0.8, 0.5],
                [0.0, 0.8, 0.5],
                [-0.8, -0.8, -0.5],
                [0.8, -0.8, -0.5],
                [0.0, 0.8, -0.5],
            ],
            triangles: vec![[3, 4, 5], [0, 1, 2]],
        };
        let mut canvas = Canvas::new(16, 16);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        let stats = rasterizer.draw_mesh(
            &mut canvas,
            0,
            0,
            &mesh,
            Mat4::IDENTITY,
            options(false, true, false),
        );
        assert_eq!(
            stats,
            DrawStats {
                triangles: 2,
                culled: 0
            }
        );
        // 先画的近三角形（z=-0.5）应挡住后画的远三角形（z=0.5）。
        assert_eq!(center(&canvas), DEFAULT_PALETTE[0]);
    }

    #[test]
    fn viewport_offset_moves_the_rasterized_image() {
        let mesh = triangle_mesh(
            vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.0, 0.5, 0.0]],
            [0, 1, 2],
        );
        let mut canvas = Canvas::new(32, 32);
        let mut rasterizer = Rasterizer::new(16, 16);
        rasterizer.clear_depth();
        rasterizer.draw_mesh(
            &mut canvas,
            16,
            8,
            &mesh,
            Mat4::IDENTITY,
            options(true, true, false),
        );
        assert_eq!(canvas.pixels[8 * 32 + 8], 0);
        assert_eq!(canvas.pixels[(8 + 8) * 32 + (16 + 8)], DEFAULT_PALETTE[0]);
    }
}
