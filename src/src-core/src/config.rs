//! 跨场景复用的布局、视口与回归输出配置。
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
