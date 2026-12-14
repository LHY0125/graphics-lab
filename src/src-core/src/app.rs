//! 渲染状态：页面、相机参数、变换、模型与光追缓存。
//!
//! 本模块不再包含窗口或界面绘制；Vue 通过 `CoreSession` 修改这里的唯一状态。

use crate::geometry::geom2d::Mat3;
use crate::geometry::geom3d::Mat4;
use crate::model::mesh::Mesh;
use crate::render::pipeline::Rasterizer;
use crate::render::raytrace;

pub(crate) const WIDTH: usize = 960;
pub(crate) const HEIGHT: usize = 640;
/// 逻辑布局到物理像素的统一倍率；1440×960 窗口在高 DPI 下仍按物理像素绘制。
pub(crate) const UI_SCALE: f64 = 1.5;
/// 光线跟踪页的渲染分辨率，与左侧视口一致。
pub(crate) const RT_WIDTH: usize = 670;
pub(crate) const RT_HEIGHT: usize = 478;
pub(crate) const RT_PIXEL_WIDTH: usize = 1005;
pub(crate) const RT_PIXEL_HEIGHT: usize = 717;

/// 一点、两点、三点透视与正交投影。
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Projection {
    OnePoint,
    TwoPoint,
    ThreePoint,
    Orthographic,
}

pub struct App {
    pub(crate) rasterizer: Rasterizer,
    pub(crate) model: Mesh,
    pub(crate) sphere: Mesh,
    pub(crate) mode: usize,
    pub(crate) projection: Projection,
    pub(crate) cull: bool,
    pub(crate) depth: bool,
    pub(crate) reverse: bool,
    // 光线跟踪页：开关、缓存与统计。
    pub(crate) rt_shadows: bool,
    pub(crate) rt_reflections: bool,
    pub(crate) rt_image: Option<Vec<u32>>,
    pub(crate) rt_stats: Option<raytrace::Stats>,
    pub(crate) rt_samples: usize,
    // 二维变换：旋转角、变换中心、平移、缩放、错切与镜像。
    pub(crate) angle: f64,
    pub(crate) pivot: [f64; 2],
    pub(crate) shift: [f64; 2],
    pub(crate) scale: [f64; 2],
    pub(crate) shear: f64,
    pub(crate) reflect2: bool,
    pub(crate) clip_test: bool,
    // 三维变换：三轴旋转角、平移、任意中心、非均匀缩放、三轴镜像与错切。
    pub(crate) rotation3: [f64; 3],
    pub(crate) translation3: [f64; 3],
    pub(crate) pivot3: [f64; 3],
    /// x/y/z 三个轴各自的缩放倍率。
    pub(crate) scale3: [f64; 3],
    /// 是否关于 YZ / XZ / XY 平面取镜像；可同时开启多个轴。
    pub(crate) mirror3: [bool; 3],
    pub(crate) shear3: f64,
}

impl App {
    /// 创建渲染状态：加载内嵌 Blender 模型，建立固定光栅化器，
    /// 并写入七页演示的默认相机、变换和光追参数。
    pub fn new() -> Self {
        Self {
            rasterizer: Rasterizer::new(1005, 726),
            model: Mesh::from_obj(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/blender_model.obj"
            )))
            .expect("嵌入的 Blender OBJ 必须有效")
            .normalized(),
            sphere: Mesh::sphere(40, 24),
            mode: 0,
            projection: Projection::OnePoint,
            cull: false,
            depth: true,
            reverse: false,
            rt_shadows: true,
            rt_reflections: true,
            rt_image: None,
            rt_stats: None,
            rt_samples: 2,
            angle: 0.48,
            pivot: [210., 240.],
            shift: [0., 0.],
            scale: [1., 1.],
            shear: 0.24,
            reflect2: false,
            clip_test: false,
            // 默认给一个轻微三分之四视角，避免一点透视下只看到正面的平板。
            rotation3: [0.18, -0.52, 0.0],
            translation3: [0.; 3],
            pivot3: [0.; 3],
            scale3: [1.; 3],
            mirror3: [false; 3],
            shear3: 0.,
        }
    }

    /// F7 首次进入或参数变化后重算光追缓存，避免重复追踪同一张图。
    pub(crate) fn ensure_raytrace(&mut self) {
        if self.mode == 6 && self.rt_image.is_none() {
            let (image, stats) = raytrace::render(
                RT_PIXEL_WIDTH,
                RT_PIXEL_HEIGHT,
                self.rt_shadows,
                self.rt_reflections,
                self.rt_samples,
            );
            self.rt_image = Some(image);
            self.rt_stats = Some(stats);
        }
    }

    /// 切换当前演示页。
    pub fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
    }

    /// 恢复七页演示的默认视图参数；Vue 的“重置”命令使用。
    pub(crate) fn reset_view(&mut self) {
        self.projection = Projection::OnePoint;
        self.cull = false;
        self.depth = true;
        self.reverse = false;
        self.rt_shadows = true;
        self.rt_reflections = true;
        self.rt_image = None;
        self.rt_stats = None;
        self.rt_samples = 2;
        self.angle = 0.48;
        self.pivot = [210., 240.];
        self.shift = [0., 0.];
        self.scale = [1., 1.];
        self.shear = 0.24;
        self.reflect2 = false;
        self.clip_test = false;
        self.rotation3 = [0.18, -0.52, 0.0];
        self.translation3 = [0.; 3];
        self.pivot3 = [0.; 3];
        self.scale3 = [1.; 3];
        self.mirror3 = [false; 3];
        self.shear3 = 0.;
        self.mode = 0;
    }

    /// 二维复合变换，按矩阵从右到左作用于点：
    ///
    /// `T(shift) * T(pivot) * R * H * M * S * T(-pivot)`
    ///
    /// 即先把变换中心移到原点，依次做缩放、镜像、错切、旋转，再移回中心，
    /// 最后叠加用户平移。`about` 内部就是这一对平移的共轭。
    pub(crate) fn transform_2d(&self) -> Mat3 {
        let operation = Mat3::rotation(self.angle)
            * Mat3::shear(self.shear, 0.0)
            * if self.reflect2 {
                Mat3::reflect_x()
            } else {
                Mat3::IDENTITY
            }
            * Mat3::scale(self.scale[0], self.scale[1]);
        Mat3::translation(self.shift[0], self.shift[1]) * operation.about(self.pivot)
    }

    /// 三维复合变换，顺序与二维一致：缩放 → 镜像 → 错切 → 旋转 → 绕中心 → 平移。
    ///
    /// 三个缩放轴分别由 `scale3` 控制；三个镜像面可独立开关，
    /// 乘积矩阵的行列式符号等于 `(-1)^(开启的镜像数)`。
    pub(crate) fn transform_3d(&self) -> Mat4 {
        let mut mirror = Mat4::IDENTITY;
        for (axis, enabled) in self.mirror3.iter().enumerate() {
            if *enabled {
                mirror = mirror * Mat4::reflect(axis);
            }
        }
        let operation = Mat4::rotation(2, self.rotation3[2])
            * Mat4::rotation(1, self.rotation3[1])
            * Mat4::rotation(0, self.rotation3[0])
            * Mat4::shear(0, self.shear3)
            * Mat4::scale(self.scale3)
            * mirror;
        Mat4::translation(self.translation3) * operation.about(self.pivot3)
    }

    /// 奇数个镜像会翻转顶点绕序，光栅化器据此翻转背面判定。
    pub(crate) fn mirror_flips_winding(&self) -> bool {
        self.mirror3.iter().filter(|&&enabled| enabled).count() % 2 == 1
    }

    /// 把模型页的三维旋转、平移、中心、缩放、镜像和错切恢复为初始值。
    #[cfg(test)]
    fn reset_model_pose(&mut self) {
        self.rotation3 = [0.; 3];
        self.translation3 = [0.; 3];
        self.pivot3 = [0.; 3];
        self.scale3 = [1.; 3];
        self.mirror3 = [false; 3];
        self.shear3 = 0.;
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene;

    #[test]
    fn every_demonstration_page_renders_a_nonblank_image() {
        let mut app = App::new();
        app.rt_samples = 1;
        for mode in 0..7 {
            app.mode = mode;
            let canvas = scene::render_viewport(&mut app, mode);
            assert!(canvas.pixels.iter().any(|&p| p != scene::COLOR_BG));
        }
    }

    #[test]
    fn arbitrary_pivot_stays_fixed_before_requested_translation() {
        let mut app = App::new();
        app.angle = 1.1;
        app.scale = [1.8, 0.7];
        app.shear = -0.4;
        app.reflect2 = true;
        app.shift = [13., -9.];
        let pivot = app.pivot;
        let result = app.transform_2d().apply(pivot);
        assert!((result[0] - (pivot[0] + 13.)).abs() < 1e-9);
        assert!((result[1] - (pivot[1] - 9.)).abs() < 1e-9);
    }

    #[test]
    fn three_d_scale_and_mirror_are_per_axis() {
        let mut app = App::new();
        app.rotation3 = [0.; 3];
        app.translation3 = [0.; 3];
        app.pivot3 = [0.; 3];
        app.shear3 = 0.;
        app.scale3 = [2., 3., 4.];
        app.mirror3 = [true, false, false];

        let point = app.transform_3d().apply([1., 1., 1., 1.]);
        assert!((point[0] + 2.).abs() < 1e-12);
        assert!((point[1] - 3.).abs() < 1e-12);
        assert!((point[2] - 4.).abs() < 1e-12);
        assert!(app.mirror_flips_winding());

        app.mirror3 = [true, true, false];
        let point = app.transform_3d().apply([1., 1., 1., 1.]);
        assert!((point[0] + 2.).abs() < 1e-12);
        assert!((point[1] + 3.).abs() < 1e-12);
        assert!((point[2] - 4.).abs() < 1e-12);
        assert!(!app.mirror_flips_winding());

        app.mirror3 = [true, true, true];
        assert!(app.mirror_flips_winding());
    }

    #[test]
    fn four_projections_produce_distinct_images() {
        let mut app = App::new();
        app.mode = 3;
        let mut images = Vec::new();
        for projection in [
            Projection::OnePoint,
            Projection::TwoPoint,
            Projection::ThreePoint,
            Projection::Orthographic,
        ] {
            app.projection = projection;
            app.reset_model_pose();
            let canvas = scene::render_viewport(&mut app, 3);
            images.push(canvas.pixels);
        }
        for (i, left) in images.iter().enumerate() {
            for (j, right) in images.iter().enumerate().skip(i + 1) {
                assert_ne!(left, right, "投影 {i} 与 {j} 结果相同");
            }
        }
    }
}
