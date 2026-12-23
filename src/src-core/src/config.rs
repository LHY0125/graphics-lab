//! 跨场景复用的布局、视口、第8页展示参数与回归输出配置。
//!
//! 这些值决定渲染尺寸和截图裁剪，修改时必须同步更新 golden 基线。

/// 当前 960×640 逻辑画布的宽度。
pub const LOGICAL_WIDTH: usize = 960;
/// 当前 960×640 逻辑画布的高度。
pub const LOGICAL_HEIGHT: usize = 640;
/// 逻辑坐标到物理像素的统一倍率。
pub const UI_SCALE: f64 = 1.5;

/// 左侧视口的物理像素宽度。
pub const VIEWPORT_WIDTH: usize = 1005;
/// 普通页面视口的物理像素高度。
pub const VIEWPORT_HEIGHT: usize = 726;
/// 光追页视口的物理像素高度（底部留 9 像素横线）。
pub const RT_VIEWPORT_HEIGHT: usize = 717;

/// 视口左上角在逻辑坐标系中的 x。
pub const VIEWPORT_LEFT: f64 = 32.0;
/// 普通页面视口左上角的逻辑 y。
pub const VIEWPORT_TOP: f64 = 84.0;
/// 模型页视口左上角的逻辑 y。
pub const MODEL_VIEWPORT_TOP: f64 = 80.0;
/// 面板逻辑宽度。
pub const PANEL_WIDTH: usize = 670;
/// 面板逻辑高度（普通页）。
pub const PANEL_HEIGHT: usize = 484;
/// 图元/裁剪/变换页网格高度。
pub const GRID_HEIGHT: usize = 478;

/// 光追场景的逻辑分辨率。
pub const RT_WIDTH: usize = PANEL_WIDTH;
pub const RT_HEIGHT: usize = GRID_HEIGHT;

/// 第8页四格面板的逻辑内边距。
pub const OVERVIEW_PADDING: i32 = 4;
/// 第8页四格面板之间的逻辑间距。
pub const OVERVIEW_GAP: i32 = 8;
/// 第8页单个面板单元格的逻辑宽度。
pub const OVERVIEW_CELL_WIDTH: i32 = (PANEL_WIDTH as i32 - OVERVIEW_PADDING * 2 - OVERVIEW_GAP) / 2;
/// 第8页单个面板单元格的逻辑高度。
pub const OVERVIEW_CELL_HEIGHT: i32 =
    (PANEL_HEIGHT as i32 - OVERVIEW_PADDING * 2 - OVERVIEW_GAP) / 2;
/// 第8页单元格底部阶段标签区的逻辑高度。
pub const OVERVIEW_LABEL_HEIGHT: i32 = 22;
/// 第8页单元格中三维场景区域的逻辑高度。
pub const OVERVIEW_SCENE_HEIGHT: i32 = OVERVIEW_CELL_HEIGHT - OVERVIEW_LABEL_HEIGHT;
/// 第8页四格面板在逻辑画布中的左上角 x。
pub const OVERVIEW_CELL_X: [i32; 2] = [
    VIEWPORT_LEFT as i32 + OVERVIEW_PADDING,
    VIEWPORT_LEFT as i32 + OVERVIEW_PADDING + OVERVIEW_CELL_WIDTH + OVERVIEW_GAP,
];
/// 第8页四格面板在逻辑画布中的左上角 y。
pub const OVERVIEW_CELL_Y: [i32; 2] = [
    VIEWPORT_TOP as i32 + OVERVIEW_PADDING,
    VIEWPORT_TOP as i32 + OVERVIEW_PADDING + OVERVIEW_CELL_HEIGHT + OVERVIEW_GAP,
];

/// 第8页面板背景色。
pub const OVERVIEW_PANEL_BG: u32 = 0x000C111A;
/// 第8页场景背景色。
pub const OVERVIEW_SCENE_BG: u32 = 0x000A0E16;
/// 第8页地面颜色。
pub const OVERVIEW_GROUND_COLOR: u32 = 0x002D3743;
/// 第8页硬阴影颜色。
pub const OVERVIEW_SHADOW_COLOR: u32 = 0x00101820;
/// 第8页线框颜色。
pub const OVERVIEW_WIREFRAME_COLOR: u32 = 0x0078D7FF;
/// 第8页相机观察目标点。
pub const OVERVIEW_CAMERA_TARGET: [f64; 3] = [0.0, 0.0, 0.0];
/// 第8页相机到模型原点的距离。
pub const OVERVIEW_CAMERA_DISTANCE: f64 = 4.6;
/// 第8页相机水平角（弧度）。
pub const OVERVIEW_CAMERA_YAW: f64 = 0.52;
/// 第8页相机俯仰角（弧度）。
pub const OVERVIEW_CAMERA_PITCH: f64 = 0.18;
/// 第8页透视投影视场角（度）。
pub const OVERVIEW_CAMERA_FOV_DEG: f64 = 32.0;
/// 第8页透视投影近平面。
pub const OVERVIEW_PROJECTION_NEAR: f64 = 0.1;
/// 第8页透视投影远平面。
pub const OVERVIEW_PROJECTION_FAR: f64 = 100.0;
/// 第8页地面所在高度的 y 坐标。
pub const OVERVIEW_GROUND_Y: f64 = -1.02;
/// 第8页地面正方形半边长。
pub const OVERVIEW_GROUND_HALF_EXTENT: f64 = 2.4;
/// 第8页灰色素模材质基色。
pub const OVERVIEW_MATERIAL_BASE: [f64; 3] = [0.78, 0.76, 0.72];
/// 第8页灰色素模材质镜面系数。
pub const OVERVIEW_MATERIAL_SPECULAR: f64 = 0.44;
/// 第8页灰色素模材质高光指数。
pub const OVERVIEW_MATERIAL_SHININESS: f64 = 56.0;
/// 阴影投影方向与地面高度差的最小阈值。
pub const OVERVIEW_SHADOW_DIRECTION_EPSILON: f64 = 1e-6;
/// 模型顶点与地面高度的最小差值。
pub const OVERVIEW_GROUND_EPSILON: f64 = 1e-4;
/// 透视投影齐次 w 分量的最小阈值。
pub const OVERVIEW_PROJECTION_W_EPSILON: f64 = 1e-6;
/// 多边形裁剪分母的最小阈值。
pub const OVERVIEW_CLIP_EPSILON: f64 = 1e-12;

/// 光线跟踪场景中的球体参数。
#[derive(Clone, Copy, Debug)]
pub struct RaySphereConfig {
    pub center: [f64; 3],
    pub radius: f64,
    pub color: [f64; 3],
    pub specular: f64,
    pub shininess: f64,
    pub reflectivity: f64,
}

/// 第7页固定三球场景的球体列表。
pub const RAYTRACE_SPHERES: [RaySphereConfig; 3] = [
    RaySphereConfig {
        center: [-2.15, -0.35, -0.2],
        radius: 0.65,
        color: [0.86, 0.24, 0.17],
        specular: 0.28,
        shininess: 36.0,
        reflectivity: 0.06,
    },
    RaySphereConfig {
        center: [0.0, 0.0, 0.0],
        radius: 0.95,
        color: [0.07, 0.08, 0.09],
        specular: 0.9,
        shininess: 160.0,
        reflectivity: 0.9,
    },
    RaySphereConfig {
        center: [2.1, -0.3, 0.15],
        radius: 0.7,
        color: [0.12, 0.52, 0.5],
        specular: 0.5,
        shininess: 80.0,
        reflectivity: 0.1,
    },
];

/// 第7页相机位置、观察目标与透视 FOV。
pub const RAYTRACE_EYE: [f64; 3] = [0.0, 1.2, 6.3];
pub const RAYTRACE_TARGET: [f64; 3] = [0.0, -0.05, 0.0];
pub const RAYTRACE_FOV_DEG: f64 = 42.0;
/// 第7页棋盘地面的 y 坐标、棋盘尺度与棋盘颜色。
pub const RAYTRACE_GROUND_Y: f64 = -1.0;
pub const RAYTRACE_CHECKER_SCALE: f64 = 1.5;
pub const RAYTRACE_GROUND_LIGHT: [f64; 3] = [0.82, 0.82, 0.76];
pub const RAYTRACE_GROUND_DARK: [f64; 3] = [0.11, 0.13, 0.16];
pub const RAYTRACE_GROUND_SPECULAR: f64 = 0.12;
pub const RAYTRACE_GROUND_SHININESS: f64 = 24.0;
pub const RAYTRACE_GROUND_REFLECTIVITY: f64 = 0.06;
/// 第7页固定方向/点光源参数与面光源采样基向量。
pub const RAYTRACE_LIGHT: [f64; 3] = [-3.8, 5.5, 3.5];
pub const RAYTRACE_LIGHT_COLOR: [f64; 3] = [1.0, 0.96, 0.9];
pub const RAYTRACE_LIGHT_U: [f64; 3] = [1.0, 0.0, 0.0];
pub const RAYTRACE_LIGHT_V: [f64; 3] = [0.0, 0.0, 1.0];
pub const RAYTRACE_AMBIENT: f64 = 0.16;
/// 第7页天空渐变颜色。
pub const RAYTRACE_SKY_HORIZON: [f64; 3] = [0.62, 0.72, 0.86];
pub const RAYTRACE_SKY_ZENITH: [f64; 3] = [0.10, 0.24, 0.48];
/// 玻璃球基础色与 Beer–Lambert 吸收系数。
pub const RAYTRACE_GLASS_BASE_COLOR: [f64; 3] = [0.94, 0.97, 0.98];
pub const RAYTRACE_GLASS_ABSORPTION: [f64; 3] = [0.08, 0.03, 0.02];
/// 第7页递归、偏移与超采样默认值。
pub const RAYTRACE_MAX_DEPTH: usize = 3;
pub const RAYTRACE_EPSILON: f64 = 1e-4;
pub const RAYTRACE_DEFAULT_SAMPLES: usize = 2;
pub const RAYTRACE_DEFAULT_IOR: f64 = 1.5;
pub const RAYTRACE_DEFAULT_TRANSMISSION: f64 = 1.0;
pub const RAYTRACE_DEFAULT_LIGHT_RADIUS: f64 = 0.0;
pub const RAYTRACE_DEFAULT_SHADOW_SAMPLES: usize = 1;
pub const RAYTRACE_DEFAULT_PATH_DEPTH: usize = 4;
/// 第7页可交互参数范围。
pub const RAYTRACE_SAMPLES_MIN: usize = 1;
pub const RAYTRACE_SAMPLES_MAX: usize = 4;
pub const RAYTRACE_IOR_MIN: f64 = 1.0;
pub const RAYTRACE_IOR_MAX: f64 = 2.5;
pub const RAYTRACE_TRANSMISSION_MIN: f64 = 0.0;
pub const RAYTRACE_TRANSMISSION_MAX: f64 = 1.0;
pub const RAYTRACE_LIGHT_RADIUS_MIN: f64 = 0.0;
pub const RAYTRACE_LIGHT_RADIUS_MAX: f64 = 1.0;
pub const RAYTRACE_SHADOW_SAMPLES_MIN: usize = 1;
pub const RAYTRACE_SHADOW_SAMPLES_MAX: usize = 16;
pub const RAYTRACE_PATH_DEPTH_MIN: usize = 1;
pub const RAYTRACE_PATH_DEPTH_MAX: usize = 6;

/// `--shot` 输出的页面顺序与文件名词干。
pub const SHOT_PAGES: [(&str, usize); 8] = [
    ("primitives", 0),
    ("transforms", 1),
    ("clipping", 2),
    ("model", 3),
    ("lighting", 4),
    ("textures", 5),
    ("raytrace", 6),
    ("overview", 7),
];

/// 页面总数，由 `--shot` 页面清单派生。
pub const PAGE_COUNT: usize = SHOT_PAGES.len();
/// 光追页的内部页面编号。
pub const RAYTRACE_PAGE: usize = 6;
/// 第8页图形真实感页的内部页面编号。
pub const OVERVIEW_PAGE: usize = 7;
