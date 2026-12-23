//! 光照与纹理：均匀/平滑/Phong 三种着色，颜色/几何/环境/PBR 五种纹理。
//!
//! 所有函数都是纯函数，输入世界空间位置、法线与纹理坐标，输出线性 RGB。
//! 光照采用单方向光 + 环境项的 Blinn–Phong 模型：
//! `I = k_a I_a + k_d max(N·L,0) I_l + k_s max(N·H,0)^n I_l`，
//! 其中 `H = normalize(L+V)`、`n` 是光泽度。颜色/凹凸/环境纹理程序化生成；
//! `Image` 纹理读取 Blender 导出的 PNG，像素随可执行文件嵌入。

use crate::geometry::geom3d::{cross, dot, unit};
use crate::render::texture::TextureImage;
use std::sync::{LazyLock, OnceLock};

/// 着色方式。`Off` 保留旧的调色板纯色填充。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shading {
    Off,
    Flat,
    Gouraud,
    Phong,
}

/// 纹理方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Texture {
    None,
    /// 颜色纹理：UV 棋盘格。
    Color,
    /// 几何纹理：正弦高度场扰动法线。
    Bump,
    /// 环境纹理：按反射方向采样程序化天空。
    Environment,
    /// 基色 + 法线 + AO + 粗糙度 + 金属度，近似 metallic-roughness。
    Pbr,
    /// 第8页花瓶专用的基色/法线/AO/粗糙度/金属度贴图。
    VasePbr,
}

/// 一组 PBR 贴图；自发光可以缺省。
struct PbrSet {
    base: &'static TextureImage,
    normal: &'static TextureImage,
    ao: &'static TextureImage,
    roughness: &'static TextureImage,
    metallic: &'static TextureImage,
    emissive: Option<&'static TextureImage>,
}

fn legacy_pbr_set() -> &'static PbrSet {
    static SET: LazyLock<PbrSet> = LazyLock::new(|| PbrSet {
        base: image_texture(),
        normal: normal_texture(),
        ao: ao_texture(),
        roughness: roughness_texture(),
        metallic: metallic_texture(),
        emissive: Some(emissive_texture()),
    });
    &SET
}

fn vase_pbr_set() -> &'static PbrSet {
    static SET: LazyLock<PbrSet> = LazyLock::new(|| PbrSet {
        base: vase_base_texture(),
        normal: vase_normal_texture(),
        ao: vase_ao_texture(),
        roughness: vase_roughness_texture(),
        metallic: vase_metallic_texture(),
        emissive: None,
    });
    &SET
}

fn pbr_set(texture: Texture) -> Option<&'static PbrSet> {
    match texture {
        Texture::Pbr => Some(legacy_pbr_set()),
        Texture::VasePbr => Some(vase_pbr_set()),
        _ => None,
    }
}

/// Blinn–Phong/PBR 共用材质参数。
#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// 线性 RGB 基色；PBR 模式下会被基色贴图覆盖。
    pub base: [f64; 3],
    /// 镜面反射强度系数。
    pub specular: f64,
    /// Phong 高光指数；越大高光越集中。
    pub shininess: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base: [0.72, 0.74, 0.78],
            specular: 0.35,
            shininess: 40.0,
        }
    }
}

/// 方向光：`direction` 是从表面指向光源的单位向量。
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub direction: [f64; 3],
    /// 方向光的线性 RGB 强度。
    pub color: [f64; 3],
    /// 均匀环境光系数。
    pub ambient: f64,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            direction: unit([-0.45, 0.75, 0.55]),
            color: [1.0, 0.97, 0.92],
            ambient: 0.16,
        }
    }
}

/// 对一个表面点求颜色；法线不必预先归一化，背面会自动翻向观察者。
///
/// 步骤：构造 V/N；按纹理替换基色或扰动法线；计算 N·L 与半程向量 H；
/// 叠加环境、漫反射和高光；环境纹理最后用反射方向覆盖大部分颜色。
/// 光照用的是 Blinn-Phong 模型，统一封装在 shade::surface 里。输入是法线、世界坐标、相机位置、UV、材质、纹理和光源。先算法线和视线方向，法线如果背对相机就翻转；然后算漫反射 max(N·L, 0)，用半程向量 H = normalize(L + V) 算高光 max(N·H, 0)^shininess，最后把环境光、漫反射和高光相加，量化成 RGB。三种着色方式的区别在于 surface 在哪里调用：Flat 每个三角形只在质心算一次，所以能看到明显的三角面；Gouraud 在三个顶点各自算光照再插值颜色，球面有明暗过渡但高光不够细；Phong 在光栅化时逐像素插值法线和 UV，再逐像素调用 surface，高光最细，所以页面上三个球并排对比。
pub(crate) fn surface(
    normal: [f64; 3],
    world: [f64; 3],
    eye: [f64; 3],
    uv: [f64; 2],
    material: Material,
    texture: Texture,
    light: Light,
) -> [f64; 3] {
    let view = normalize_or(
        [eye[0] - world[0], eye[1] - world[1], eye[2] - world[2]],
        [0., 0., 1.],
    );
    let mut normal = normalize_or(normal, [0., 1., 0.]);
    // 法线朝向观察者，保证从物体内部或背面观察时漫反射仍然是亮的。
    if dot(normal, view) < 0.0 {
        normal = normal.map(|v| -v);
    }

    let mut base = material.base;
    let mut ao = 1.0;
    let mut pbr_maps = None;
    // 颜色/图片纹理替换基色；凹凸纹理只改法线；环境纹理在最后单独处理。
    if texture == Texture::Color {
        base = checker(uv);
    } else if let Some(maps) = pbr_set(texture) {
        base = maps.base.sample(uv);
        ao = maps.ao.sample(uv)[0];
        pbr_maps = Some((
            maps.roughness.sample(uv)[0],
            maps.metallic.sample(uv)[0],
            maps.emissive
                .map(|image| image.sample(uv))
                .unwrap_or([0.0; 3]),
        ));
    }
    if texture == Texture::Bump {
        normal = bump(normal, uv);
    }

    let to_light = normalize_or(light.direction, [0., 1., 0.]);
    // Lambert 漫反射；halfway 是光线方向与视线方向的角平分线，
    // 用它代替反射向量可以减少一次点乘，这是 Blinn–Phong 的经典优化。
    let diffuse = dot(normal, to_light).max(0.0);
    let halfway = normalize_or(
        [
            to_light[0] + view[0],
            to_light[1] + view[1],
            to_light[2] + view[2],
        ],
        view,
    );
    let highlight = if diffuse > 0.0 {
        material.specular * dot(normal, halfway).max(0.0).powf(material.shininess)
    } else {
        0.0
    };

    let mut color = if let Some((roughness, metallic, emissive)) = pbr_maps {
        // 近似的 metallic-roughness：金属没有漫反射，介电材质使用 4% 的 F0。
        let roughness = roughness.clamp(0.04, 1.0);
        let metallic = metallic.clamp(0.0, 1.0);
        let shininess = (2.0 / (roughness * roughness).powi(2) - 2.0).clamp(1.0, 1024.0);
        let diffuse_color = base.map(|value| value * (1.0 - metallic));
        let specular = base.map(|value| 0.04 + (value - 0.04) * metallic);
        let specular_term = if diffuse > 0.0 {
            specular.map(|value| value * dot(normal, halfway).max(0.0).powf(shininess))
        } else {
            [0.0; 3]
        };
        // 没有环境贴图时，金属的漫反射为零会变成黑块；用 F0 乘环境项
        // 近似 IBL 的最低限度环境反射，保持金属材质可读。
        let ambient_specular = specular.map(|value| value * light.ambient * ao * 3.0);
        std::array::from_fn(|channel| {
            diffuse_color[channel] * (light.ambient * ao + diffuse * light.color[channel] * ao)
                + specular_term[channel] * light.color[channel]
                + ambient_specular[channel]
                + emissive[channel] * 1.5
        })
    } else {
        std::array::from_fn(|channel| {
            base[channel] * (light.ambient * ao + diffuse * light.color[channel] * ao)
                + highlight * light.color[channel]
        })
    };

    if texture == Texture::Environment {
        let reflected = reflect([-view[0], -view[1], -view[2]], normal);
        let environment = environment(reflected);
        // 环境纹理以反射为主，保留少量漫反射避免完全失去体积感。
        color = std::array::from_fn(|channel| color[channel] * 0.22 + environment[channel] * 0.95);
    }
    color
}

/// Blender 贴图随二进制嵌入，首次使用时解码；固定资产不需要运行时文件。
fn image_texture() -> &'static TextureImage {
    static IMAGE: OnceLock<TextureImage> = OnceLock::new();
    IMAGE.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_texture.png"
        )))
        .expect("嵌入的 Blender 纹理 PNG 必须可解码")
    })
}

/// Blender 法线贴图随二进制嵌入；由 make_model.py 的高度场生成。
fn normal_texture() -> &'static TextureImage {
    static NORMAL: OnceLock<TextureImage> = OnceLock::new();
    NORMAL.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_normal.png"
        )))
        .expect("嵌入的 Blender 法线 PNG 必须可解码")
    })
}

/// 用切线空间法线贴图扰动表面法线。
///
/// `tangent` 与 `bitangent` 由光栅化器按三角形 UV 导数求出；这里先对它们做
/// Gram–Schmidt 正交化，避免非均匀缩放或三角形畸变把 TBN 拉斜。
pub(crate) fn normal_map_normal(
    normal: [f64; 3],
    tangent: [f64; 3],
    bitangent: [f64; 3],
    uv: [f64; 2],
    texture: Texture,
) -> [f64; 3] {
    let normal = normalize_or(normal, [0., 1., 0.]);
    let tangent = normalize_or(
        [
            tangent[0] - normal[0] * dot(normal, tangent),
            tangent[1] - normal[1] * dot(normal, tangent),
            tangent[2] - normal[2] * dot(normal, tangent),
        ],
        [1., 0., 0.],
    );
    let bitangent = normalize_or(
        [
            bitangent[0]
                - normal[0] * dot(normal, bitangent)
                - tangent[0] * dot(tangent, bitangent),
            bitangent[1]
                - normal[1] * dot(normal, bitangent)
                - tangent[1] * dot(tangent, bitangent),
            bitangent[2]
                - normal[2] * dot(normal, bitangent)
                - tangent[2] * dot(tangent, bitangent),
        ],
        cross(normal, tangent),
    );
    let sample = pbr_set(texture)
        .map(|maps| maps.normal)
        .unwrap_or_else(normal_texture)
        .sample(uv);
    let local = [
        sample[0] * 2.0 - 1.0,
        sample[1] * 2.0 - 1.0,
        sample[2] * 2.0 - 1.0,
    ];
    normalize_or(
        [
            tangent[0] * local[0] + bitangent[0] * local[1] + normal[0] * local[2],
            tangent[1] * local[0] + bitangent[1] * local[1] + normal[1] * local[2],
            tangent[2] * local[0] + bitangent[2] * local[1] + normal[2] * local[2],
        ],
        normal,
    )
}

/// Blender 粗糙度贴图；只使用灰度通道。
fn roughness_texture() -> &'static TextureImage {
    static ROUGHNESS: OnceLock<TextureImage> = OnceLock::new();
    ROUGHNESS.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_roughness.png"
        )))
        .expect("嵌入的 Blender 粗糙度 PNG 必须可解码")
    })
}

/// Blender 金属度贴图；只使用灰度通道。
fn metallic_texture() -> &'static TextureImage {
    static METALLIC: OnceLock<TextureImage> = OnceLock::new();
    METALLIC.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_metallic.png"
        )))
        .expect("嵌入的 Blender 金属度 PNG 必须可解码")
    })
}

/// Blender 自发光贴图；RGB 通道直接加到最终颜色。
fn emissive_texture() -> &'static TextureImage {
    static EMISSIVE: OnceLock<TextureImage> = OnceLock::new();
    EMISSIVE.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_emissive.png"
        )))
        .expect("嵌入的 Blender 自发光 PNG 必须可解码")
    })
}

/// 第8页花瓶基色贴图。
fn vase_base_texture() -> &'static TextureImage {
    static IMAGE: LazyLock<TextureImage> = LazyLock::new(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/antique_vase_base.png"
        )))
        .expect("嵌入的花瓶基色 PNG 必须可解码")
    });
    &IMAGE
}

/// 第8页花瓶法线贴图。
fn vase_normal_texture() -> &'static TextureImage {
    static IMAGE: LazyLock<TextureImage> = LazyLock::new(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/antique_vase_normal.png"
        )))
        .expect("嵌入的花瓶法线 PNG 必须可解码")
    });
    &IMAGE
}

/// 第8页花瓶 AO 贴图。
fn vase_ao_texture() -> &'static TextureImage {
    static IMAGE: LazyLock<TextureImage> = LazyLock::new(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/antique_vase_ao.png"
        )))
        .expect("嵌入的花瓶 AO PNG 必须可解码")
    });
    &IMAGE
}

/// 第8页花瓶粗糙度贴图。
fn vase_roughness_texture() -> &'static TextureImage {
    static IMAGE: LazyLock<TextureImage> = LazyLock::new(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/antique_vase_roughness.png"
        )))
        .expect("嵌入的花瓶粗糙度 PNG 必须可解码")
    });
    &IMAGE
}

/// 第8页花瓶金属度贴图。
fn vase_metallic_texture() -> &'static TextureImage {
    static IMAGE: LazyLock<TextureImage> = LazyLock::new(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/antique_vase_metallic.png"
        )))
        .expect("嵌入的花瓶金属度 PNG 必须可解码")
    });
    &IMAGE
}

/// Blender 环境光遮蔽贴图；只使用灰度通道。
fn ao_texture() -> &'static TextureImage {
    static AO: OnceLock<TextureImage> = OnceLock::new();
    AO.get_or_init(|| {
        TextureImage::from_png(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/blender_model_ao.png"
        )))
        .expect("嵌入的 Blender AO PNG 必须可解码")
    })
}

/// UV 棋盘格颜色纹理：8×8 格，红白相间。
pub(crate) fn checker(uv: [f64; 2]) -> [f64; 3] {
    let cells = 8.0;
    let cell_x = (uv[0] * cells).floor() as i64;
    let cell_y = (uv[1] * cells).floor() as i64;
    if (cell_x + cell_y).rem_euclid(2) == 0 {
        [0.86, 0.24, 0.18]
    } else {
        [0.94, 0.90, 0.82]
    }
}

/// 几何纹理：用 8 周期的正弦高度场求切线空间法线扰动。
///
/// 高度场 `h(u,v)=0.5 sin(2πfu) sin(2πfv)`，代码取它的两个偏导数作为
/// 斜率，再沿切线/副切线方向推法线。这里用世界 up 构造近似切线基，
/// 对球体和硬表面网格足够稳定；严格做法是使用 OBJ 的逐顶点切线。
fn bump(normal: [f64; 3], uv: [f64; 2]) -> [f64; 3] {
    const FREQUENCY: f64 = 8.0;
    let (sin_u, cos_u) = (uv[0] * std::f64::consts::TAU * FREQUENCY).sin_cos();
    let (sin_v, cos_v) = (uv[1] * std::f64::consts::TAU * FREQUENCY).sin_cos();
    let slope_u = 0.5 * std::f64::consts::TAU * FREQUENCY * cos_u * sin_v;
    let slope_v = 0.5 * std::f64::consts::TAU * FREQUENCY * sin_u * cos_v;

    let helper = if normal[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let tangent = normalize_or(cross(helper, normal), [1., 0., 0.]);
    let bitangent = cross(normal, tangent);
    let strength = 0.018;
    normalize_or(
        [
            normal[0] - strength * (slope_u * tangent[0] + slope_v * bitangent[0]),
            normal[1] - strength * (slope_u * tangent[1] + slope_v * bitangent[1]),
            normal[2] - strength * (slope_u * tangent[2] + slope_v * bitangent[2]),
        ],
        normal,
    )
}

/// 程序化环境纹理：天顶/地平线/地面渐变 + 一个太阳亮斑。
///
/// 输入是反射方向；y 分量决定天空/地面，太阳方向与反射方向的点积
/// 取高次幂形成小而亮的太阳光斑。
fn environment(direction: [f64; 3]) -> [f64; 3] {
    let direction = normalize_or(direction, [0., 1., 0.]);
    let sky = if direction[1] >= 0.0 {
        mix([0.95, 0.62, 0.34], [0.10, 0.28, 0.68], direction[1].sqrt())
    } else {
        mix(
            [0.95, 0.62, 0.34],
            [0.06, 0.06, 0.07],
            (-direction[1]).sqrt(),
        )
    };
    let sun = unit([-0.45, 0.72, 0.55]);
    let highlight = dot(direction, sun).max(0.0).powf(220.0);
    [
        sky[0] + highlight * 0.9,
        sky[1] + highlight * 0.85,
        sky[2] + highlight * 0.7,
    ]
}

/// 把线性 RGB（通常大于 1）夹到 [0,1] 后量化为 `0x00RRGGBB`。
pub(crate) fn to_u32(color: [f64; 3]) -> u32 {
    let channel = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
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

/// 逐通道线性插值：`t=0` 返回 a，`t=1` 返回 b。
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// 归一化三维向量；长度为零或非有限时使用 `fallback`。
fn normalize_or(vector: [f64; 3], fallback: [f64; 3]) -> [f64; 3] {
    let length = dot(vector, vector).sqrt();
    if length.is_finite() && length > 1e-12 {
        vector.map(|value| value / length)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checker_alternates_and_wraps() {
        assert_ne!(checker([0.01, 0.01]), checker([0.14, 0.01]));
        assert_eq!(checker([0.0, 0.0]), checker([1.0, 0.0]));
        assert_eq!(checker([0.25, 0.25]), checker([0.75, 0.75]));
    }

    #[test]
    fn normal_map_perturbs_normal_and_keeps_unit_length() {
        let normal = [0.0, 0.0, 1.0];
        let perturbed = normal_map_normal(
            normal,
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.01, 0.01],
            Texture::Pbr,
        );
        assert_ne!(perturbed, normal);
        assert!((perturbed.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn bump_perturbs_normals_but_keeps_unit_length() {
        let normal = unit([0.3, 0.8, 0.5]);
        let bumped = bump(normal, [0.13, 0.27]);
        assert_ne!(bumped, normal);
        assert!((dot(bumped, bumped) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn environment_has_bright_sun_and_dark_ground() {
        let sun = environment(unit([-0.45, 0.72, 0.55]));
        let ground = environment([0., -1., 0.]);
        assert!(sun[0] > ground[0] + 0.5);
        assert!(sun.iter().all(|value| value.is_finite()));
    }

    #[test]
    fn vase_pbr_maps_decode() {
        let maps = vase_pbr_set();
        for image in [
            maps.base,
            maps.normal,
            maps.ao,
            maps.roughness,
            maps.metallic,
        ] {
            assert_eq!((image.width, image.height), (1024, 1024));
            assert!(image.pixels.iter().any(|pixel| *pixel != image.pixels[0]));
        }
        assert!(maps.emissive.is_none());
    }

    #[test]
    fn light_direction_changes_diffuse_and_specular() {
        let material = Material::default();
        let light = Light::default();
        let front = surface(
            [0., 0., 1.],
            [0., 0., 0.],
            [0., 0., 5.],
            [0., 0.],
            material,
            Texture::None,
            light,
        );
        let side = surface(
            [0., 0., 1.],
            [0., 0., 0.],
            [0., 0., 5.],
            [0., 0.],
            material,
            Texture::None,
            Light {
                direction: unit([0., 0., -1.]),
                ..light
            },
        );
        assert!(front.iter().zip(side).any(|(a, b)| (a - b).abs() > 0.1));
    }
}
