use super::*;
use crate::ui::app::{RT_HEIGHT, RT_PIXEL_HEIGHT, RT_PIXEL_WIDTH, RT_WIDTH};

/// 页 7：CPU 光线跟踪视口；缓存由 `App::ensure_raytrace` 准备。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 84);
    canvas.fill_rect(left, top, RT_WIDTH, RT_HEIGHT, 0x000A0E16);
    if let Some(image) = &app.rt_image {
        canvas.blit(left, top, RT_PIXEL_WIDTH, RT_PIXEL_HEIGHT, image);
    }
    canvas.line(
        [left, top + RT_HEIGHT as i32 - 1],
        [left + RT_WIDTH as i32 - 1, top + RT_HEIGHT as i32 - 1],
        COLOR_GRID,
    );
}
