//! 齐次空间裁剪、透视除法与三角形重心坐标光栅化。
//!
//! 每帧对每个三角形执行固定顺序：
//! 模型 → 观察 → 投影 → 六平面齐次裁剪 → 透视除法 → 视口映射
//! → 背面判定 → Z-buffer 深度测试 → 属性插值/着色。
//! 裁剪发生在除以 `w` 之前，因此近平面后的顶点不会被错误地翻转；
//! 属性在屏幕空间按 `1/w` 透视校正，深度则直接插值 `z/w`。
//!
//! 着色支持均匀（每个三角形一次）、平滑（顶点着色后插值）与 Phong
//! （逐像素插值法线）三种模式；纹理支持颜色、几何（法线扰动）、环境与 PNG 图片。

use crate::geometry::geom3d::{cross, Mat4};
use crate::model::mesh::Mesh;
use crate::render::canvas::Canvas;
use crate::render::shade::{self, Light, Material, Shading, Texture};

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

/// 一次网格绘制的开关、材质、光源与相机。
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
    /// 着色方式；`Off` 保留调色板纯色，用于旧页面。
    pub shading: Shading,
    /// 纹理方式。
    pub texture: Texture,
    pub material: Material,
    pub light: Light,
    /// 世界空间相机位置，用于镜面反射与环境映射。
    pub camera: [f64; 3],
    /// 模型矩阵；世界坐标与法线由它计算，`mvp` 参数仍负责裁剪。
    pub model: Mat4,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            backface_cull: false,
            flip_winding: false,
            depth_test: true,
            reverse_order: false,
            near: 0.1,
            far: 100.0,
            shading: Shading::Off,
            texture: Texture::None,
            material: Material::default(),
            light: Light::default(),
            camera: [0.0, 0.0, 0.0],
            model: Mat4::IDENTITY,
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

/// 裁剪多边形顶点：裁剪坐标与着色所需的顶点属性一起插值。
#[derive(Clone, Copy, Default)]
struct PolyVertex {
    clip: [f64; 4],
    world: [f64; 3],
    normal: [f64; 3],
    uv: [f64; 2],
}

/// 一次扇形三角形的屏幕坐标、透视权重、顶点属性与可选纯色。
#[derive(Clone, Copy, Default)]
struct TriangleDraw {
    screen: [[f64; 3]; 3],
    inverse_ws: [f64; 3],
    attributes: [PolyVertex; 3],
    flat_color: Option<u32>,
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
    /// 关闭着色时三角形颜色由内置调色板按输入三角形编号循环分配；
    /// 开启着色时颜色来自 `options.material` / `options.texture` / `options.light`。
    /// 返回的统计中 `triangles` 按裁剪后的扇形三角形计数。
    /// 实现思路：
    /// Rasterizer 保存视口宽高和 depth: Vec<f64> 深度缓冲，初始化为 f64::INFINITY。
    /// 对每个三角形：三个顶点用模型矩阵变到世界空间，用边的叉积算面法线；顶点法线用 normal_matrix 变换并归一化；用 mvp 把顶点变到齐次裁剪空间 [x, y, z, w]。
    /// 齐次裁剪：如果三个顶点不满足六个平面 x±w、y±w、z±w 的内侧条件，就进入 Sutherland-Hodgman 裁剪。plane_distance 返回点在某个平面的有符号距离，>= 0 表示在内侧；边和平面相交时用 t = d_prev / (d_prev - d_cur) 求交点，lerp_vertex 同时插值 clip、world、normal、uv。裁剪后的凸多边形再用第 0 个顶点扇形拆成三角形。
    /// 透视除法：检查 w 有限且大于阈值，然后 inverse_w = 1 / w，x/w、y/w、z/w 得到 NDC；屏幕坐标 sx = (nx * 0.5 + 0.5) * width、sy = (0.5 - ny * 0.5) * height，同时保留 inverse_w 给后面属性插值。
    /// 背面剔除：算 NDC 下有向面积 area_ndc，逆时针为正面；如果变换里有奇数次镜像，用 flip_winding 把面积取反。backface_cull && front_area < 0 就跳过这个三角形。
    /// 光栅化三角形：求包围盒后，对每个像素中心算三个边函数，除以总面积得到重心坐标权重。边界用 is_top_left 的 top-left 规则保证相邻三角形共享边只填一次、和绘制顺序无关。
    /// 消隐：屏幕空间的深度 z 直接线性插值，因为透视除法后它对 x/y 是仿射的；开启 depth_test 时，z >= depth[index] 就丢弃，否则更新深度和颜色。
    /// 透视校正插值：属性不能直接按屏幕重心坐标插值，代码先算 inverse_w = Σ λ_i / w_i，再算 attr = (Σ λ_i * attr_i / w_i) / inverse_w，这样远处纹理和法线不会扭曲。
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
        let normal_matrix = options.model.normal_matrix();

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

            // 先把三个顶点变换到世界空间：位置用模型矩阵，法线用逆转置矩阵。
            // 面法线由世界空间两条边的叉积得到，作为缺少顶点法线时的回退。
            let world = [p0, p1, p2].map(|p| {
                let w = options.model.apply([p[0], p[1], p[2], 1.0]);
                [w[0], w[1], w[2]]
            });
            let face_normal = normalize_or(
                cross(
                    [
                        world[1][0] - world[0][0],
                        world[1][1] - world[0][1],
                        world[1][2] - world[0][2],
                    ],
                    [
                        world[2][0] - world[0][0],
                        world[2][1] - world[0][1],
                        world[2][2] - world[0][2],
                    ],
                ),
                [0.0, 1.0, 0.0],
            );

            let indices = [i0, i1, i2];
            let uvs = indices.map(|index| mesh.uvs.get(index).copied().unwrap_or([0.0, 0.0]));
            let mut polygon = [PolyVertex::default(); POLY_CAPACITY];
            for corner in 0..3 {
                let index = indices[corner];
                let normal = mesh
                    .normals
                    .get(index)
                    .copied()
                    .map(|normal| {
                        normalize_or(
                            [
                                normal_matrix[0][0] * normal[0]
                                    + normal_matrix[0][1] * normal[1]
                                    + normal_matrix[0][2] * normal[2],
                                normal_matrix[1][0] * normal[0]
                                    + normal_matrix[1][1] * normal[1]
                                    + normal_matrix[1][2] * normal[2],
                                normal_matrix[2][0] * normal[0]
                                    + normal_matrix[2][1] * normal[1]
                                    + normal_matrix[2][2] * normal[2],
                            ],
                            face_normal,
                        )
                    })
                    .unwrap_or(face_normal);
                let point = [p0, p1, p2][corner];
                polygon[corner] = PolyVertex {
                    clip: mvp.apply([point[0], point[1], point[2], 1.0]),
                    world: world[corner],
                    normal,
                    uv: uvs[corner],
                };
            }
            if !finite4(polygon[0].clip) || !finite4(polygon[1].clip) || !finite4(polygon[2].clip) {
                continue;
            }

            let mut polygon_len = 3;
            // 六个平面是 x≥−w、x≤w、y≥−w、y≤w、z≥−w、z≤w；
            // 只要有一个顶点在平面外，就用 Sutherland–Hodgman 逐平面裁成凸多边形。
            // 全部在内是常见快速路径，省去分配与插值。
            if !all_planes_inside(&polygon, polygon_len) {
                let mut scratch = [PolyVertex::default(); POLY_CAPACITY];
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

            let mut screen = [[0.0; 3]; POLY_CAPACITY];
            let mut inverse_ws = [0.0; POLY_CAPACITY];
            let mut valid = true;
            for i in 0..polygon_len {
                let [x, y, z, w] = polygon[i].clip;
                if !w.is_finite() || w <= w_epsilon {
                    valid = false;
                    break;
                }
                // 透视除法得到 NDC；x/y 从 [-1,1] 映射到视口，
                // y 取反是因为屏幕坐标向下。1/w 留到属性插值时做透视校正。
                let inverse_w = 1.0 / w;
                let nx = x * inverse_w;
                let ny = y * inverse_w;
                let nz = z * inverse_w;
                if !nx.is_finite() || !ny.is_finite() || !nz.is_finite() {
                    valid = false;
                    break;
                }
                screen[i] = [
                    (nx * 0.5 + 0.5) * self.width as f64,
                    (0.5 - ny * 0.5) * self.height as f64,
                    nz,
                ];
                inverse_ws[i] = inverse_w;
            }
            if !valid {
                continue;
            }

            // 用闭合多边形面积判断朝向；NDC 为 y 向上，正面积即逆时针正面。
            // screen 面积用于识别投影后退化（面积接近 0）的三角形。
            let mut area_ndc = 0.0;
            let mut area_screen = 0.0;
            let ndc = polygon.map(|vertex| {
                let w = vertex.clip[3];
                [vertex.clip[0] / w, vertex.clip[1] / w, vertex.clip[2] / w]
            });
            for i in 0..polygon_len {
                let j = (i + 1) % polygon_len;
                area_ndc += ndc[i][0] * ndc[j][1] - ndc[j][0] * ndc[i][1];
                area_screen += screen[i][0] * screen[j][1] - screen[j][0] * screen[i][1];
            }
            if !area_ndc.is_finite() || !area_screen.is_finite() || area_screen.abs() <= 1e-12 {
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

            let flat_color = match options.shading {
                Shading::Off => Some(DEFAULT_PALETTE[triangle_index % DEFAULT_PALETTE.len()]),
                Shading::Flat => {
                    let centroid = [
                        (world[0][0] + world[1][0] + world[2][0]) / 3.0,
                        (world[0][1] + world[1][1] + world[2][1]) / 3.0,
                        (world[0][2] + world[1][2] + world[2][2]) / 3.0,
                    ];
                    let average_uv = [
                        (uvs[0][0] + uvs[1][0] + uvs[2][0]) / 3.0,
                        (uvs[0][1] + uvs[1][1] + uvs[2][1]) / 3.0,
                    ];
                    Some(shade::to_u32(shade::surface(
                        face_normal,
                        centroid,
                        options.camera,
                        average_uv,
                        options.material,
                        options.texture,
                        options.light,
                    )))
                }
                Shading::Gouraud | Shading::Phong => None,
            };

            // 凸多边形扇形三角化：以第 0 个顶点为公共点，n 个顶点产生 n-2 个三角形。
            // 裁剪只增加顶点、不改变凸性，因此扇形不会越过原多边形。
            stats.triangles += polygon_len - 2;
            for i in 1..polygon_len - 1 {
                self.raster_triangle(
                    canvas,
                    left,
                    top,
                    TriangleDraw {
                        screen: [screen[0], screen[i], screen[i + 1]],
                        inverse_ws: [inverse_ws[0], inverse_ws[i], inverse_ws[i + 1]],
                        attributes: [polygon[0], polygon[i], polygon[i + 1]],
                        flat_color,
                    },
                    options,
                );
            }
        }
        stats
    }

    /// 光栅化一个屏幕三角形：包围盒扫描、top-left 边界规则、Z-buffer、
    /// 透视校正插值和逐像素着色都在这里完成。
    fn raster_triangle(
        &mut self,
        canvas: &mut Canvas,
        left: i32,
        top: i32,
        triangle: TriangleDraw,
        options: DrawOptions,
    ) {
        let TriangleDraw {
            screen: [a, b, c],
            inverse_ws,
            attributes,
            flat_color,
        } = triangle;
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
        // 法线贴图需要切线空间；根据三角形世界坐标与 UV 导数求 TBN。
        // 其余纹理模式不需要这组额外计算，避免每帧无谓开销。
        let normal_texture_mode = matches!(options.texture, Texture::Pbr | Texture::VasePbr);
        let (tangent, bitangent) = if normal_texture_mode {
            tangent_basis(&attributes)
        } else {
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
        };
        let vertex_colors = if options.shading == Shading::Gouraud {
            Some(attributes.map(|attribute| {
                let normal = if normal_texture_mode {
                    shade::normal_map_normal(
                        attribute.normal,
                        tangent,
                        bitangent,
                        attribute.uv,
                        options.texture,
                    )
                } else {
                    attribute.normal
                };
                shade::surface(
                    normal,
                    attribute.world,
                    options.camera,
                    attribute.uv,
                    options.material,
                    options.texture,
                    options.light,
                )
            }))
        } else {
            None
        };

        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                // 三个边函数是有符号面积的两倍；除以总面积后就是重心坐标
                // λ_a、λ_b、λ_c。点在三角形内部等价于三个 λ 同号。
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
                // 屏幕空间的 z 已经过透视除法，是 x/y 的仿射函数，
                // 所以直接线性插值即可作为深度值；越小越靠近相机。
                let z = (edge_bc * a[2] + edge_ca * b[2] + edge_ab * c[2]) / area;
                if !z.is_finite() {
                    continue;
                }

                let depth_index = y as usize * self.width + x as usize;
                if options.depth_test {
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
                if index >= canvas.pixels.len() {
                    continue;
                }

                if let Some(color) = flat_color {
                    canvas.pixels[index] = color & 0x00FF_FFFF;
                    continue;
                }

                // 透视校正：先插值 1/w 与 attribute/w，再除以插值后的 1/w。
                // 公式为 attr = (Σ λ_i attr_i / w_i) / (Σ λ_i / w_i)，
                // 这样屏幕空间线性插值不会让远处纹理出现拉伸/扭曲。
                let weight_a = edge_bc / area;
                let weight_b = edge_ca / area;
                let weight_c = edge_ab / area;
                let inverse_w =
                    weight_a * inverse_ws[0] + weight_b * inverse_ws[1] + weight_c * inverse_ws[2];
                if !inverse_w.is_finite() || inverse_w <= 0.0 {
                    continue;
                }
                let inverse = 1.0 / inverse_w;
                let attribute = |values: [[f64; 3]; 3]| -> [f64; 3] {
                    let weighted = [
                        weight_a * inverse_ws[0] * values[0][0]
                            + weight_b * inverse_ws[1] * values[1][0]
                            + weight_c * inverse_ws[2] * values[2][0],
                        weight_a * inverse_ws[0] * values[0][1]
                            + weight_b * inverse_ws[1] * values[1][1]
                            + weight_c * inverse_ws[2] * values[2][1],
                        weight_a * inverse_ws[0] * values[0][2]
                            + weight_b * inverse_ws[1] * values[1][2]
                            + weight_c * inverse_ws[2] * values[2][2],
                    ];
                    weighted.map(|value| value * inverse)
                };
                let uv = {
                    let u = (weight_a * inverse_ws[0] * attributes[0].uv[0]
                        + weight_b * inverse_ws[1] * attributes[1].uv[0]
                        + weight_c * inverse_ws[2] * attributes[2].uv[0])
                        * inverse;
                    let v = (weight_a * inverse_ws[0] * attributes[0].uv[1]
                        + weight_b * inverse_ws[1] * attributes[1].uv[1]
                        + weight_c * inverse_ws[2] * attributes[2].uv[1])
                        * inverse;
                    [u, v]
                };

                let color = if let Some(colors) = vertex_colors {
                    let color = std::array::from_fn(|channel| {
                        (weight_a * inverse_ws[0] * colors[0][channel]
                            + weight_b * inverse_ws[1] * colors[1][channel]
                            + weight_c * inverse_ws[2] * colors[2][channel])
                            * inverse
                    });
                    shade::to_u32(color)
                } else {
                    let mut normal = attribute([
                        attributes[0].normal,
                        attributes[1].normal,
                        attributes[2].normal,
                    ]);
                    if normal_texture_mode {
                        normal = shade::normal_map_normal(
                            normal,
                            tangent,
                            bitangent,
                            uv,
                            options.texture,
                        );
                    }
                    shade::to_u32(shade::surface(
                        normal,
                        attribute([
                            attributes[0].world,
                            attributes[1].world,
                            attributes[2].world,
                        ]),
                        options.camera,
                        uv,
                        options.material,
                        options.texture,
                        options.light,
                    ))
                };
                canvas.pixels[index] = color;
            }
        }
    }
}

/// 由三角形世界坐标与 UV 导数构造切线/副切线。
fn tangent_basis(attributes: &[PolyVertex; 3]) -> ([f64; 3], [f64; 3]) {
    let edge1 = [
        attributes[1].world[0] - attributes[0].world[0],
        attributes[1].world[1] - attributes[0].world[1],
        attributes[1].world[2] - attributes[0].world[2],
    ];
    let edge2 = [
        attributes[2].world[0] - attributes[0].world[0],
        attributes[2].world[1] - attributes[0].world[1],
        attributes[2].world[2] - attributes[0].world[2],
    ];
    let duv1 = [
        attributes[1].uv[0] - attributes[0].uv[0],
        attributes[1].uv[1] - attributes[0].uv[1],
    ];
    let duv2 = [
        attributes[2].uv[0] - attributes[0].uv[0],
        attributes[2].uv[1] - attributes[0].uv[1],
    ];
    let determinant = duv1[0] * duv2[1] - duv2[0] * duv1[1];
    if determinant.abs() > 1e-12 {
        let inverse = 1.0 / determinant;
        let tangent = [
            (edge1[0] * duv2[1] - edge2[0] * duv1[1]) * inverse,
            (edge1[1] * duv2[1] - edge2[1] * duv1[1]) * inverse,
            (edge1[2] * duv2[1] - edge2[2] * duv1[1]) * inverse,
        ];
        let bitangent = [
            (edge2[0] * duv1[0] - edge1[0] * duv2[0]) * inverse,
            (edge2[1] * duv1[0] - edge1[1] * duv2[0]) * inverse,
            (edge2[2] * duv1[0] - edge1[2] * duv2[0]) * inverse,
        ];
        return (
            normalize_or(tangent, [1.0, 0.0, 0.0]),
            normalize_or(bitangent, [0.0, 1.0, 0.0]),
        );
    }
    let normal = normalize_or(
        cross(edge1, edge2),
        normalize_or(attributes[0].normal, [0.0, 1.0, 0.0]),
    );
    let helper = if normal[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let tangent = normalize_or(cross(helper, normal), [1.0, 0.0, 0.0]);
    (
        tangent,
        normalize_or(cross(normal, tangent), [0.0, 1.0, 0.0]),
    )
}

/// 四个齐次分量都是有限值时返回 true。
fn finite4(value: [f64; 4]) -> bool {
    value.into_iter().all(f64::is_finite)
}

/// 点在六个齐次平面内的有符号距离；非负表示保留。
///
/// 六个平面分别是 `x+w`、`w-x`、`y+w`、`w-y`、`z+w`、`w-z`。
/// 对三角形内部点，这些距离都是 w 的线性函数，因此可以直接插值求交点。
fn plane_distance(vertex: &PolyVertex, plane: usize) -> f64 {
    match plane {
        0 => vertex.clip[0] + vertex.clip[3],
        1 => vertex.clip[3] - vertex.clip[0],
        2 => vertex.clip[1] + vertex.clip[3],
        3 => vertex.clip[3] - vertex.clip[1],
        4 => vertex.clip[2] + vertex.clip[3],
        _ => vertex.clip[3] - vertex.clip[2],
    }
}

/// 快速路径：多边形所有顶点都在六个裁剪平面内侧时无需逐平面裁剪。
fn all_planes_inside(polygon: &[PolyVertex; POLY_CAPACITY], count: usize) -> bool {
    for vertex in polygon.iter().take(count) {
        for plane in 0..CLIP_PLANES {
            let distance = plane_distance(vertex, plane);
            if !distance.is_finite() || distance < 0.0 {
                return false;
            }
        }
    }
    true
}

/// 用单个齐次平面对凸多边形做一步 Sutherland–Hodgman 裁剪。
fn clip_against_plane(
    input: &[PolyVertex; POLY_CAPACITY],
    count: usize,
    plane: usize,
    output: &mut [PolyVertex; POLY_CAPACITY],
) -> usize {
    if count == 0 {
        return 0;
    }

    let mut output_len = 0;
    let mut previous = input[count - 1];
    let mut previous_distance = plane_distance(&previous, plane);
    if !previous_distance.is_finite() {
        return 0;
    }

    for &current in input.iter().take(count) {
        let current_distance = plane_distance(&current, plane);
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
            // 距离沿边线性变化：d(t)=d_prev+t(d_cur-d_prev)，
            // 令 d(t)=0 得 t=d_prev/(d_prev-d_cur)，再用同一条边插值属性。
            let t = (previous_distance / denominator).clamp(0.0, 1.0);
            if output_len >= POLY_CAPACITY {
                return 0;
            }
            output[output_len] = lerp_vertex(previous, current, t);
            if !finite4(output[output_len].clip) {
                return 0;
            }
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

/// 在裁剪边上按参数 `t` 线性插值齐次坐标、世界坐标、法线与 UV。
fn lerp_vertex(a: PolyVertex, b: PolyVertex, t: f64) -> PolyVertex {
    let lerp = |x: f64, y: f64| x + (y - x) * t;
    PolyVertex {
        clip: std::array::from_fn(|i| lerp(a.clip[i], b.clip[i])),
        world: std::array::from_fn(|i| lerp(a.world[i], b.world[i])),
        normal: std::array::from_fn(|i| lerp(a.normal[i], b.normal[i])),
        uv: std::array::from_fn(|i| lerp(a.uv[i], b.uv[i])),
    }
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

/// 归一化三维向量；长度为零或非有限时使用 `fallback`。
fn normalize_or(vector: [f64; 3], fallback: [f64; 3]) -> [f64; 3] {
    let length = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    if length.is_finite() && length > 1e-12 {
        vector.map(|value| value / length)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(backface_cull: bool, depth_test: bool, reverse_order: bool) -> DrawOptions {
        DrawOptions {
            backface_cull,
            depth_test,
            reverse_order,
            ..DrawOptions::default()
        }
    }

    fn triangle_mesh(vertices: Vec<[f64; 3]>, triangle: [usize; 3]) -> Mesh {
        Mesh {
            vertices,
            triangles: vec![triangle],
            ..Mesh::default()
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
            ..Mesh::default()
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
            ..Mesh::default()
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
            ..Mesh::default()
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

    fn lit_scene() -> (Mesh, Mat4, [f64; 3]) {
        let sphere = Mesh::sphere(24, 12);
        let eye = [0.0, 0.0, 4.0];
        let view_projection = Mat4::perspective(std::f64::consts::FRAC_PI_2, 1.0, 0.1, 100.0)
            * Mat4::look_at(eye, [0.0, 0.0, 0.0]);
        (sphere, view_projection, eye)
    }

    fn render_lit(shading: Shading, texture: Texture) -> Vec<u32> {
        let (mesh, view_projection, eye) = lit_scene();
        let mut canvas = Canvas::new(48, 48);
        let mut rasterizer = Rasterizer::new(48, 48);
        rasterizer.clear_depth();
        rasterizer.draw_mesh(
            &mut canvas,
            0,
            0,
            &mesh,
            view_projection,
            DrawOptions {
                backface_cull: true,
                shading,
                texture,
                camera: eye,
                ..DrawOptions::default()
            },
        );
        canvas.pixels
    }

    #[test]
    fn shading_modes_produce_distinct_lighting() {
        let flat = render_lit(Shading::Flat, Texture::None);
        let gouraud = render_lit(Shading::Gouraud, Texture::None);
        let phong = render_lit(Shading::Phong, Texture::None);
        assert!(flat.iter().any(|&pixel| pixel != 0));
        assert_ne!(flat, gouraud);
        assert_ne!(gouraud, phong);
        assert_ne!(flat, phong);
    }

    #[test]
    fn texture_modes_produce_distinct_surfaces() {
        let plain = render_lit(Shading::Phong, Texture::None);
        let color = render_lit(Shading::Phong, Texture::Color);
        let bump = render_lit(Shading::Phong, Texture::Bump);
        let environment = render_lit(Shading::Phong, Texture::Environment);
        let pbr = render_lit(Shading::Phong, Texture::Pbr);
        assert_ne!(plain, color);
        assert_ne!(plain, bump);
        assert_ne!(plain, environment);
        assert_ne!(color, environment);
        assert_ne!(plain, pbr);
    }

    #[test]
    fn flat_texture_uses_original_centroid_uv_after_clipping() {
        let draw = DrawOptions {
            shading: Shading::Flat,
            texture: Texture::Color,
            light: Light {
                color: [0.0; 3],
                ambient: 1.0,
                ..Light::default()
            },
            ..DrawOptions::default()
        };
        // 近裁剪平面改变可见多边形，原始三角形的面中心纹理应保持不变。
        for (depths, triangles) in [
            ([0.0, 0.0, 0.0], 1),
            ([-2.0, 0.0, 0.0], 2),
            ([-2.0, -2.0, 0.0], 1),
        ] {
            for uvs in [vec![[0.0, 0.0], [0.0, 0.0], [0.45, 0.0]], Vec::new()] {
                let mesh = Mesh {
                    vertices: vec![
                        [-0.8, -0.8, depths[0]],
                        [0.8, -0.8, depths[1]],
                        [0.0, 0.8, depths[2]],
                    ],
                    triangles: vec![[0, 1, 2]],
                    uvs,
                    ..Mesh::default()
                };
                let expected = if mesh.uvs.is_empty() {
                    [0.86, 0.24, 0.18]
                } else {
                    [0.94, 0.90, 0.82]
                };
                let mut canvas = Canvas::new(32, 32);
                let stats = Rasterizer::new(32, 32).draw_mesh(
                    &mut canvas,
                    0,
                    0,
                    &mesh,
                    Mat4::IDENTITY,
                    draw,
                );
                assert_eq!(stats.triangles, triangles);
                assert!(canvas.pixels.iter().any(|&pixel| pixel != 0));
                assert!(canvas
                    .pixels
                    .iter()
                    .filter(|&&pixel| pixel != 0)
                    .all(|&pixel| pixel == shade::to_u32(expected)));
            }
        }
    }
}
