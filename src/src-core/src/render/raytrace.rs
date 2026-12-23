//! CPU 光线跟踪：球体、棋盘地面、硬/软阴影、递归反射、透明折射与路径追踪。
//!
//! 默认 Whitted 模式沿用原有固定三球场景与 2×2 规则超采样；开启折射后中央
//! 球体切换为电介质玻璃，开启光源半径后直接光对区域光进行确定性采样。
//! 路径追踪模式使用同一场景和确定性采样，支持 Lambertian 间接光、
//! 镜面反射、透明介质与固定强度区域光单点直接采样，达到路径深度上限即终止。

use crate::app::RayMode;
use crate::config::{
    RAYTRACE_AMBIENT, RAYTRACE_CHECKER_SCALE, RAYTRACE_EPSILON, RAYTRACE_EYE, RAYTRACE_FOV_DEG,
    RAYTRACE_GLASS_ABSORPTION, RAYTRACE_GLASS_BASE_COLOR, RAYTRACE_GROUND_DARK,
    RAYTRACE_GROUND_LIGHT, RAYTRACE_GROUND_REFLECTIVITY, RAYTRACE_GROUND_SHININESS,
    RAYTRACE_GROUND_SPECULAR, RAYTRACE_GROUND_Y, RAYTRACE_LIGHT, RAYTRACE_LIGHT_COLOR,
    RAYTRACE_LIGHT_U, RAYTRACE_LIGHT_V, RAYTRACE_MAX_DEPTH, RAYTRACE_PATH_DEPTH_MIN,
    RAYTRACE_SKY_HORIZON, RAYTRACE_SKY_ZENITH, RAYTRACE_SPHERES, RAYTRACE_TARGET,
};
use crate::geometry::geom3d::{cross, dot, unit};
use std::time::Instant;

const EPSILON: f64 = RAYTRACE_EPSILON;
const TAU: f64 = std::f64::consts::TAU;

/// 光追渲染设置；由 `App` 状态传入，所有参数都参与缓存键。
#[derive(Clone, Copy, Debug)]
pub(crate) struct RenderSettings {
    pub mode: RayMode,
    pub shadows: bool,
    pub reflections: bool,
    pub samples: usize,
    pub refraction: bool,
    pub ior: f64,
    pub transmission: f64,
    pub light_radius: f64,
    pub shadow_samples: usize,
    pub path_depth: usize,
}

#[derive(Clone, Copy)]
struct Ray {
    origin: [f64; 3],
    direction: [f64; 3],
}

#[derive(Clone, Copy)]
struct Dielectric {
    ior: f64,
    transmission: f64,
    absorption: [f64; 3],
}

#[derive(Clone, Copy)]
struct Sphere {
    center: [f64; 3],
    radius: f64,
    color: [f64; 3],
    specular: f64,
    shininess: f64,
    reflectivity: f64,
    dielectric: Option<Dielectric>,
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
    dielectric: Option<Dielectric>,
    /// 进入球体时沿当前光线的球内穿行距离；在球外/平面命中时为 0。
    thickness: f64,
}

#[derive(Clone, Copy)]
struct DielectricInteraction {
    normal: [f64; 3],
    fresnel: f64,
    refracted: Option<[f64; 3]>,
    entering: bool,
}

/// 渲染统计：总光线数（含主光线、阴影、反射、折射与路径反弹）与墙钟耗时。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stats {
    pub rays: usize,
    pub milliseconds: f64,
}

impl Scene {
    fn demo(settings: RenderSettings) -> Self {
        let mut spheres = RAYTRACE_SPHERES
            .iter()
            .map(|config| Sphere {
                center: config.center,
                radius: config.radius,
                color: config.color,
                specular: config.specular,
                shininess: config.shininess,
                reflectivity: config.reflectivity,
                dielectric: None,
            })
            .collect::<Vec<_>>();

        // 默认 Whitted 不改动中央镜面球；开启折射或路径追踪时切换为玻璃。
        if settings.refraction || settings.mode == RayMode::PathTracing {
            if let Some(central) = spheres.get_mut(1) {
                central.dielectric = Some(Dielectric {
                    ior: settings.ior.clamp(1.0, 2.5),
                    transmission: settings.transmission.clamp(0.0, 1.0),
                    absorption: RAYTRACE_GLASS_ABSORPTION,
                });
                central.color = RAYTRACE_GLASS_BASE_COLOR;
                central.reflectivity = 0.0;
            }
        }

        Self {
            spheres,
            ground_y: RAYTRACE_GROUND_Y,
            light: RAYTRACE_LIGHT,
            light_color: RAYTRACE_LIGHT_COLOR,
            ambient: RAYTRACE_AMBIENT,
        }
    }
}

/// 渲染一帧；`samples` 是每轴超采样数（2 表示 2×2）。
pub(crate) fn render(width: usize, height: usize, settings: RenderSettings) -> (Vec<u32>, Stats) {
    let started = Instant::now();
    let width = width.max(1);
    let height = height.max(1);
    let mut pixels = vec![0u32; width * height];
    let mut rays = 0usize;
    let scene = Scene::demo(settings);

    match settings.mode {
        RayMode::Whitted => render_whitted(&scene, width, height, settings, &mut pixels, &mut rays),
        RayMode::PathTracing => {
            render_path(&scene, width, height, settings, &mut pixels, &mut rays)
        }
    }

    let stats = Stats {
        rays,
        milliseconds: started.elapsed().as_secs_f64() * 1000.0,
    };
    (pixels, stats)
}

fn render_whitted(
    scene: &Scene,
    width: usize,
    height: usize,
    settings: RenderSettings,
    pixels: &mut [u32],
    rays: &mut usize,
) {
    let samples = settings.samples.max(1);
    let eye = RAYTRACE_EYE;
    let forward = unit(sub(RAYTRACE_TARGET, eye));
    let right = unit(cross(forward, [0.0, 1.0, 0.0]));
    let up = cross(right, forward);
    let aspect = width as f64 / height as f64;
    let tan_half = (RAYTRACE_FOV_DEG.to_radians() * 0.5).tan();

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
                    let sample = trace_whitted(
                        scene,
                        Ray {
                            origin: eye,
                            direction,
                        },
                        0,
                        settings,
                        rays,
                    );
                    for (channel, value) in color.iter_mut().enumerate() {
                        *value += sample[channel] / (samples * samples) as f64;
                    }
                }
            }
            pixels[y * width + x] = encode(color);
        }
    }
}

fn render_path(
    scene: &Scene,
    width: usize,
    height: usize,
    settings: RenderSettings,
    pixels: &mut [u32],
    rays: &mut usize,
) {
    let samples = settings.samples.max(1);
    let eye = RAYTRACE_EYE;
    let forward = unit(sub(RAYTRACE_TARGET, eye));
    let right = unit(cross(forward, [0.0, 1.0, 0.0]));
    let up = cross(right, forward);
    let aspect = width as f64 / height as f64;
    let tan_half = (RAYTRACE_FOV_DEG.to_radians() * 0.5).tan();

    for y in 0..height {
        for x in 0..width {
            let mut color = [0.0; 3];
            for sample_y in 0..samples {
                for sample_x in 0..samples {
                    let mut jitter_rng = seed_for(x, y, sample_x, sample_y, 0);
                    let jitter_x = rand_f64(&mut jitter_rng);
                    let jitter_y = rand_f64(&mut jitter_rng);
                    let offset_x = (sample_x as f64 + jitter_x) / samples as f64;
                    let offset_y = (sample_y as f64 + jitter_y) / samples as f64;
                    let ndc_x =
                        (2.0 * (x as f64 + offset_x) / width as f64 - 1.0) * tan_half * aspect;
                    let ndc_y = (1.0 - 2.0 * (y as f64 + offset_y) / height as f64) * tan_half;
                    let direction = unit([
                        forward[0] + right[0] * ndc_x + up[0] * ndc_y,
                        forward[1] + right[1] * ndc_x + up[1] * ndc_y,
                        forward[2] + right[2] * ndc_x + up[2] * ndc_y,
                    ]);
                    let mut path_rng = seed_for(x, y, sample_x, sample_y, 1);
                    let sample = trace_path(
                        scene,
                        Ray {
                            origin: eye,
                            direction,
                        },
                        0,
                        settings,
                        rays,
                        &mut path_rng,
                    );
                    for (channel, value) in color.iter_mut().enumerate() {
                        *value += sample[channel] / (samples * samples) as f64;
                    }
                }
            }
            pixels[y * width + x] = encode(color);
        }
    }
}

/// 追踪一条 Whitted 光线：命中后叠加局部光照并按需递归反射/折射。
fn trace_whitted(
    scene: &Scene,
    ray: Ray,
    depth: usize,
    settings: RenderSettings,
    rays: &mut usize,
) -> [f64; 3] {
    *rays += 1;
    let Some((hit, _)) = intersect_scene(scene, ray, EPSILON, f64::INFINITY) else {
        return sky(ray.direction);
    };
    if let Some(dielectric) = hit.dielectric {
        if dielectric.transmission > 0.0 {
            return trace_dielectric_whitted(scene, ray, &hit, dielectric, depth, settings, rays);
        }
    }
    let mut color = shade_opaque_whitted(scene, &hit, ray, settings, rays);
    if settings.reflections && depth < RAYTRACE_MAX_DEPTH && hit.reflectivity > 0.0 {
        let reflected_direction = reflect(ray.direction, hit.normal);
        let bounce = trace_whitted(
            scene,
            Ray {
                origin: offset_origin(&hit, reflected_direction),
                direction: reflected_direction,
            },
            depth + 1,
            settings,
            rays,
        );
        for (channel, value) in color.iter_mut().enumerate() {
            *value = *value * (1.0 - hit.reflectivity) + bounce[channel] * hit.reflectivity;
        }
    }
    color
}

fn trace_dielectric_whitted(
    scene: &Scene,
    ray: Ray,
    hit: &Hit,
    dielectric: Dielectric,
    depth: usize,
    settings: RenderSettings,
    rays: &mut usize,
) -> [f64; 3] {
    if depth >= RAYTRACE_MAX_DEPTH {
        return shade_opaque_whitted(scene, hit, ray, settings, rays);
    }

    let interaction = dielectric_interface(ray.direction, hit.normal, dielectric.ior);
    let reflected_direction = reflect(ray.direction, interaction.normal);
    let reflected = trace_whitted(
        scene,
        Ray {
            origin: offset_origin(hit, reflected_direction),
            direction: reflected_direction,
        },
        depth + 1,
        settings,
        rays,
    );

    let refracted = interaction.refracted.map(|direction| {
        let mut result = trace_whitted(
            scene,
            Ray {
                origin: offset_origin(hit, direction),
                direction,
            },
            depth + 1,
            settings,
            rays,
        );
        if interaction.entering {
            let attenuation = absorption_factor(dielectric.absorption, hit.thickness);
            for (channel, value) in result.iter_mut().enumerate() {
                *value *= attenuation[channel];
            }
        }
        result
    });

    let fresnel = interaction.fresnel.clamp(0.0, 1.0);
    let mut combined = [0.0; 3];
    for channel in 0..3 {
        combined[channel] = reflected[channel] * fresnel
            + refracted.map_or(0.0, |color| color[channel] * (1.0 - fresnel));
    }

    let transmission = dielectric.transmission.clamp(0.0, 1.0);
    if transmission < 1.0 {
        let local = shade_opaque_whitted(scene, hit, ray, settings, rays);
        for channel in 0..3 {
            combined[channel] =
                local[channel] * (1.0 - transmission) + combined[channel] * transmission;
        }
    }
    combined
}

fn shade_opaque_whitted(
    scene: &Scene,
    hit: &Hit,
    ray: Ray,
    settings: RenderSettings,
    rays: &mut usize,
) -> [f64; 3] {
    let view = [-ray.direction[0], -ray.direction[1], -ray.direction[2]];
    let mut color = hit.color.map(|channel| channel * scene.ambient);

    if settings.light_radius <= 0.0 {
        let visibility = if settings.shadows {
            shadow_transmittance(scene, hit, scene.light, rays)
        } else {
            [1.0; 3]
        };
        if visibility.iter().any(|value| *value > 0.0) {
            let to_light = unit(sub(scene.light, hit.point));
            let diffuse = dot(hit.normal, to_light).max(0.0);
            let halfway = unit(add(to_light, view));
            let highlight = if diffuse > 0.0 {
                hit.specular * dot(hit.normal, halfway).max(0.0).powf(hit.shininess)
            } else {
                0.0
            };
            for channel in 0..3 {
                let contribution = hit.color[channel] * diffuse * scene.light_color[channel]
                    + highlight * scene.light_color[channel];
                color[channel] += contribution * visibility[channel];
            }
        }
        return color;
    }

    let samples = settings.shadow_samples.max(1);
    let mut direct = [0.0; 3];
    for index in 0..samples {
        let light_point = sample_light(scene.light, settings.light_radius, index, samples);
        let to_light_vector = sub(light_point, hit.point);
        if length(to_light_vector) <= EPSILON {
            continue;
        }
        let to_light = unit(to_light_vector);
        let diffuse = dot(hit.normal, to_light).max(0.0);
        let halfway = unit(add(to_light, view));
        let highlight = if diffuse > 0.0 {
            hit.specular * dot(hit.normal, halfway).max(0.0).powf(hit.shininess)
        } else {
            0.0
        };
        let visibility = if settings.shadows {
            shadow_transmittance(scene, hit, light_point, rays)
        } else {
            [1.0; 3]
        };
        for channel in 0..3 {
            direct[channel] += (hit.color[channel] * diffuse * scene.light_color[channel]
                + highlight * scene.light_color[channel])
                * visibility[channel]
                / samples as f64;
        }
    }
    for channel in 0..3 {
        color[channel] += direct[channel];
    }
    color
}

/// 阴影射线的逐通道透射率；不透明遮挡为 0，玻璃按 Fresnel 与 Beer–Lambert 衰减。
fn shadow_transmittance(
    scene: &Scene,
    hit: &Hit,
    light_point: [f64; 3],
    rays: &mut usize,
) -> [f64; 3] {
    let mut origin = add(hit.point, hit.normal.map(|value| value * EPSILON));
    let light_vector = sub(light_point, hit.point);
    let distance = length(light_vector);
    if distance <= EPSILON {
        return [1.0; 3];
    }
    let direction = unit(light_vector);
    let mut remaining = distance - EPSILON;
    let mut attenuation = [1.0; 3];

    for _ in 0..4 {
        if remaining <= EPSILON {
            break;
        }
        *rays += 1;
        let Some((nearest, t)) =
            intersect_scene(scene, Ray { origin, direction }, EPSILON, remaining)
        else {
            break;
        };
        let Some(dielectric) = nearest.dielectric else {
            return [0.0; 3];
        };
        if dielectric.transmission <= 0.0 || dielectric.ior <= 0.0 {
            return [0.0; 3];
        }
        let interaction = dielectric_interface(direction, nearest.normal, dielectric.ior);
        let interface_transmission =
            dielectric.transmission.clamp(0.0, 1.0) * (1.0 - interaction.fresnel).max(0.0);
        let absorbed = if interaction.entering {
            absorption_factor(dielectric.absorption, nearest.thickness)
        } else {
            [1.0; 3]
        };
        for channel in 0..3 {
            attenuation[channel] *= interface_transmission * absorbed[channel];
        }
        if attenuation.iter().all(|value| *value <= 1e-4) {
            return [0.0; 3];
        }
        let advance = t + nearest.thickness + EPSILON;
        if advance >= remaining {
            break;
        }
        origin = add(origin, direction.map(|value| value * advance));
        remaining -= advance;
    }
    attenuation
}

fn trace_path(
    scene: &Scene,
    ray: Ray,
    depth: usize,
    settings: RenderSettings,
    rays: &mut usize,
    rng: &mut u64,
) -> [f64; 3] {
    *rays += 1;
    let max_depth = settings.path_depth.max(RAYTRACE_PATH_DEPTH_MIN);
    if depth >= max_depth {
        return [0.0; 3];
    }
    let Some((hit, _)) = intersect_scene(scene, ray, EPSILON, f64::INFINITY) else {
        return sky(ray.direction);
    };
    if let Some(dielectric) = hit.dielectric {
        if dielectric.transmission > 0.0 {
            return trace_dielectric_path(scene, ray, &hit, dielectric, depth, settings, rays, rng);
        }
    }
    trace_standard_path(scene, ray, &hit, depth, settings, rays, rng)
}

#[allow(clippy::too_many_arguments)]
fn trace_dielectric_path(
    scene: &Scene,
    ray: Ray,
    hit: &Hit,
    dielectric: Dielectric,
    depth: usize,
    settings: RenderSettings,
    rays: &mut usize,
    rng: &mut u64,
) -> [f64; 3] {
    let interaction = dielectric_interface(ray.direction, hit.normal, dielectric.ior);
    let roll = rand_f64(rng);
    let fresnel = interaction.fresnel.clamp(0.0, 1.0);
    let transmission = dielectric.transmission.clamp(0.0, 1.0);
    let p_reflect = fresnel;
    let p_transmit = (1.0 - fresnel) * transmission;

    if roll < p_reflect {
        let direction = reflect(ray.direction, interaction.normal);
        return trace_path(
            scene,
            Ray {
                origin: offset_origin(hit, direction),
                direction,
            },
            depth + 1,
            settings,
            rays,
            rng,
        );
    }
    if roll < p_reflect + p_transmit {
        if let Some(direction) = interaction.refracted {
            let mut radiance = trace_path(
                scene,
                Ray {
                    origin: offset_origin(hit, direction),
                    direction,
                },
                depth + 1,
                settings,
                rays,
                rng,
            );
            if interaction.entering {
                let attenuation = absorption_factor(dielectric.absorption, hit.thickness);
                for (channel, value) in radiance.iter_mut().enumerate() {
                    *value *= attenuation[channel];
                }
            }
            return radiance;
        }
    }
    trace_standard_path(scene, ray, hit, depth, settings, rays, rng)
}

fn trace_standard_path(
    scene: &Scene,
    ray: Ray,
    hit: &Hit,
    depth: usize,
    settings: RenderSettings,
    rays: &mut usize,
    rng: &mut u64,
) -> [f64; 3] {
    let normal = if dot(ray.direction, hit.normal) > 0.0 {
        hit.normal.map(|value| -value)
    } else {
        hit.normal
    };
    let view = [-ray.direction[0], -ray.direction[1], -ray.direction[2]];
    let p_mirror = if settings.reflections {
        hit.reflectivity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let p_diffuse = (1.0 - p_mirror).max(0.0);
    let mut result = [0.0; 3];

    if p_diffuse > 0.0 {
        let light_point = sample_light_random(settings.light_radius, rng);
        let light_vector = sub(light_point, hit.point);
        if length(light_vector) > EPSILON {
            let to_light = unit(light_vector);
            let diffuse = dot(normal, to_light).max(0.0);
            let halfway = unit(add(to_light, view));
            let highlight = if diffuse > 0.0 {
                hit.specular * dot(normal, halfway).max(0.0).powf(hit.shininess)
            } else {
                0.0
            };
            let visibility = if settings.shadows {
                shadow_transmittance(scene, hit, light_point, rays)
            } else {
                [1.0; 3]
            };
            for channel in 0..3 {
                result[channel] += (hit.color[channel] * diffuse * scene.light_color[channel]
                    + highlight * scene.light_color[channel])
                    * visibility[channel]
                    * p_diffuse;
            }
        }
    }

    if p_mirror > 0.0 && rand_f64(rng) < p_mirror {
        let direction = reflect(ray.direction, normal);
        let bounce = trace_path(
            scene,
            Ray {
                origin: offset_origin(hit, direction),
                direction,
            },
            depth + 1,
            settings,
            rays,
            rng,
        );
        for channel in 0..3 {
            result[channel] += bounce[channel];
        }
    } else if p_diffuse > 0.0 {
        let direction = cosine_sample(normal, rng);
        let bounce = trace_path(
            scene,
            Ray {
                origin: add(hit.point, normal.map(|value| value * EPSILON)),
                direction,
            },
            depth + 1,
            settings,
            rays,
            rng,
        );
        for channel in 0..3 {
            result[channel] += bounce[channel] * hit.color[channel];
        }
    }
    result
}

/// 在球体与地面中找最近的、落在 `(t_min,t_max)` 内的交点。
fn intersect_scene(scene: &Scene, ray: Ray, t_min: f64, t_max: f64) -> Option<(Hit, f64)> {
    let mut closest: Option<(Hit, f64)> = None;

    for sphere in &scene.spheres {
        if let Some((t, thickness)) = sphere_intersection(ray, sphere) {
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
                dielectric: sphere.dielectric,
                thickness,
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
            let checker = (point[0] * RAYTRACE_CHECKER_SCALE).floor() as i64
                + (point[2] * RAYTRACE_CHECKER_SCALE).floor() as i64;
            let color = if checker.rem_euclid(2) == 0 {
                RAYTRACE_GROUND_LIGHT
            } else {
                RAYTRACE_GROUND_DARK
            };
            let hit = Hit {
                point,
                normal: [0.0, 1.0, 0.0],
                color,
                specular: RAYTRACE_GROUND_SPECULAR,
                shininess: RAYTRACE_GROUND_SHININESS,
                reflectivity: RAYTRACE_GROUND_REFLECTIVITY,
                dielectric: None,
                thickness: 0.0,
            };
            if closest.map(|(_, best)| t < best).unwrap_or(true) {
                closest = Some((hit, t));
            }
        }
    }
    closest
}

/// 球体求交并返回最近根与进入球体时的内部穿行距离。
fn sphere_intersection(ray: Ray, sphere: &Sphere) -> Option<(f64, f64)> {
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
        Some((near, (far - near).max(0.0)))
    } else if far > EPSILON {
        Some((far, 0.0))
    } else {
        None
    }
}

/// 未命中任何物体时的天空颜色：按方向 y 分量在地平线和天顶之间插值。
fn sky(direction: [f64; 3]) -> [f64; 3] {
    let t = (direction[1] * 0.5 + 0.5).clamp(0.0, 1.0);
    [
        RAYTRACE_SKY_HORIZON[0] + (RAYTRACE_SKY_ZENITH[0] - RAYTRACE_SKY_HORIZON[0]) * t,
        RAYTRACE_SKY_HORIZON[1] + (RAYTRACE_SKY_ZENITH[1] - RAYTRACE_SKY_HORIZON[1]) * t,
        RAYTRACE_SKY_HORIZON[2] + (RAYTRACE_SKY_ZENITH[2] - RAYTRACE_SKY_HORIZON[2]) * t,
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

/// 根据 Snell 定律构造电介质界面的反射/折射结果。
fn dielectric_interface(
    incident: [f64; 3],
    geometric_normal: [f64; 3],
    ior: f64,
) -> DielectricInteraction {
    let geometric_normal = unit(geometric_normal);
    let incident = unit(incident);
    let mut normal = geometric_normal;
    let mut entering = true;
    let mut n1 = 1.0;
    let mut n2 = ior;
    let mut cos_i = -dot(incident, normal);
    if cos_i < 0.0 {
        normal = normal.map(|value| -value);
        cos_i = -dot(incident, normal);
        entering = false;
        n1 = ior;
        n2 = 1.0;
    }
    let cos_i = cos_i.clamp(0.0, 1.0);
    let eta = n1 / n2;
    let k = 1.0 - eta * eta * (1.0 - cos_i * cos_i);
    if k < 0.0 {
        return DielectricInteraction {
            normal,
            fresnel: 1.0,
            refracted: None,
            entering,
        };
    }
    let f0 = ((n1 - n2) / (n1 + n2)).powi(2);
    let fresnel = f0 + (1.0 - f0) * (1.0 - cos_i).powi(5);
    let refracted = unit([
        eta * incident[0] + (eta * cos_i - k.sqrt()) * normal[0],
        eta * incident[1] + (eta * cos_i - k.sqrt()) * normal[1],
        eta * incident[2] + (eta * cos_i - k.sqrt()) * normal[2],
    ]);
    DielectricInteraction {
        normal,
        fresnel: fresnel.clamp(0.0, 1.0),
        refracted: Some(refracted),
        entering,
    }
}

fn absorption_factor(absorption: [f64; 3], thickness: f64) -> [f64; 3] {
    let thickness = thickness.max(0.0);
    [
        (-absorption[0] * thickness).exp(),
        (-absorption[1] * thickness).exp(),
        (-absorption[2] * thickness).exp(),
    ]
}

fn offset_origin(hit: &Hit, direction: [f64; 3]) -> [f64; 3] {
    let side = if dot(direction, hit.normal) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    add(hit.point, hit.normal.map(|value| value * side * EPSILON))
}

fn sample_light(center: [f64; 3], radius: f64, index: usize, count: usize) -> [f64; 3] {
    if radius <= 0.0 || count <= 1 {
        return center;
    }
    let u = radical_inverse_base2((index + 1) as u32) * 2.0 - 1.0;
    let v = (index as f64 + 0.5) / count as f64 * 2.0 - 1.0;
    [
        center[0] + (RAYTRACE_LIGHT_U[0] * u + RAYTRACE_LIGHT_V[0] * v) * radius,
        center[1] + (RAYTRACE_LIGHT_U[1] * u + RAYTRACE_LIGHT_V[1] * v) * radius,
        center[2] + (RAYTRACE_LIGHT_U[2] * u + RAYTRACE_LIGHT_V[2] * v) * radius,
    ]
}

fn sample_light_random(radius: f64, rng: &mut u64) -> [f64; 3] {
    if radius <= 0.0 {
        return RAYTRACE_LIGHT;
    }
    let u = rand_f64(rng) * 2.0 - 1.0;
    let v = rand_f64(rng) * 2.0 - 1.0;
    [
        RAYTRACE_LIGHT[0] + (RAYTRACE_LIGHT_U[0] * u + RAYTRACE_LIGHT_V[0] * v) * radius,
        RAYTRACE_LIGHT[1] + (RAYTRACE_LIGHT_U[1] * u + RAYTRACE_LIGHT_V[1] * v) * radius,
        RAYTRACE_LIGHT[2] + (RAYTRACE_LIGHT_U[2] * u + RAYTRACE_LIGHT_V[2] * v) * radius,
    ]
}

fn radical_inverse_base2(mut value: u32) -> f64 {
    let mut result = 0.0;
    let mut fraction = 0.5;
    while value != 0 {
        if value & 1 != 0 {
            result += fraction;
        }
        value >>= 1;
        fraction *= 0.5;
    }
    result
}

fn cosine_sample(normal: [f64; 3], rng: &mut u64) -> [f64; 3] {
    let normal = unit(normal);
    let tangent_axis = if normal[1].abs() < 0.99 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let tangent = unit(cross(tangent_axis, normal));
    let bitangent = cross(normal, tangent);
    let r1 = rand_f64(rng);
    let r2 = rand_f64(rng);
    let radius = r1.sqrt();
    let phi = TAU * r2;
    let local_x = radius * phi.cos();
    let local_y = radius * phi.sin();
    let local_z = (1.0 - r1).max(0.0).sqrt();
    unit([
        tangent[0] * local_x + bitangent[0] * local_y + normal[0] * local_z,
        tangent[1] * local_x + bitangent[1] * local_y + normal[1] * local_z,
        tangent[2] * local_x + bitangent[2] * local_y + normal[2] * local_z,
    ])
}

fn seed_for(x: usize, y: usize, sample_x: usize, sample_y: usize, stream: u64) -> u64 {
    let mut state = 0x9E37_79B9_7F4A_7C15u64 ^ stream;
    for value in [x as u64, y as u64, sample_x as u64, sample_y as u64] {
        state = splitmix64(state ^ value.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    state
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = value;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

fn rand_f64(state: &mut u64) -> f64 {
    *state = splitmix64(*state);
    ((*state >> 11) as f64) / ((1u64 << 53) as f64)
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn length(vector: [f64; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{RAYTRACE_DEFAULT_IOR, RAYTRACE_DEFAULT_PATH_DEPTH};

    fn whitted(shadows: bool, reflections: bool, samples: usize) -> RenderSettings {
        RenderSettings {
            mode: RayMode::Whitted,
            shadows,
            reflections,
            samples,
            refraction: false,
            ior: RAYTRACE_DEFAULT_IOR,
            transmission: 1.0,
            light_radius: 0.0,
            shadow_samples: 1,
            path_depth: RAYTRACE_DEFAULT_PATH_DEPTH,
        }
    }

    fn path(samples: usize, path_depth: usize) -> RenderSettings {
        RenderSettings {
            mode: RayMode::PathTracing,
            shadows: true,
            reflections: true,
            samples,
            refraction: true,
            ior: RAYTRACE_DEFAULT_IOR,
            transmission: 1.0,
            light_radius: 0.0,
            shadow_samples: 1,
            path_depth,
        }
    }

    fn sphere() -> Sphere {
        Sphere {
            center: [0.0; 3],
            radius: 1.0,
            color: [1.0; 3],
            specular: 0.0,
            shininess: 1.0,
            reflectivity: 0.0,
            dielectric: None,
        }
    }

    #[test]
    fn sphere_intersection_hits_front_surface() {
        let sphere = sphere();
        let ray = Ray {
            origin: [0.0, 0.0, 5.0],
            direction: [0.0, 0.0, -1.0],
        };
        let t = sphere_intersection(ray, &sphere).unwrap().0;
        assert!((t - 4.0).abs() < 1e-9);
        let point = add(ray.origin, ray.direction.map(|value| value * t));
        assert!((point[2] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn shadow_ray_is_blocked_by_a_sphere_between_point_and_light() {
        let scene = Scene {
            spheres: vec![sphere()],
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
    fn refract_normal_incidence_keeps_direction() {
        let interaction = dielectric_interface([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.5);
        let refracted = interaction.refracted.expect("法线入射不应全反射");
        for channel in 0..3 {
            assert!((refracted[channel] - [0.0, 0.0, -1.0][channel]).abs() < 1e-9);
        }
    }

    #[test]
    fn total_internal_reflection_only_reflects() {
        let direction = unit([0.9, 0.0, 0.435_889_891_0]);
        let interaction = dielectric_interface(direction, [0.0, 0.0, 1.0], 1.5);
        assert!(!interaction.entering);
        assert!(interaction.refracted.is_none());
        assert!((interaction.fresnel - 1.0).abs() < 1e-9);
    }

    #[test]
    fn fresnel_normal_incidence_matches_f0() {
        let interaction = dielectric_interface([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.5);
        assert!((interaction.fresnel - 0.04).abs() < 1e-9);
    }

    #[test]
    fn beer_lambert_absorption_decreases_with_thickness() {
        let thin = absorption_factor([0.2, 0.1, 0.05], 0.5);
        let thick = absorption_factor([0.2, 0.1, 0.05], 2.0);
        for channel in 0..3 {
            assert!(thick[channel] < thin[channel]);
            assert!(thin[channel] > 0.0 && thin[channel] <= 1.0);
        }
    }

    #[test]
    fn shadows_and_reflections_change_the_image() {
        let (shadowed, _) = render(48, 36, whitted(true, true, 1));
        let (flat, _) = render(48, 36, whitted(false, true, 1));
        let (opaque, _) = render(48, 36, whitted(true, false, 1));
        assert!(shadowed.iter().any(|&pixel| pixel != 0));
        assert_ne!(shadowed, flat, "阴影开关应改变画面");
        assert_ne!(shadowed, opaque, "反射开关应改变画面");
    }

    #[test]
    fn render_is_deterministic() {
        let (first, stats) = render(32, 24, whitted(true, true, 1));
        let (second, _) = render(32, 24, whitted(true, true, 1));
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

    #[test]
    fn soft_shadow_changes_the_image() {
        let hard = whitted(true, true, 1);
        let mut soft = hard;
        soft.light_radius = 0.5;
        soft.shadow_samples = 8;
        let (hard_image, _) = render(64, 48, hard);
        let (soft_image, _) = render(64, 48, soft);
        assert_ne!(hard_image, soft_image, "软阴影应产生半影变化");
    }

    #[test]
    fn refraction_changes_the_scene_and_is_deterministic() {
        let opaque = whitted(true, true, 1);
        let mut glass = opaque;
        glass.refraction = true;
        let (first, _) = render(64, 48, glass);
        let (second, _) = render(64, 48, glass);
        let (plain, _) = render(64, 48, opaque);
        assert_eq!(first, second);
        assert_ne!(first, plain, "透明玻璃球应改变画面");
        assert!(first.iter().any(|&pixel| pixel != 0));
    }

    #[test]
    fn path_tracing_is_deterministic_and_differs_from_whitted() {
        let settings = path(1, 2);
        let (first, stats) = render(48, 36, settings);
        let (second, _) = render(48, 36, settings);
        let (whitted_image, _) = render(48, 36, whitted(true, true, 1));
        assert_eq!(first, second);
        assert_ne!(first, whitted_image);
        assert!(first.iter().any(|&pixel| pixel != 0));
        assert!(stats.rays > 48 * 36);
    }

    #[test]
    fn path_tracing_soft_shadow_radius_changes_image() {
        let hard = path(1, 2);
        let mut soft = hard;
        soft.light_radius = 0.4;
        let (hard_image, _) = render(48, 36, hard);
        let (soft_image, _) = render(48, 36, soft);
        assert_ne!(hard_image, soft_image);
    }

    #[test]
    fn soft_shadow_zero_radius_equals_hard_shadow() {
        let hard = whitted(true, true, 1);
        let mut many = hard;
        many.shadow_samples = 8;
        let (hard_image, _) = render(48, 36, hard);
        let (many_image, _) = render(48, 36, many);
        assert_eq!(hard_image, many_image);
    }

    #[test]
    fn transparent_sphere_transmits_partial_shadow() {
        let mut scene = Scene {
            spheres: vec![Sphere {
                center: [0.0; 3],
                radius: 1.0,
                color: RAYTRACE_GLASS_BASE_COLOR,
                specular: 0.0,
                shininess: 1.0,
                reflectivity: 0.0,
                dielectric: Some(Dielectric {
                    ior: 1.5,
                    transmission: 1.0,
                    absorption: [0.08, 0.03, 0.02],
                }),
            }],
            ground_y: -2.0,
            light: [0.0, 3.0, 0.0],
            light_color: [1.0; 3],
            ambient: 0.1,
        };
        let hit = Hit {
            point: [0.0, -2.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.0; 3],
            specular: 0.0,
            shininess: 1.0,
            reflectivity: 0.0,
            dielectric: None,
            thickness: 0.0,
        };
        let mut rays = 0;
        let transmitted = shadow_transmittance(&scene, &hit, scene.light, &mut rays);
        assert!(transmitted.iter().all(|value| *value > 0.0 && *value < 1.0));
        scene.spheres[0].dielectric = None;
        let mut rays = 0;
        assert_eq!(
            shadow_transmittance(&scene, &hit, [0.0, 3.0, 0.0], &mut rays),
            [0.0; 3]
        );
    }

    #[test]
    fn path_depth_controls_indirect_rays() {
        let shallow = path(1, 1);
        let deep = path(1, 3);
        let (first, shallow_stats) = render(32, 24, shallow);
        let (second, deep_stats) = render(32, 24, deep);
        assert_ne!(first, second);
        assert!(deep_stats.rays > shallow_stats.rays);
    }
}
