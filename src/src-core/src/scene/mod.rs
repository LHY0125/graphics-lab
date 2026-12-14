//! 只绘制视口场景：不画页眉、页脚、右侧面板和键位提示。
//!
//! Phase 2 暂时复用旧 UI 的坐标（视口左上角约 32,84）并在完整 960×640
//! 画布上绘制，再由 [`render_viewport`] 裁出视口。这样 `--shot` 可以和
//! Phase 1 golden 逐字节比较；Phase 3 再把场景改成直接输出视口帧。

use crate::geometry::geom3d::Mat4;
use crate::render::canvas::Canvas;
use crate::ui::app::{App, HEIGHT, UI_SCALE, WIDTH};

mod clipping;
mod lighting;
mod model_page;
mod primitives;
mod raytrace_page;
mod textures;
mod transforms;

pub(crate) const COLOR_BG: u32 = 0x00101622;
pub(crate) const COLOR_TEXT: u32 = 0x00DDE6F2;
pub(crate) const COLOR_ACCENT: u32 = 0x0057D3FF;
pub(crate) const COLOR_GRID: u32 = 0x00263242;
pub(crate) const COLOR_RED: u32 = 0x00FF796C;
pub(crate) const COLOR_GREEN: u32 = 0x006FE3A1;
pub(crate) const COLOR_GOLD: u32 = 0x00FFD166;
pub(crate) const GHOST: u32 = 0x00858C99;

/// 绘制一页场景到完整逻辑画布；调用者随后裁出视口。
pub(crate) fn draw(app: &mut App, canvas: &mut Canvas) {
    canvas.clear(COLOR_BG);
    match app.mode {
        0 => primitives::draw(app, canvas),
        1 => transforms::draw(app, canvas),
        2 => clipping::draw(app, canvas),
        3 => model_page::draw(app, canvas),
        4 => lighting::draw(app, canvas),
        5 => textures::draw(app, canvas),
        _ => raytrace_page::draw(app, canvas),
    }
}

/// 渲染指定页的完整场景画布。
pub fn render(app: &mut App, page: usize) -> Canvas {
    app.set_mode(page);
    app.ensure_raytrace();
    let mut canvas = Canvas::new_scaled(WIDTH, HEIGHT, UI_SCALE);
    draw(app, &mut canvas);
    canvas
}

/// 渲染指定页并裁出与旧 UI 对应的视口区域。
pub fn render_viewport(app: &mut App, page: usize) -> Canvas {
    let canvas = render(app, page);
    let (left, top, width, height) = viewport_rect(page);
    canvas.crop(left, top, width, height)
}

/// 旧 UI 七页视口的物理像素矩形（x, y, width, height）。
fn viewport_rect(page: usize) -> (usize, usize, usize, usize) {
    let (left, top, logical_w, logical_h) = match page {
        3 => (32.0, 80.0, 670.0, 484.0),
        6 => (32.0, 84.0, 670.0, 478.0),
        _ => (32.0, 84.0, 670.0, 484.0),
    };
    (
        (left * UI_SCALE).round() as usize,
        (top * UI_SCALE).round() as usize,
        (logical_w * UI_SCALE).round() as usize,
        (logical_h * UI_SCALE).round() as usize,
    )
}

/// 光照/纹理页共用的暗色舞台、相机与深度清理。
fn sphere_stage(app: &mut App, canvas: &mut Canvas) -> (Mat4, [f64; 3]) {
    let (left, top) = (32, 84);
    canvas.fill_rect(left, top, 670, 484, 0x000A0E16);
    canvas.line([left, top + 400], [left + 669, top + 400], COLOR_GRID);
    let eye = [0.0, 0.0, 7.6];
    let aspect = 670.0 / 484.0;
    let view = Mat4::look_at(eye, [0.0, 0.0, 0.0]);
    let projection = Mat4::perspective(40_f64.to_radians(), aspect, 0.1, 100.0);
    app.rasterizer.clear_depth();
    (projection * view, eye)
}

/// 把任意变换中心投影到屏幕，证明旋转/缩放确实绕该点进行。
fn pivot_screen(
    view_projection: Mat4,
    origin: (i32, i32),
    size: (usize, usize),
    pivot: [f64; 3],
    translation: [f64; 3],
) -> Option<(i32, i32)> {
    let world: [f64; 3] = std::array::from_fn(|axis| pivot[axis] + translation[axis]);
    let clip = view_projection.apply([world[0], world[1], world[2], 1.]);
    if !clip[3].is_finite() || clip[3] <= 0. {
        return None;
    }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    if !ndc.iter().all(|v| (-1. ..=1.).contains(v)) {
        return None;
    }
    let (left, top) = origin;
    let (view_w, view_h) = size;
    Some((
        left + ((ndc[0] * 0.5 + 0.5) * view_w as f64).round() as i32,
        top + ((0.5 - ndc[1] * 0.5) * view_h as f64).round() as i32,
    ))
}

/// 画金色十字准星，用于标出变换中心或投影采样点。
fn crosshair(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.circle([x, y], 7, COLOR_GOLD);
    canvas.line([x - 11, y], [x + 11, y], COLOR_GOLD);
    canvas.line([x, y - 11], [x, y + 11], COLOR_GOLD);
}

/// 在指定视口内画 32 像素间距的暗色参考网格。
fn grid(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    for gx in (x..x + w).step_by(32) {
        canvas.line([gx, y], [gx, y + h], COLOR_GRID);
    }
    for gy in (y..y + h).step_by(32) {
        canvas.line([x, gy], [x + w, gy], COLOR_GRID);
    }
}

/// 画闭合折线（多边形轮廓）。
fn polyline(canvas: &mut Canvas, points: &[[f64; 2]], color: u32) {
    for (i, p) in points.iter().enumerate() {
        let next = points[(i + 1) % points.len()];
        canvas.line(
            p.map(|n| n.round() as i32),
            next.map(|n| n.round() as i32),
            color,
        );
    }
}
