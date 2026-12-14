use super::*;
use crate::geometry::geom2d;

/// 页 3：同一组线段分别用两种算法裁剪，灰线为裁剪前。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 84);
    canvas.fill_rect(left, top, PANEL_WIDTH, GRID_HEIGHT, 0x000C111A);
    grid(canvas, left, top, PANEL_WIDTH as i32, GRID_HEIGHT as i32);
    let rect = geom2d::Rect::new(175., 190., 495., 390.);
    let corners = [[175., 190.], [495., 190.], [495., 390.], [175., 390.]];
    for (i, corner) in corners.iter().copied().enumerate() {
        canvas.line(
            corner.map(|n| n as i32),
            corners[(i + 1) % 4].map(|n| n as i32),
            COLOR_TEXT,
        );
    }
    let segments = [
        ([-100., 240.], [590., 348.]),
        ([260., 80.], [420., 490.]),
        ([300., 300.], [640., 300.]),
        ([175., 190.], [495., 190.]),
    ];
    for (i, (a, b)) in segments.into_iter().enumerate() {
        canvas.line(a.map(|n| n as i32), b.map(|n| n as i32), 0x00536070);
        let clipped = if app.clip_test {
            geom2d::clip_liang_barsky(rect, a, b)
        } else {
            geom2d::clip_cohen_sutherland(rect, a, b)
        };
        if let Some([start, end]) = clipped {
            canvas.line(
                start.map(|n| n.round() as i32),
                end.map(|n| n.round() as i32),
                [COLOR_ACCENT, COLOR_RED, COLOR_GREEN, COLOR_GOLD][i],
            );
        }
    }
}
