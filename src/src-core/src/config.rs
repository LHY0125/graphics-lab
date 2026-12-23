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
