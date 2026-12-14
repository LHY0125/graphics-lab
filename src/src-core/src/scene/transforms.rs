use super::*;

/// 页 2：同一轮廓的变换前后对照，金色十字为任意变换中心。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 84);
    canvas.fill_rect(left, top, PANEL_WIDTH, GRID_HEIGHT, 0x000C111A);
    grid(canvas, left, top, PANEL_WIDTH as i32, GRID_HEIGHT as i32);
    let local = [[-84., -57.], [94., -38.], [77., 66.], [-74., 83.]];
    let before: Vec<_> = local.iter().map(|p| [p[0] + 230., p[1] + 290.]).collect();
    let affine = app.transform_2d();
    let after: Vec<_> = before.iter().map(|p| affine.apply(*p)).collect();
    polyline(canvas, &before, GHOST);
    polyline(canvas, &after, COLOR_ACCENT);
    for point in [app.pivot, [230., 290.]] {
        let p = point.map(|n| n.round() as i32);
        canvas.line([p[0] - 10, p[1]], [p[0] + 10, p[1]], COLOR_GOLD);
        canvas.line([p[0], p[1] - 10], [p[0], p[1] + 10], COLOR_GOLD);
        canvas.circle(p, 4, COLOR_GOLD);
    }
}
