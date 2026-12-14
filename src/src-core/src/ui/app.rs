//! 应用状态与交互：页面分派、变换参数与键盘映射。

use crate::geometry::geom2d::Mat3;
use crate::geometry::geom3d::Mat4;
use crate::model::mesh::Mesh;
use crate::render::canvas::Canvas;
use crate::render::pipeline::Rasterizer;
use crate::render::raytrace;
use crate::ui::pages;
#[cfg(feature = "legacy-minifb")]
use minifb::{Key, KeyRepeat, Window};
use std::io;
use std::path::Path;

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
    pub(crate) canvas: Canvas,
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
    /// 创建应用状态：加载内嵌 Blender 模型，建立 1.5 倍画布与固定光栅化器，
    /// 并写入七页演示的默认相机、变换和光追参数。
    pub fn new() -> Self {
        Self {
            canvas: Canvas::new_scaled(WIDTH, HEIGHT, UI_SCALE),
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

    /// 每帧入口：F7 页首次进入或参数变化时重算光线跟踪，其余页面只重绘 UI。
    ///
    /// 光追结果缓存在 `rt_image`，避免 60 FPS 下每帧重复追踪同一张图；
    /// 切换阴影/反射开关或按 R 时把缓存置空，下一帧自然重算。
    /// F7 首次进入或参数变化后重算光追缓存；旧窗口和 scene 共用。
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

    pub fn render(&mut self) {
        self.ensure_raytrace();
        pages::draw(self);
    }

    /// 切换当前演示页；无窗口 shot 入口也使用它。
    pub fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
    }

    /// 当前物理像素画布，供旧窗口入口读取尺寸和像素。
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// 保存当前画布为 PPM。
    pub fn save_ppm(&self, path: &Path) -> io::Result<()> {
        self.canvas.save_ppm(path)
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

    /// 先绘制当前帧，再按需保存，保证页面编号与像素一致。
    pub fn render_and_save(&mut self, save_requested: bool, output_dir: &Path) -> io::Result<()> {
        self.render();
        if save_requested {
            let name = format!("graphics-lab-page{}.ppm", self.mode + 1);
            self.canvas.save_ppm(&output_dir.join(&name))?;
            println!("已保存 {name}");
        }
        Ok(())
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

    /// 处理当前帧的键盘输入，返回是否在本帧绘制后保存 PPM。
    #[cfg(feature = "legacy-minifb")]
    pub fn update(&mut self, window: &Window) -> bool {
        let pressed = |key| window.is_key_pressed(key, KeyRepeat::No);
        for (key, mode) in [
            (Key::F1, 0),
            (Key::F2, 1),
            (Key::F3, 2),
            (Key::F4, 3),
            (Key::F5, 4),
            (Key::F6, 5),
            (Key::F7, 6),
        ] {
            if pressed(key) {
                self.mode = mode;
            }
        }

        if self.mode == 2 && pressed(Key::T) {
            self.clip_test = !self.clip_test;
        }
        if self.mode == 3 {
            if pressed(Key::C) {
                self.cull = !self.cull;
            }
            if pressed(Key::Z) {
                self.depth = !self.depth;
            }
            if pressed(Key::R) {
                self.reverse = !self.reverse;
            }
            self.update_3d(window);
            for (key, projection) in [
                (Key::Key1, Projection::OnePoint),
                (Key::Key2, Projection::TwoPoint),
                (Key::Key3, Projection::ThreePoint),
                (Key::Key4, Projection::Orthographic),
            ] {
                if pressed(key) {
                    self.projection = projection;
                    self.reset_model_pose();
                }
            }
        } else if self.mode == 1 {
            self.update_2d(window);
        } else if self.mode == 6 {
            if pressed(Key::Key1) {
                self.rt_shadows = !self.rt_shadows;
                self.rt_image = None;
            }
            if pressed(Key::Key2) {
                self.rt_reflections = !self.rt_reflections;
                self.rt_image = None;
            }
            if pressed(Key::R) {
                self.rt_image = None;
            }
        }
        pressed(Key::S)
    }

    /// 三维页：Shift+方向键移动变换中心，否则旋转模型。
    #[cfg(feature = "legacy-minifb")]
    fn update_3d(&mut self, window: &Window) {
        let pivot_mode = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let arrows = [
            // 键, 中心轴/符号, 旋转轴/符号
            (Key::Left, 0, -1., 1, -1.),
            (Key::Right, 0, 1., 1, 1.),
            (Key::Up, 1, 1., 0, -1.),
            (Key::Down, 1, -1., 0, 1.),
            (Key::J, 2, -1., 2, -1.),
            (Key::L, 2, 1., 2, 1.),
        ];
        for (key, pivot_axis, pivot_sign, rotate_axis, rotate_sign) in arrows {
            if !window.is_key_down(key) {
                continue;
            }
            if pivot_mode {
                self.pivot3[pivot_axis] += 0.01 * pivot_sign;
            } else {
                self.rotation3[rotate_axis] += 0.025 * rotate_sign;
            }
        }
        // Q/E 缩放 X，U/O 缩放 Y，[/] 缩放 Z；三个轴独立，便于演示非均匀缩放。
        for (key, axis, delta) in [
            (Key::Q, 0, -0.01),
            (Key::E, 0, 0.01),
            (Key::U, 1, -0.01),
            (Key::O, 1, 0.01),
            (Key::LeftBracket, 2, -0.01),
            (Key::RightBracket, 2, 0.01),
        ] {
            if window.is_key_down(key) {
                self.scale3[axis] = (self.scale3[axis] + delta).clamp(0.25, 2.5);
            }
        }
        for (key, axis, sign) in [
            (Key::I, 1, 1.),
            (Key::K, 1, -1.),
            (Key::H, 0, -1.),
            (Key::Semicolon, 0, 1.),
            (Key::N, 2, 1.),
            (Key::B, 2, -1.),
        ] {
            if window.is_key_down(key) {
                self.translation3[axis] += 0.01 * sign;
            }
        }
        // 5/6/7 分别独立开关 YZ / XZ / XY 平面的镜像。
        for (key, axis) in [(Key::Key5, 0), (Key::Key6, 1), (Key::Key7, 2)] {
            if window.is_key_pressed(key, KeyRepeat::No) {
                self.mirror3[axis] = !self.mirror3[axis];
            }
        }
        if window.is_key_down(Key::PageUp) {
            self.shear3 = (self.shear3 + 0.002).min(0.8);
        }
        if window.is_key_down(Key::PageDown) {
            self.shear3 = (self.shear3 - 0.002).max(-0.8);
        }
    }

    /// 二维页：方向键旋转/移动中心，IJKL 平移，QE/UO 缩放。
    #[cfg(feature = "legacy-minifb")]
    fn update_2d(&mut self, window: &Window) {
        if window.is_key_down(Key::Left) {
            self.angle -= 0.03;
        }
        if window.is_key_down(Key::Right) {
            self.angle += 0.03;
        }
        if window.is_key_down(Key::Up) {
            self.pivot[1] -= 1.;
        }
        if window.is_key_down(Key::Down) {
            self.pivot[1] += 1.;
        }
        if window.is_key_down(Key::A) {
            self.pivot[0] -= 1.;
        }
        if window.is_key_down(Key::D) {
            self.pivot[0] += 1.;
        }
        for (key, axis, sign) in [
            (Key::I, 1, -1.),
            (Key::K, 1, 1.),
            (Key::J, 0, -1.),
            (Key::L, 0, 1.),
        ] {
            if window.is_key_down(key) {
                self.shift[axis] += sign;
            }
        }
        if window.is_key_down(Key::Q) {
            self.scale[0] = (self.scale[0] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::E) {
            self.scale[0] = (self.scale[0] + 0.01).min(3.);
        }
        if window.is_key_down(Key::U) {
            self.scale[1] = (self.scale[1] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::O) {
            self.scale[1] = (self.scale[1] + 0.01).min(3.);
        }
        if window.is_key_pressed(Key::M, KeyRepeat::No) {
            self.reflect2 = !self.reflect2;
        }
        if window.is_key_down(Key::PageUp) {
            self.shear = (self.shear + 0.01).min(1.);
        }
        if window.is_key_down(Key::PageDown) {
            self.shear = (self.shear - 0.01).max(-1.);
        }
    }

    /// 把 F4 的三维旋转、平移、中心、缩放、镜像和错切恢复为初始值。
    #[cfg(any(test, feature = "legacy-minifb"))]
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
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SnapshotDir(PathBuf);

    impl SnapshotDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "graphics-lab-save-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for SnapshotDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn ppm_bytes(app: &App) -> Vec<u8> {
        let mut bytes =
            format!("P6\n{} {}\n255\n", app.canvas.width, app.canvas.height).into_bytes();
        for &pixel in &app.canvas.pixels {
            bytes.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]);
        }
        bytes
    }

    #[test]
    fn every_demonstration_page_renders_a_nonblank_image() {
        let mut app = App::new();
        app.rt_samples = 1;
        for mode in 0..7 {
            app.mode = mode;
            app.render();
            assert!(app.canvas.pixels.iter().any(|&p| p != pages::COLOR_BG));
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
    fn saving_after_page_switch_and_transform_uses_the_current_frame() {
        let dir = SnapshotDir::new();
        let mut app = App::new();
        app.render_and_save(false, &dir.0).unwrap();
        let previous_page = app.canvas.pixels.clone();

        app.mode = 1;
        app.shift = [20.0, -10.0];
        app.render_and_save(true, &dir.0).unwrap();
        let filename = dir.0.join("graphics-lab-page2.ppm");
        let first_save = fs::read(&filename).unwrap();
        assert_eq!(first_save, ppm_bytes(&app));
        assert_ne!(app.canvas.pixels, previous_page);
        assert!(!dir.0.join("graphics-lab-page1.ppm").exists());

        app.angle += 0.5;
        app.render_and_save(true, &dir.0).unwrap();
        let second_save = fs::read(&filename).unwrap();
        assert_eq!(second_save, ppm_bytes(&app));
        assert_ne!(first_save, second_save);

        app.render_and_save(true, &dir.0).unwrap();
        assert_eq!(fs::read(filename).unwrap(), second_save);
    }

    #[test]
    fn saving_failure_keeps_the_rendered_frame_and_allows_the_next_save() {
        let dir = SnapshotDir::new();
        let invalid_dir = dir.0.join("regular-file");
        fs::write(&invalid_dir, b"occupied").unwrap();
        let mut app = App::new();
        app.mode = 1;

        app.render_and_save(false, &invalid_dir).unwrap();
        let previous_frame = app.canvas.pixels.clone();
        app.shift[0] += 40.0;
        assert!(app.render_and_save(true, &invalid_dir).is_err());
        assert_ne!(app.canvas.pixels, previous_frame);
        app.render_and_save(true, &dir.0).unwrap();
        assert_eq!(
            fs::read(dir.0.join("graphics-lab-page2.ppm")).unwrap(),
            ppm_bytes(&app)
        );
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
            app.render();
            images.push(app.canvas.pixels.clone());
        }
        for (i, left) in images.iter().enumerate() {
            for (j, right) in images.iter().enumerate().skip(i + 1) {
                assert_ne!(left, right, "投影 {i} 与 {j} 结果相同");
            }
        }
    }
}
