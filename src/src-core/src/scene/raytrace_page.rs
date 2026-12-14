use super::*;
use crate::config::{RT_HEIGHT, RT_VIEWPORT_HEIGHT, RT_WIDTH, VIEWPORT_WIDTH};

/// 页 7：CPU 光线跟踪视口；缓存由 `App::ensure_raytrace` 准备。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (
        crate::config::VIEWPORT_LEFT as i32,
        crate::config::VIEWPORT_TOP as i32,
    );
    canvas.fill_rect(left, top, RT_WIDTH, RT_HEIGHT, 0x000A0E16);
    if let Some(image) = &app.rt_image {
        canvas.blit(left, top, VIEWPORT_WIDTH, RT_VIEWPORT_HEIGHT, image);
    }
    canvas.line(
        [left, top + RT_HEIGHT as i32 - 1],
        [left + RT_WIDTH as i32 - 1, top + RT_HEIGHT as i32 - 1],
        COLOR_GRID,
    );
}
