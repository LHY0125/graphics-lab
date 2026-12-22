//! CPU 光线跟踪：球体与棋盘地面、硬阴影、递归反射与超采样。
//!
//! 每条光线写成 `P(t)=O+tD`（D 为单位向量）。与球体求交得到一元二次方程
//! `t²+2bt+c=0`，取最近的正根；与地面 y=常量求交只需一次除法。
//! 命中后向光源发射阴影射线判断遮挡，再按反射率递归追踪反射光线。
//! 主光线在像素内做规则网格超采样，最后做 gamma 编码。
//!
//! 场景完全程序化，不依赖外部资源。渲染是确定性的：同一组参数必然得到
//! 同一张图，便于报告截图与回归测试。

use crate::geometry::geom3d::{cross, dot, unit};
use std::time::Instant;

/// 递归反射的最大深度（主光线之外的额外反弹次数）。
const MAX_DEPTH: usize = 3;
/// 自相交偏移，避免阴影/反射光线立刻命中发射点。
const EPSILON: f64 = 1e-4;

#[derive(Clone, Copy)]
struct Ray {
    origin: [f64; 3],
    direction: [f64; 3],
}

#[derive(Clone, Copy)]
struct Sphere {
    center: [f64; 3],
    radius: f64,
    color: [f64; 3],
    specular: f64,
    shininess: f64,
    reflectivity: f64,
}

struct Scene {
    spheres: Vec<Sphere>,
    ground_y: f64,
    light: [f64; 3],
    light_color: [f64; 3],
    ambient: f64,
}

#[derive(Clone, Copy)]
struct Hit {
    point: [f64; 3],
    normal: [f64; 3],
    color: [f64; 3],
    specular: f64,
    shininess: f64,
    reflectivity: f64,
}

/// 渲染统计：总光线数（含阴影与反射）与墙钟耗时。
/// 光线跟踪的场景是固定的三个球加一个棋盘地面。每个像素默认 2×2 超采样，每个子采样点从相机出发构造一条主光线，调用 trace。trace 先在场景里找最近交点：球体求交把光线代入球方程，变成一元二次方程 t² + 2bt + c = 0，用判别式 b² - c 判断有没有根，取大于 EPSILON 的最近根；没击中就返回天空色。命中后做环境光和 Blinn-Phong 局部光照。如果开启阴影，从命中点沿法线偏移 EPSILON 发射一条指向光源的射线，终点截到光源前一点，途中碰到物体就说明被遮挡；偏移是为了避免阴影射线和命中表面自相交。如果开启反射，就用 r = d - 2(d·n)n 计算反射方向，递归追踪，最多三次；最后按反射率混合局部颜色和反射颜色，并对结果做 gamma 2.2 编码。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stats {
    pub rays: usize,
    pub milliseconds: f64,
}

impl Scene {
    /// 固定的三球一地面场景：左红球、中间高反射黑球、右青球，
    /// 位置与材质都写死，保证报告截图和回归测试可复现。
    fn demo() -> Self {
        Self {
            spheres: vec![
                Sphere {
                    center: [-2.15, -0.35, -0.2],
                    radius: 0.65,
                    color: [0.86, 0.24, 0.17],
                    specular: 0.28,
                    shininess: 36.0,
                    reflectivity: 0.06,
                },
                Sphere {
                    center: [0.0, 0.0, 0.0],
                    radius: 0.95,
                    color: [0.07, 0.08, 0.09],
                    specular: 0.9,
                    shininess: 160.0,
                    reflectivity: 0.9,
                },
                Sphere {
                    center: [2.1, -0.3, 0.15],
                    radius: 0.7,
                    color: [0.12, 0.52, 0.5],
                    specular: 0.5,
                    shininess: 80.0,
                    reflectivity: 0.1,
                },
            ],
            ground_y: -1.0,
            light: [-3.8, 5.5, 3.5],
            light_color: [1.0, 0.96, 0.9],
            ambient: 0.16,
        }
    }
}

/// 渲染一帧：`samples` 是每轴超采样数（2 表示 2×2）。
///
/// 先由 eye/target 构造 forward、right、up 三个正交基；每个子采样点
/// 在像素内均匀偏移，映射到视锥后生成方向。所有子采样颜色取平均，
/// 相当于在像素面积上做规则网格积分，减少边缘锯齿。
pub(crate) fn render(
    width: usize,
    height: usize,
    shadows: bool,
    reflections: bool,
    samples: usize,
) -> (Vec<u32>, Stats) {
    let started = Instant::now();
    let width = width.max(1);
    let height = height.max(1);
    let samples = samples.max(1);
    let scene = Scene::demo();
    let eye = [0.0, 1.2, 6.3];
    let target = [0.0, -0.05, 0.0];
    let forward = unit(sub(target, eye));
    let right = unit(cross(forward, [0.0, 1.0, 0.0]));
    let up = cross(right, forward);
    let fov = 42_f64.to_radians();
    let aspect = width as f64 / height as f64;
    let tan_half = (fov * 0.5).tan();
    let mut pixels = vec![0u32; width * height];
    let mut rays = 0usize;

    for y in 0..height {
        for x in 0..width {
            let mut color = [0.0; 3];
            for sample_y in 0..samples {
                for sample_x in 0..samples {
                    let offset_x = (sample_x as f64 + 0.5) / samples as f64;
                    let offset_y = (sample_y as f64 + 0.5) / samples as f64;
                    let ndc_x =
                        (2.0 * (x as f64 + offset_x) / width as f64 - 1.0) * tan_half * aspect;
                    let ndc_y = (1.0 - 2.0 * (y as f64 + offset_y) / height as f64) * tan_half;
                    let direction = unit([
                        forward[0] + right[0] * ndc_x + up[0] * ndc_y,
                        forward[1] + right[1] * ndc_x + up[1] * ndc_y,
                        forward[2] + right[2] * ndc_x + up[2] * ndc_y,
                    ]);
                    let sample = trace(
                        &scene,
                        Ray {
                            origin: eye,
                            direction,
                        },
                        0,
                        shadows,
                        reflections,
                        &mut rays,
                    );
                    for (channel, value) in color.iter_mut().enumerate() {
                        *value += sample[channel] / (samples * samples) as f64;
                    }
                }
            }
            pixels[y * width + x] = encode(color);
        }
    }

    let stats = Stats {
        rays,
        milliseconds: started.elapsed().as_secs_f64() * 1000.0,
    };
    (pixels, stats)
}

/// 追踪一条光线：求最近交点，叠加环境/漫反射/高光，再按需递归反射。
///
/// `depth` 是当前反弹次数，达到 `MAX_DEPTH` 后停止递归，避免无限反射。
/// 阴影射线从命中点沿法线偏移 `EPSILON` 出发，防止立刻与自身相交。
fn trace(
    scene: &Scene,
    ray: Ray,
    depth: usize,
    shadows: bool,
    reflections: bool,
    rays: &mut usize,
) -> [f64; 3] {
    *rays += 1;
    let Some((hit, _)) = intersect_scene(scene, ray, EPSILON, f64::INFINITY) else {
        return sky(ray.direction);
    };

    let view = [-ray.direction[0], -ray.direction[1], -ray.direction[2]];
    let mut color = hit.color.map(|channel| channel * scene.ambient);
    let light_vector = sub(scene.light, hit.point);
    let light_distance = length(light_vector);
    let to_light = unit(light_vector);
    let mut shadowed = false;
    if shadows {
        *rays += 1;
        shadowed = intersect_scene(
            scene,
            Ray {
                origin: add(hit.point, hit.normal.map(|value| value * EPSILON)),
                direction: to_light,
            },
            EPSILON,
            light_distance - EPSILON,
        )
        .is_some();
    }

    if !shadowed {
        let diffuse = dot(hit.normal, to_light).max(0.0);
        let halfway = unit(add(to_light, view));
        let highlight = if diffuse > 0.0 {
            hit.specular * dot(hit.normal, halfway).max(0.0).powf(hit.shininess)
        } else {
            0.0
        };
        for (channel, value) in color.iter_mut().enumerate() {
            *value += hit.color[channel] * diffuse * scene.light_color[channel]
                + highlight * scene.light_color[channel];
        }
    }

    if reflections && depth < MAX_DEPTH && hit.reflectivity > 0.0 {
        let reflected = Ray {
            origin: add(hit.point, hit.normal.map(|value| value * EPSILON)),
            direction: reflect(ray.direction, hit.normal),
        };
        let bounce = trace(scene, reflected, depth + 1, shadows, reflections, rays);
        for (channel, value) in color.iter_mut().enumerate() {
            *value = *value * (1.0 - hit.reflectivity) + bounce[channel] * hit.reflectivity;
        }
    }
    color
}

/// 在球体与地面中找最近的、落在 `(t_min,t_max)` 内的交点。
///
/// 每个候选都先用 t 过滤，再与当前最近距离比较；地面是解析平面，
/// 只有光线不平行于地面时才求交。
fn intersect_scene(scene: &Scene, ray: Ray, t_min: f64, t_max: f64) -> Option<(Hit, f64)> {
    let mut closest: Option<(Hit, f64)> = None;

    for sphere in &scene.spheres {
        if let Some(t) = intersect_sphere(ray, sphere) {
            if t <= t_min || t >= t_max {
                continue;
            }
            let point = add(ray.origin, ray.direction.map(|value| value * t));
            let normal = unit(sub(point, sphere.center));
            let hit = Hit {
                point,
                normal,
                color: sphere.color,
                specular: sphere.specular,
                shininess: sphere.shininess,
                reflectivity: sphere.reflectivity,
            };
            if closest.map(|(_, best)| t < best).unwrap_or(true) {
                closest = Some((hit, t));
            }
        }
    }

    if ray.direction[1].abs() > 1e-9 {
        let t = (scene.ground_y - ray.origin[1]) / ray.direction[1];
        if t > t_min && t < t_max {
            let point = add(ray.origin, ray.direction.map(|value| value * t));
            let checker = (point[0] * 1.5).floor() as i64 + (point[2] * 1.5).floor() as i64;
            let color = if checker.rem_euclid(2) == 0 {
                [0.82, 0.82, 0.76]
            } else {
                [0.11, 0.13, 0.16]
            };
            let hit = Hit {
                point,
                normal: [0.0, 1.0, 0.0],
                color,
                specular: 0.12,
                shininess: 24.0,
                reflectivity: 0.06,
            };
            if closest.map(|(_, best)| t < best).unwrap_or(true) {
                closest = Some((hit, t));
            }
        }
    }
    closest
}

/// 球体求交：把 `P(t)=O+tD` 代入 `|P-C|²=r²`，得到
/// `t² + 2(O-C)·D t + (|O-C|²-r²) = 0`。因为 D 是单位向量，
/// 一次项系数就是 `b=(O-C)·D`，判别式为 `b²-c`。
fn intersect_sphere(ray: Ray, sphere: &Sphere) -> Option<f64> {
    let offset = sub(ray.origin, sphere.center);
    let b = dot(offset, ray.direction);
    let c = dot(offset, offset) - sphere.radius * sphere.radius;
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    let near = -b - root;
    let far = -b + root;
    if near > EPSILON {
        Some(near)
    } else if far > EPSILON {
        Some(far)
    } else {
        None
    }
}

/// 未命中任何物体时的天空颜色：按方向 y 分量在地平线和天顶之间插值。
fn sky(direction: [f64; 3]) -> [f64; 3] {
    let t = (direction[1] * 0.5 + 0.5).clamp(0.0, 1.0);
    let horizon = [0.62, 0.72, 0.86];
    let zenith = [0.10, 0.24, 0.48];
    [
        horizon[0] + (zenith[0] - horizon[0]) * t,
        horizon[1] + (zenith[1] - horizon[1]) * t,
        horizon[2] + (zenith[2] - horizon[2]) * t,
    ]
}

/// 线性颜色量化为 8 位 sRGB：先 clamp，再取 1/2.2 次幂做近似 gamma 编码。
fn encode(color: [f64; 3]) -> u32 {
    let channel = |value: f64| (value.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u32;
    (channel(color[0]) << 16) | (channel(color[1]) << 8) | channel(color[2])
}

/// 求入射方向关于单位法线的镜面反射方向。
fn reflect(incident: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let factor = 2.0 * dot(incident, normal);
    [
        incident[0] - factor * normal[0],
        incident[1] - factor * normal[1],
        incident[2] - factor * normal[2],
    ]
}

/// 三维向量加法。
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// 三维向量减法。
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 三维向量长度。
fn length(vector: [f64; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_intersection_hits_front_surface() {
        let sphere = Sphere {
            center: [0.0, 0.0, 0.0],
            radius: 1.0,
            color: [1.0; 3],
            specular: 0.0,
            shininess: 1.0,
            reflectivity: 0.0,
        };
        let ray = Ray {
            origin: [0.0, 0.0, 5.0],
            direction: [0.0, 0.0, -1.0],
        };
        let t = intersect_sphere(ray, &sphere).unwrap();
        assert!((t - 4.0).abs() < 1e-9);
        let point = add(ray.origin, ray.direction.map(|value| value * t));
        assert!((point[2] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn shadow_ray_is_blocked_by_a_sphere_between_point_and_light() {
        let scene = Scene {
            spheres: vec![Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 1.0,
                color: [1.0; 3],
                specular: 0.0,
                shininess: 1.0,
                reflectivity: 0.0,
            }],
            ground_y: -2.0,
            light: [0.0, 5.0, 0.0],
            light_color: [1.0; 3],
            ambient: 0.1,
        };
        let blocked = intersect_scene(
            &scene,
            Ray {
                origin: [0.0, -1.5, 0.0],
                direction: [0.0, 1.0, 0.0],
            },
            EPSILON,
            5.0,
        );
        assert!(blocked.is_some());
    }

    #[test]
    fn shadows_and_reflections_change_the_image() {
        let (shadowed, _) = render(48, 36, true, true, 1);
        let (flat, _) = render(48, 36, false, true, 1);
        let (opaque, _) = render(48, 36, true, false, 1);
        assert!(shadowed.iter().any(|&pixel| pixel != 0));
        assert_ne!(shadowed, flat, "阴影开关应改变画面");
        assert_ne!(shadowed, opaque, "反射开关应改变画面");
    }

    #[test]
    fn render_is_deterministic() {
        let (first, stats) = render(32, 24, true, true, 1);
        let (second, _) = render(32, 24, true, true, 1);
        assert_eq!(first, second);
        assert!(stats.rays > 32 * 24);
        assert!(stats.milliseconds >= 0.0);
    }

    #[test]
    fn sky_is_darker_at_zenith_than_horizon() {
        let horizon = sky([0.0, 0.0, -1.0]);
        let zenith = sky([0.0, 1.0, 0.0]);
        assert!(zenith[2] < horizon[2]);
    }
}
