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
