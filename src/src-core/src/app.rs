//! 渲染状态：页面、相机参数、变换、模型与光追缓存。
//!
//! 本模块不再包含窗口或界面绘制；Vue 通过 `CoreSession` 修改这里的唯一状态。

use crate::geometry::geom2d::Mat3;
use crate::geometry::geom3d::Mat4;
use crate::model::mesh::Mesh;
use crate::render::pipeline::Rasterizer;
use crate::render::raytrace;

use crate::config::{
    RAYTRACE_DEFAULT_IOR, RAYTRACE_DEFAULT_LIGHT_RADIUS, RAYTRACE_DEFAULT_PATH_DEPTH,
    RAYTRACE_DEFAULT_SAMPLES, RAYTRACE_DEFAULT_SHADOW_SAMPLES, RAYTRACE_DEFAULT_TRANSMISSION,
    RAYTRACE_PAGE, RT_VIEWPORT_HEIGHT, VIEWPORT_HEIGHT, VIEWPORT_WIDTH,
};

const DEFAULT_ANGLE_2D: f64 = 0.48;
const DEFAULT_PIVOT_2D: [f64; 2] = [210., 240.];
const DEFAULT_SHEAR_2D: [f64; 2] = [0.24, 0.0];
const DEFAULT_ROTATION_3D: [f64; 3] = [0.18, -0.52, 0.0];
const TWO_POINT_ROTATION_3D: [f64; 3] = [0.0, -0.52, 0.0];
const DEFAULT_CAMERA_FOV: f64 = 50.0;
pub(crate) const CAMERA_YAW_LIMIT: f64 = std::f64::consts::PI;
pub(crate) const CAMERA_PITCH_LIMIT: f64 = 80.0 * std::f64::consts::PI / 180.0;
pub(crate) const CAMERA_DISTANCE_MIN: f64 = 2.5;
pub(crate) const CAMERA_DISTANCE_MAX: f64 = 20.0;
pub(crate) const CAMERA_FOV_MIN: f64 = 20.0;
pub(crate) const CAMERA_FOV_MAX: f64 = 100.0;

/// 一点、两点、三点透视与正交投影。
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Projection {
    OnePoint,
    TwoPoint,
    ThreePoint,
    Orthographic,
}

/// 第7页光追渲染模式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RayMode {
    Whitted,
    PathTracing,
}

pub struct App {
    pub(crate) rasterizer: Rasterizer,
    pub(crate) model: Mesh,
    /// 第8页图形真实感展示使用的独立花瓶模型。
    pub(crate) vase_model: Mesh,
    /// 第8页线框阶段使用的稀疏线框笼，坐标已与 vase_model 对齐。
    pub(crate) vase_wireframe: Mesh,
    pub(crate) sphere: Mesh,
    pub(crate) mode: usize,
    pub(crate) projection: Projection,
    // 观察相机：绕原点的偏航/俯仰、距离与透视 FOV（度）。
    pub(crate) camera_yaw: f64,
    pub(crate) camera_pitch: f64,
    pub(crate) camera_distance: f64,
    pub(crate) camera_fov: f64,
    pub(crate) cull: bool,
    pub(crate) depth: bool,
    pub(crate) reverse: bool,
    // 光线跟踪页：开关、缓存与统计。
    pub(crate) rt_shadows: bool,
    pub(crate) rt_reflections: bool,
    pub(crate) rt_image: Option<Vec<u32>>,
    pub(crate) rt_stats: Option<raytrace::Stats>,
    pub(crate) rt_samples: usize,
    pub(crate) rt_mode: RayMode,
    pub(crate) rt_refraction: bool,
    pub(crate) rt_ior: f64,
    pub(crate) rt_transmission: f64,
    pub(crate) rt_light_radius: f64,
    pub(crate) rt_shadow_samples: usize,
    pub(crate) rt_path_depth: usize,
    // 二维变换：旋转角、变换中心、平移、缩放、错切与镜像。
    pub(crate) angle: f64,
    pub(crate) pivot: [f64; 2],
    pub(crate) shift: [f64; 2],
    pub(crate) scale: [f64; 2],
    /// 双方向错切 `[x_by_y, y_by_x]`。
    pub(crate) shear2: [f64; 2],
    /// 是否关于 X / Y 轴镜像；可同时开启。
    pub(crate) mirror2: [bool; 2],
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
    /// 并写入八页演示的默认相机、变换和光追参数。
    pub fn new() -> Self {
        Self {
            rasterizer: Rasterizer::new(VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
            model: Mesh::from_obj(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/blender_model.obj"
            )))
            .expect("嵌入的 Blender OBJ 必须有效")
            .normalized(),
            vase_model: Mesh::from_obj(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/antique_vase.obj"
            )))
            .expect("嵌入的 Poly Haven 花瓶 OBJ 必须有效")
            .normalized(),
            vase_wireframe: Mesh::from_obj(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/antique_vase_wireframe.obj"
            )))
            .expect("嵌入的花瓶线框 OBJ 必须有效"),
            sphere: Mesh::sphere(40, 24),
            mode: 0,
            projection: Projection::OnePoint,
            camera_yaw: 0.0,
            camera_pitch: 0.0,
            camera_distance: 6.0,
            camera_fov: DEFAULT_CAMERA_FOV,
            cull: false,
            depth: true,
            reverse: false,
            rt_shadows: true,
            rt_reflections: true,
            rt_image: None,
            rt_stats: None,
            rt_samples: RAYTRACE_DEFAULT_SAMPLES,
            rt_mode: RayMode::Whitted,
            rt_refraction: false,
            rt_ior: RAYTRACE_DEFAULT_IOR,
            rt_transmission: RAYTRACE_DEFAULT_TRANSMISSION,
            rt_light_radius: RAYTRACE_DEFAULT_LIGHT_RADIUS,
            rt_shadow_samples: RAYTRACE_DEFAULT_SHADOW_SAMPLES,
            rt_path_depth: RAYTRACE_DEFAULT_PATH_DEPTH,
            angle: DEFAULT_ANGLE_2D,
            pivot: DEFAULT_PIVOT_2D,
            shift: [0., 0.],
            scale: [1., 1.],
            shear2: DEFAULT_SHEAR_2D,
            mirror2: [false; 2],
            clip_test: false,
            // 默认给一个轻微三分之四视角，避免一点透视下只看到正面的平板。
            rotation3: DEFAULT_ROTATION_3D,
            translation3: [0.; 3],
            pivot3: [0.; 3],
            scale3: [1.; 3],
            mirror3: [false; 3],
            shear3: 0.,
        }
    }

    /// F7 首次进入或参数变化后重算光追缓存，避免重复追踪同一张图。
    pub(crate) fn ensure_raytrace(&mut self) {
        if self.mode == RAYTRACE_PAGE && self.rt_image.is_none() {
            let settings = raytrace::RenderSettings {
                mode: self.rt_mode,
                shadows: self.rt_shadows,
                reflections: self.rt_reflections,
                samples: self.rt_samples,
                refraction: self.rt_refraction,
                ior: self.rt_ior,
                transmission: self.rt_transmission,
                light_radius: self.rt_light_radius,
                shadow_samples: self.rt_shadow_samples,
                path_depth: self.rt_path_depth,
            };
            let (image, stats) = raytrace::render(VIEWPORT_WIDTH, RT_VIEWPORT_HEIGHT, settings);
            self.rt_image = Some(image);
            self.rt_stats = Some(stats);
        }
    }

    /// 切换当前演示页。
    pub fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
    }

    /// 投影预设对应的相机球坐标 `[yaw, pitch, distance]`。
    fn camera_preset(projection: Projection) -> [f64; 3] {
        match projection {
            Projection::OnePoint => [0.0, 0.0, 6.0],
            Projection::TwoPoint => [std::f64::consts::FRAC_PI_4, 0.0, 4.5_f64.hypot(4.5)],
            Projection::ThreePoint => {
                let horizontal = 4.5_f64.hypot(5.1);
                [
                    4.5_f64.atan2(5.1),
                    4.8_f64.atan2(horizontal),
                    horizontal.hypot(4.8),
                ]
            }
            Projection::Orthographic => {
                let horizontal = 3.4_f64.hypot(5.2);
                [
                    3.4_f64.atan2(5.2),
                    2.7_f64.atan2(horizontal),
                    horizontal.hypot(2.7),
                ]
            }
        }
    }

    /// 读取投影预设到相机状态，并恢复默认透视视场角。
    fn apply_camera_preset(&mut self) {
        let [yaw, pitch, distance] = Self::camera_preset(self.projection);
        self.camera_yaw = yaw;
        self.camera_pitch = pitch;
        self.camera_distance = distance;
        self.camera_fov = DEFAULT_CAMERA_FOV;
    }

    /// 由球坐标计算相机世界位置，目标始终为原点。
    pub(crate) fn camera_eye(&self) -> [f64; 3] {
        let cos_pitch = self.camera_pitch.cos();
        [
            self.camera_distance * cos_pitch * self.camera_yaw.sin(),
            self.camera_distance * self.camera_pitch.sin(),
            self.camera_distance * cos_pitch * self.camera_yaw.cos(),
        ]
    }

    /// 从 OBJ 文本加载新模型；解析失败或无面时保留原模型。
    pub(crate) fn load_model_from_obj(&mut self, source: &str) -> Result<(), String> {
        let mesh = Mesh::from_obj(source)
            .map_err(|error| format!("解析 OBJ 失败: {error}"))?
            .normalized();
        if mesh.triangles.is_empty() {
            return Err("OBJ 不含可渲染的三角形面".to_string());
        }
        self.model = mesh;
        Ok(())
    }

    /// 投影对应的模型旋转角：一点透视轴对正，两点透视仅绕 Y 轴偏转。
    fn projection_rotation(projection: Projection) -> [f64; 3] {
        match projection {
            Projection::OnePoint => [0.0, 0.0, 0.0],
            Projection::TwoPoint => TWO_POINT_ROTATION_3D,
            Projection::ThreePoint | Projection::Orthographic => DEFAULT_ROTATION_3D,
        }
    }

    /// 切换投影方式，并加载该投影预设的相机与模型旋转姿态。
    pub(crate) fn set_projection(&mut self, projection: Projection) {
        self.projection = projection;
        self.apply_camera_preset();
        self.align_projection();
    }

    /// 只对齐当前投影的模型旋转，保留平移、缩放、中心和镜像参数。
    pub(crate) fn align_projection(&mut self) {
        self.rotation3 = Self::projection_rotation(self.projection);
    }

    /// 重置当前页的视图参数，不切换页面。
    ///
    /// 模型页保留当前投影方式，并恢复该投影对应的模型旋转姿态。
    pub(crate) fn reset_page(&mut self) {
        match self.mode {
            1 => {
                self.angle = DEFAULT_ANGLE_2D;
                self.pivot = DEFAULT_PIVOT_2D;
                self.shift = [0., 0.];
                self.scale = [1., 1.];
                self.shear2 = DEFAULT_SHEAR_2D;
                self.mirror2 = [false; 2];
            }
            2 => self.clip_test = false,
            3 => {
                self.cull = false;
                self.depth = true;
                self.reverse = false;
                self.apply_camera_preset();
                self.translation3 = [0.; 3];
                self.pivot3 = [0.; 3];
                self.scale3 = [1.; 3];
                self.mirror3 = [false; 3];
                self.shear3 = 0.;
                self.rotation3 = Self::projection_rotation(self.projection);
            }
            6 => {
                self.rt_shadows = true;
                self.rt_reflections = true;
                self.rt_image = None;
                self.rt_stats = None;
                self.rt_samples = RAYTRACE_DEFAULT_SAMPLES;
                self.rt_mode = RayMode::Whitted;
                self.rt_refraction = false;
                self.rt_ior = RAYTRACE_DEFAULT_IOR;
                self.rt_transmission = RAYTRACE_DEFAULT_TRANSMISSION;
                self.rt_light_radius = RAYTRACE_DEFAULT_LIGHT_RADIUS;
                self.rt_shadow_samples = RAYTRACE_DEFAULT_SHADOW_SAMPLES;
                self.rt_path_depth = RAYTRACE_DEFAULT_PATH_DEPTH;
            }
            _ => {}
        }
    }

    /// 二维复合变换，按矩阵从右到左作用于点：
    ///
    /// `T(shift) * T(pivot) * R * H * M * S * T(-pivot)`
    ///
    /// 即先把变换中心移到原点，依次做缩放、镜像、双方向错切、旋转，再移回中心，
    /// 最后叠加用户平移。`about` 内部就是这一对平移的共轭。
    pub(crate) fn transform_2d(&self) -> Mat3 {
        let mut mirror = Mat3::IDENTITY;
        for (axis, enabled) in self.mirror2.iter().enumerate() {
            if *enabled {
                mirror = mirror
                    * if axis == 0 {
                        Mat3::reflect_x()
                    } else {
                        Mat3::reflect_y()
                    };
            }
        }
        let operation = Mat3::rotation(self.angle)
            * Mat3::shear(self.shear2[0], self.shear2[1])
            * mirror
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
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PANEL_HEIGHT, PANEL_WIDTH};
    use crate::geometry::geom3d::Mat4;
    use crate::scene;

    fn projection_view_projection(app: &App) -> Mat4 {
        let view = Mat4::look_at(app.camera_eye(), [0., 0., 0.]);
        let aspect = PANEL_WIDTH as f64 / PANEL_HEIGHT as f64;
        let projection = match app.projection {
            Projection::Orthographic => Mat4::orthographic(1.35, aspect, 0.1, 100.),
            _ => Mat4::perspective(app.camera_fov.to_radians(), aspect, 0.1, 100.),
        };
        projection * view
    }

    /// 方向向量在 NDC 中的灭点；`w ≈ 0` 表示平行线在投影后仍保持平行。
    fn vanishing_point(view_projection: Mat4, direction: [f64; 3]) -> Option<[f64; 2]> {
        let clip = view_projection.apply([direction[0], direction[1], direction[2], 0.0]);
        if !clip[3].is_finite() || clip[3].abs() < 1e-9 {
            return None;
        }
        let point = [clip[0] / clip[3], clip[1] / clip[3]];
        point.iter().all(|value| value.is_finite()).then_some(point)
    }

    #[test]
    fn every_demonstration_page_renders_a_nonblank_image() {
        let mut app = App::new();
        app.rt_samples = 1;
        for mode in 0..crate::config::PAGE_COUNT {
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
        app.shear2 = [-0.4, 0.2];
        app.mirror2 = [true, true];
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
    fn perspective_presets_have_expected_vanishing_points() {
        let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
        let cases = [
            (Projection::OnePoint, [false, false, true]),
            (Projection::TwoPoint, [true, false, true]),
            (Projection::ThreePoint, [true, true, true]),
            (Projection::Orthographic, [false, false, false]),
        ];
        let mut app = App::new();
        for (projection, expected) in cases {
            app.set_projection(projection);
            let view_projection = projection_view_projection(&app);
            let points = axes.map(|axis| vanishing_point(view_projection, axis));
            assert_eq!(
                std::array::from_fn::<bool, 3, _>(|index| points[index].is_some()),
                expected,
                "{projection:?} 的有限灭点方向不符合预期"
            );
            for i in 0..3 {
                for j in i + 1..3 {
                    if let (Some(a), Some(b)) = (points[i], points[j]) {
                        assert!(
                            (a[0] - b[0]).abs() > 1e-6 || (a[1] - b[1]).abs() > 1e-6,
                            "{projection:?} 的轴 {i} 和轴 {j} 灭点重合"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn four_projections_produce_distinct_images() {
        let mut app = App::new();
        app.mode = 3;
        app.translation3 = [0.25, -0.15, 0.35];
        let mut images = Vec::new();
        for projection in [
            Projection::OnePoint,
            Projection::TwoPoint,
            Projection::ThreePoint,
            Projection::Orthographic,
        ] {
            app.set_projection(projection);
            assert_eq!(app.projection, projection);
            let [yaw, pitch, distance] = App::camera_preset(projection);
            assert_eq!(app.camera_yaw, yaw);
            assert_eq!(app.camera_pitch, pitch);
            assert_eq!(app.camera_distance, distance);
            assert_eq!(app.camera_fov, DEFAULT_CAMERA_FOV);
            assert_eq!(app.rotation3, App::projection_rotation(projection));
            assert_eq!(app.translation3, [0.25, -0.15, 0.35]);
            let canvas = scene::render_viewport(&mut app, 3);
            images.push(canvas.pixels);
        }
        for (i, left) in images.iter().enumerate() {
            for (j, right) in images.iter().enumerate().skip(i + 1) {
                assert_ne!(left, right, "投影 {i} 与 {j} 结果相同");
            }
        }
    }

    #[test]
    fn reset_page_keeps_page_and_only_resets_current_page_state() {
        let mut app = App::new();
        app.mode = 1;
        app.angle = 1.1;
        app.pivot = [1., 2.];
        app.shift = [3., 4.];
        app.scale = [2., 0.5];
        app.shear2 = [-0.3, 0.25];
        app.mirror2 = [true, true];
        app.projection = Projection::ThreePoint;
        app.rotation3 = [0.4, 0.5, 0.6];
        app.rt_samples = 4;
        app.reset_page();
        assert_eq!(app.mode, 1);
        assert_eq!(app.angle, DEFAULT_ANGLE_2D);
        assert_eq!(app.pivot, DEFAULT_PIVOT_2D);
        assert_eq!(app.shift, [0., 0.]);
        assert_eq!(app.scale, [1., 1.]);
        assert_eq!(app.shear2, DEFAULT_SHEAR_2D);
        assert_eq!(app.mirror2, [false; 2]);
        assert_eq!(app.projection, Projection::ThreePoint);
        assert_eq!(app.rotation3, [0.4, 0.5, 0.6]);
        assert_eq!(app.rt_samples, 4);

        app.mode = 2;
        app.clip_test = true;
        app.reset_page();
        assert_eq!(app.mode, 2);
        assert!(!app.clip_test);

        app.mode = 3;
        app.projection = Projection::TwoPoint;
        app.cull = true;
        app.depth = false;
        app.reverse = true;
        app.translation3 = [0.5, -0.2, 0.3];
        app.pivot3 = [0.1, 0.2, 0.3];
        app.scale3 = [2., 0.5, 1.5];
        app.mirror3 = [true, false, true];
        app.shear3 = 0.4;
        app.rotation3 = [0.4, 0.5, 0.6];
        app.camera_yaw = 1.2;
        app.camera_pitch = 0.4;
        app.camera_distance = 12.0;
        app.camera_fov = 75.0;
        app.angle = 1.1;
        app.reset_page();
        assert_eq!(app.mode, 3);
        assert_eq!(app.projection, Projection::TwoPoint);
        assert!(!app.cull);
        assert!(app.depth);
        assert!(!app.reverse);
        assert_eq!(app.rotation3, [0.0, -0.52, 0.0]);
        assert_eq!(app.translation3, [0.; 3]);
        assert_eq!(app.pivot3, [0.; 3]);
        assert_eq!(app.scale3, [1.; 3]);
        assert_eq!(app.mirror3, [false; 3]);
        assert_eq!(app.shear3, 0.0);
        let [yaw, pitch, distance] = App::camera_preset(Projection::TwoPoint);
        assert_eq!(app.camera_yaw, yaw);
        assert_eq!(app.camera_pitch, pitch);
        assert_eq!(app.camera_distance, distance);
        assert_eq!(app.camera_fov, DEFAULT_CAMERA_FOV);
        assert_eq!(app.angle, 1.1);

        app.mode = 6;
        app.rt_shadows = false;
        app.rt_reflections = false;
        app.rt_samples = 4;
        app.rt_mode = RayMode::PathTracing;
        app.rt_refraction = true;
        app.rt_ior = 1.8;
        app.rt_transmission = 0.6;
        app.rt_light_radius = 0.4;
        app.rt_shadow_samples = 8;
        app.rt_path_depth = 6;
        app.rt_image = Some(vec![1]);
        app.rt_stats = Some(raytrace::Stats {
            rays: 3,
            milliseconds: 1.5,
        });
        app.reset_page();
        assert_eq!(app.mode, 6);
        assert!(app.rt_shadows);
        assert!(app.rt_reflections);
        assert_eq!(app.rt_samples, RAYTRACE_DEFAULT_SAMPLES);
        assert_eq!(app.rt_mode, RayMode::Whitted);
        assert!(!app.rt_refraction);
        assert_eq!(app.rt_ior, RAYTRACE_DEFAULT_IOR);
        assert_eq!(app.rt_transmission, RAYTRACE_DEFAULT_TRANSMISSION);
        assert_eq!(app.rt_light_radius, RAYTRACE_DEFAULT_LIGHT_RADIUS);
        assert_eq!(app.rt_shadow_samples, RAYTRACE_DEFAULT_SHADOW_SAMPLES);
        assert_eq!(app.rt_path_depth, RAYTRACE_DEFAULT_PATH_DEPTH);
        assert!(app.rt_image.is_none());
        assert!(app.rt_stats.is_none());
    }

    #[test]
    fn external_obj_load_is_validated_and_keeps_previous_model() {
        let mut app = App::new();
        let original = app.model.clone();
        assert!(app.load_model_from_obj("v 0 0 0\nf 1 2 3\n").is_err());
        assert_eq!(app.model, original);
        assert!(app.load_model_from_obj("v 0 0 0\n").is_err());
        assert_eq!(app.model, original);

        app.load_model_from_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n")
            .unwrap();
        assert_eq!(app.model.triangles.len(), 1);
        assert_eq!(app.model.vertices.len(), 3);
    }
}
