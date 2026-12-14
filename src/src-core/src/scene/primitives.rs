use super::*;

/// 页 1：Bresenham 直线、中点圆与边函数填充三角形。
pub(super) fn draw(_app: &mut App, canvas: &mut Canvas) {
    let (x, y) = (32, 84);
    canvas.fill_rect(x, y, PANEL_WIDTH, GRID_HEIGHT, 0x000C111A);
    grid(canvas, x, y, PANEL_WIDTH as i32, GRID_HEIGHT as i32);
    canvas.line([60, 130], [640, 478], COLOR_ACCENT);
    canvas.line([68, 475], [638, 122], COLOR_RED);
    canvas.circle([186, 266], 83, COLOR_GOLD);
    canvas.triangle([[300, 450], [470, 142], [620, 450]], COLOR_GREEN);
    canvas.line([300, 450], [470, 142], COLOR_TEXT);
    canvas.line([470, 142], [620, 450], COLOR_TEXT);
    canvas.line([620, 450], [300, 450], COLOR_TEXT);
}
