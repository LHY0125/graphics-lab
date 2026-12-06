//! 自编 CPU 光栅化绘图实验台。
//!
//! 四个演示页覆盖课程任务书「小型图形绘制程序」IV 类要求：
//! 图元光栅化、二维与三维基本/复合变换、两种直线裁剪、OBJ 模型、
//! 观察与四种投影、背面剔除与 Z 缓冲。窗口只负责显示本文件生成的像素。

mod canvas;
mod geom2;
mod math3;
mod mesh;
mod pipeline;
mod text;

use canvas::Canvas;
use math3::Mat4;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::{f64::consts::PI, path::Path};

const WIDTH: usize = 960;
const HEIGHT: usize = 640;
const COLOR_BG: u32 = 0x00101622;
const COLOR_PANEL: u32 = 0x00182030;
const COLOR_TEXT: u32 = 0x00DDE6F2;
const COLOR_ACCENT: u32 = 0x0057D3FF;
const COLOR_GRID: u32 = 0x00263242;
const COLOR_RED: u32 = 0x00FF796C;
const COLOR_GREEN: u32 = 0x006FE3A1;
const COLOR_GOLD: u32 = 0x00FFD166;
/// 变换前的参考轮廓。
const GHOST: u32 = 0x00858C99;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Projection {
    OnePoint,
    TwoPoint,
    ThreePoint,
    Orthographic,
}

struct App {
    canvas: Canvas,
    rasterizer: pipeline::Rasterizer,
    cube: mesh::Mesh,
    mode: usize,
    projection: Projection,
    cull: bool,
    depth: bool,
    reverse: bool,
    // 二维变换：旋转角、变换中心、平移、缩放、错切与镜像。
    angle: f64,
    pivot: [f64; 2],
    shift: [f64; 2],
    scale: [f64; 2],
    shear: f64,
    reflect2: bool,
    clip_test: bool,
    // 三维变换：三轴旋转角、平移、任意中心、缩放、镜像与错切。
    rotation3: [f64; 3],
    translation3: [f64; 3],
    pivot3: [f64; 3],
    scale3: f64,
    reflect3: bool,
    shear3: f64,
}

impl App {
    fn new() -> Self {
        Self {
            canvas: Canvas::new(WIDTH, HEIGHT),
            cube: mesh::Mesh::from_obj(include_str!("../assets/cube.obj"))
                .expect("嵌入的立方体 OBJ 必须有效")
                .normalized(),
            rasterizer: pipeline::Rasterizer::new(670, 484),
            mode: 0,
            projection: Projection::OnePoint,
            cull: false,
            depth: true,
            reverse: false,
            angle: 0.48,
            pivot: [210., 240.],
            shift: [0., 0.],
            scale: [1., 1.],
            shear: 0.24,
            reflect2: false,
            clip_test: false,
            rotation3: [0.; 3],
            translation3: [0.; 3],
            pivot3: [0.; 3],
            scale3: 1.,
            reflect3: false,
            shear3: 0.,
        }
    }

    fn render(&mut self) {
        self.canvas.clear(COLOR_BG);
        header(&mut self.canvas, self.mode);
        match self.mode {
            0 => self.demo_primitives(),
            1 => self.demo_transforms(),
            2 => self.demo_clipping(),
            _ => self.draw_mesh(),
        }
        controls(&mut self.canvas, self.mode);
    }

    /// 页 1：Bresenham 直线、中点圆与边函数填充三角形。
    fn demo_primitives(&mut self) {
        let (x, y) = (32, 84);
        self.canvas.fill_rect(x, y, 670, 478, 0x000C111A);
        grid(&mut self.canvas, x, y, 670, 478);
        self.canvas.line([60, 130], [640, 478], COLOR_ACCENT);
        self.canvas.line([68, 475], [638, 122], COLOR_RED);
        self.canvas.circle([186, 266], 83, COLOR_GOLD);
        self.canvas
            .triangle([[300, 450], [470, 142], [620, 450]], COLOR_GREEN);
        // 叠画三角形边界，便于比较填充与图元采样是否一致。
        self.canvas.line([300, 450], [470, 142], COLOR_TEXT);
        self.canvas.line([470, 142], [620, 450], COLOR_TEXT);
        self.canvas.line([620, 450], [300, 450], COLOR_TEXT);
        self.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
        text::label(&mut self.canvas, 744, 106, "RASTER", 2, COLOR_ACCENT);
        text::label(&mut self.canvas, 744, 150, "BRESENHAM", 1, COLOR_TEXT);
        text::label(&mut self.canvas, 744, 177, "ALL OCTANTS", 1, COLOR_GREEN);
        text::label(&mut self.canvas, 744, 224, "MIDPOINT", 1, COLOR_TEXT);
        text::label(&mut self.canvas, 744, 251, "CIRCLE", 1, COLOR_TEXT);
        text::label(&mut self.canvas, 744, 306, "EDGE FUNCTION", 1, COLOR_TEXT);
        text::label(&mut self.canvas, 744, 333, "TRIANGLE FILL", 1, COLOR_TEXT);
    }

    /// 页 2 使用的二维复合变换：先缩放/镜像/错切/旋转，再绕任意中心应用，最后平移。
    fn transform_2d(&self) -> geom2::Mat3 {
        let operation = geom2::Mat3::rotation(self.angle)
            * geom2::Mat3::shear(self.shear, 0.0)
            * if self.reflect2 {
                geom2::Mat3::reflect_x()
            } else {
                geom2::Mat3::IDENTITY
            }
            * geom2::Mat3::scale(self.scale[0], self.scale[1]);
        geom2::Mat3::translation(self.shift[0], self.shift[1]) * operation.about(self.pivot)
    }

    /// 页 2：同一轮廓的变换前后对照，金色十字为任意变换中心。
    fn demo_transforms(&mut self) {
        let (left, top) = (32, 84);
        self.canvas.fill_rect(left, top, 670, 478, 0x000C111A);
        grid(&mut self.canvas, left, top, 670, 478);
        let local = [[-84., -57.], [94., -38.], [77., 66.], [-74., 83.]];
        let before: Vec<_> = local.iter().map(|p| [p[0] + 230., p[1] + 290.]).collect();
        let affine = self.transform_2d();
        let after: Vec<_> = before.iter().map(|p| affine.apply(*p)).collect();
        polyline(&mut self.canvas, &before, GHOST);
        polyline(&mut self.canvas, &after, COLOR_ACCENT);
        for point in [self.pivot, [230., 290.]] {
            let p = point.map(|n| n.round() as i32);
            self.canvas
                .line([p[0] - 10, p[1]], [p[0] + 10, p[1]], COLOR_GOLD);
            self.canvas
                .line([p[0], p[1] - 10], [p[0], p[1] + 10], COLOR_GOLD);
            self.canvas.circle(p, 4, COLOR_GOLD);
        }
        self.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
        text::label(&mut self.canvas, 744, 106, "2D MATRIX", 2, COLOR_ACCENT);
        let mirror = if self.reflect2 {
            "MIRROR ON"
        } else {
            "MIRROR OFF"
        };
        let rows = [
            format!("ROTATE {}", (self.angle * 180. / PI) as i32),
            format!("PIVOT X {}", self.pivot[0] as i32),
            format!("PIVOT Y {}", self.pivot[1] as i32),
            format!("SCALE X {:.1}", self.scale[0]),
            format!("SCALE Y {:.1}", self.scale[1]),
            format!("SHEAR {:.1}", self.shear),
            mirror.to_string(),
        ];
        for (i, row) in rows.iter().enumerate() {
            let color = if i == 1 || i == 2 || i == 6 {
                COLOR_GOLD
            } else {
                COLOR_TEXT
            };
            text::label(&mut self.canvas, 744, 148 + i as i32 * 27, row, 1, color);
        }
        text::label(&mut self.canvas, 744, 383, "GHOST=BEFORE", 1, GHOST);
        text::label(&mut self.canvas, 744, 406, "CYAN=AFTER", 1, COLOR_ACCENT);
    }

    /// 页 3：同一组线段分别用两种算法裁剪，灰线为裁剪前。
    fn demo_clipping(&mut self) {
        let (left, top) = (32, 84);
        self.canvas.fill_rect(left, top, 670, 478, 0x000C111A);
        grid(&mut self.canvas, left, top, 670, 478);
        let rect = geom2::Rect::new(175., 190., 495., 390.);
        let corners = [[175., 190.], [495., 190.], [495., 390.], [175., 390.]];
        for (i, corner) in corners.iter().copied().enumerate() {
            self.canvas.line(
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
            self.canvas
                .line(a.map(|n| n as i32), b.map(|n| n as i32), 0x00536070);
            let clipped = if self.clip_test {
                geom2::clip_liang_barsky(rect, a, b)
            } else {
                geom2::clip_cohen_sutherland(rect, a, b)
            };
            if let Some([start, end]) = clipped {
                self.canvas.line(
                    start.map(|n| n.round() as i32),
                    end.map(|n| n.round() as i32),
                    [COLOR_ACCENT, COLOR_RED, COLOR_GREEN, COLOR_GOLD][i],
                );
            }
        }
        self.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
        text::label(&mut self.canvas, 744, 106, "LINE CLIP", 2, COLOR_ACCENT);
        text::label(
            &mut self.canvas,
            744,
            154,
            if self.clip_test {
                "LIANG-BARSKY"
            } else {
                "COHEN-SUTH"
            },
            1,
            COLOR_TEXT,
        );
        text::label(&mut self.canvas, 744, 224, "T TO SWITCH", 1, COLOR_GOLD);
    }

    /// 页 4：OBJ 立方体走完整的三维管线。
    fn draw_mesh(&mut self) {
        let (left, top) = (32, 80);
        let (view_w, view_h) = (670_usize, 484_usize);
        self.canvas.fill_rect(left, top, view_w, view_h, 0x000C111A);
        grid(&mut self.canvas, left, top, view_w as i32, view_h as i32);

        // 一点透视把相机放在 z 轴上，两点透视抬高到 y=0，三点透视再加俯仰。
        let eye = match self.projection {
            Projection::OnePoint => [0., 0., 6.],
            Projection::TwoPoint => [4.5, 0., 4.5],
            Projection::ThreePoint => [4.5, 4.8, 5.1],
            Projection::Orthographic => [3.4, 2.7, 5.2],
        };
        let view = Mat4::look_at(eye, [0., 0., 0.]);
        let aspect = view_w as f64 / view_h as f64;
        let proj = match self.projection {
            Projection::Orthographic => Mat4::orthographic(1.35, aspect, 0.1, 100.),
            _ => Mat4::perspective(50_f64.to_radians(), aspect, 0.1, 100.),
        };

        let operation = Mat4::rotation(2, self.rotation3[2])
            * Mat4::rotation(1, self.rotation3[1])
            * Mat4::rotation(0, self.rotation3[0])
            * Mat4::shear(0, self.shear3)
            * Mat4::scale([self.scale3, self.scale3, self.scale3])
            * if self.reflect3 {
                Mat4::reflect(0)
            } else {
                Mat4::IDENTITY
            };
        let model = Mat4::translation(self.translation3) * operation.about(self.pivot3);
        let view_projection = proj * view;

        self.rasterizer.clear_depth();
        let stats = self.rasterizer.draw_mesh(
            &mut self.canvas,
            left,
            top,
            &self.cube,
            view_projection * model,
            pipeline::DrawOptions {
                backface_cull: self.cull,
                flip_winding: self.reflect3,
                depth_test: self.depth,
                reverse_order: self.reverse,
                near: 0.1,
                far: 100.,
            },
        );
        self.draw_pivot_marker(view_projection, left, top, view_w, view_h);

        self.canvas.fill_rect(726, 80, 202, 484, COLOR_PANEL);
        text::label(&mut self.canvas, 744, 101, "MODEL / VIEW", 2, COLOR_ACCENT);
        text::label(&mut self.canvas, 744, 132, "PROJECTION", 1, COLOR_TEXT);
        for (i, name) in ["1 POINT", "2 POINT", "3 POINT", "ORTHO"]
            .iter()
            .enumerate()
        {
            let color = if self.projection as usize == i {
                COLOR_GOLD
            } else {
                COLOR_TEXT
            };
            text::label(&mut self.canvas, 746, 151 + i as i32 * 23, name, 1, color);
        }
        text::label(&mut self.canvas, 744, 264, "PIPELINE", 2, COLOR_ACCENT);
        let toggles = [
            (self.cull, "CULL ON", "CULL OFF"),
            (self.depth, "ZBUFFER ON", "ZBUFFER OFF"),
            (self.reverse, "REVERSE DRAW", "NORMAL DRAW"),
        ];
        for (i, (on, yes, no)) in toggles.into_iter().enumerate() {
            text::label(
                &mut self.canvas,
                744,
                296 + i as i32 * 24,
                if on { yes } else { no },
                1,
                if on { COLOR_GREEN } else { COLOR_TEXT },
            );
        }
        text::label(&mut self.canvas, 744, 391, "TRIANGLES", 1, COLOR_TEXT);
        text::label(
            &mut self.canvas,
            744,
            410,
            &stats.triangles.to_string(),
            2,
            COLOR_GOLD,
        );
        text::label(&mut self.canvas, 744, 444, "CULLED", 1, COLOR_TEXT);
        text::label(
            &mut self.canvas,
            744,
            463,
            &stats.culled.to_string(),
            2,
            COLOR_GOLD,
        );
        text::label(
            &mut self.canvas,
            744,
            486,
            &format!("SCALE {:.1}", self.scale3),
            1,
            COLOR_TEXT,
        );
        text::label(
            &mut self.canvas,
            744,
            509,
            "SHIFT+ARROWS PIVOT",
            1,
            COLOR_TEXT,
        );
        text::label(
            &mut self.canvas,
            744,
            532,
            "M MIRROR PG SHEAR",
            1,
            COLOR_GOLD,
        );
    }

    /// 把任意变换中心投影到屏幕上，证明旋转/缩放确实绕该点进行。
    fn draw_pivot_marker(
        &mut self,
        view_projection: Mat4,
        left: i32,
        top: i32,
        view_w: usize,
        view_h: usize,
    ) {
        let world: [f64; 3] =
            std::array::from_fn(|axis| self.pivot3[axis] + self.translation3[axis]);
        let clip = view_projection.apply([world[0], world[1], world[2], 1.]);
        if !clip[3].is_finite() || clip[3] <= 0. {
            return;
        }
        let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
        if !ndc.iter().all(|v| (-1. ..=1.).contains(v)) {
            return;
        }
        let x = left + ((ndc[0] * 0.5 + 0.5) * view_w as f64).round() as i32;
        let y = top + ((0.5 - ndc[1] * 0.5) * view_h as f64).round() as i32;
        self.canvas.circle([x, y], 7, COLOR_GOLD);
        self.canvas.line([x - 11, y], [x + 11, y], COLOR_GOLD);
        self.canvas.line([x, y - 11], [x, y + 11], COLOR_GOLD);
    }
}

fn header(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 0, WIDTH, 64, 0x000B0F16);
    text::label(
        canvas,
        28,
        14,
        "GRAPHICS LAB / SOFTWARE RASTERIZER",
        2,
        COLOR_TEXT,
    );
    text::label(
        canvas,
        720,
        19,
        &format!("PAGE {}/4", mode + 1),
        1,
        COLOR_ACCENT,
    );
}

fn controls(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 580, WIDTH, 60, 0x000B0F16);
    let pages = [
        (24, "F1 PRIMITIVES"),
        (179, "F2 TRANSFORM"),
        (331, "F3 CLIPPING"),
        (467, "F4 3D MODEL"),
    ];
    for (i, (x, name)) in pages.iter().enumerate() {
        text::label(
            canvas,
            *x,
            592,
            name,
            1,
            if mode == i { COLOR_GOLD } else { COLOR_TEXT },
        );
    }
    text::label(canvas, 650, 592, "S SAVE PPM", 1, COLOR_GREEN);
    text::label(canvas, 788, 592, "ESC QUIT", 1, COLOR_TEXT);
    let hint = match mode {
        1 => Some("2D: IJKL MOVE AD PIVOT Q/E U/O SCALE M MIRROR PG SHEAR"),
        3 => Some("3D: ARROWS/JL ROTATE H/; IK/NB MOVE Q/E SCALE M MIRROR PG SHEAR"),
        _ => None,
    };
    if let Some(hint) = hint {
        text::label(canvas, 24, 614, hint, 1, COLOR_GOLD);
    }
}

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

fn reset_model_pose(app: &mut App) {
    app.rotation3 = [0.; 3];
    app.translation3 = [0.; 3];
    app.pivot3 = [0.; 3];
    app.scale3 = 1.;
    app.reflect3 = false;
    app.shear3 = 0.;
}

fn update(app: &mut App, window: &Window) {
    let pressed = |key| window.is_key_pressed(key, KeyRepeat::No);
    for (key, mode) in [(Key::F1, 0), (Key::F2, 1), (Key::F3, 2), (Key::F4, 3)] {
        if pressed(key) {
            app.mode = mode;
        }
    }
    if pressed(Key::S) {
        let name = format!("graphics-lab-page{}.ppm", app.mode + 1);
        match app.canvas.save_ppm(Path::new(&name)) {
            Ok(()) => println!("已保存 {name}"),
            Err(error) => eprintln!("无法保存 {name}: {error}"),
        }
    }
    if pressed(Key::T) {
        app.clip_test = !app.clip_test;
    }
    if pressed(Key::C) {
        app.cull = !app.cull;
    }
    if pressed(Key::Z) {
        app.depth = !app.depth;
    }
    if pressed(Key::R) {
        app.reverse = !app.reverse;
    }

    if app.mode == 3 {
        // 按住 Shift 时方向键移动变换中心，否则旋转模型。
        let pivot_mode = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let arrows = [
            // 键, 中心轴/符号, 旋转轴/符号
            (Key::Left, 0, -1., 1, -1.),
            (Key::Right, 0, 1., 1, 1.),
            (Key::Up, 1, 1., 0, -1.),
            (Key::Down, 1, -1., 0, 1.),
            (Key::J, 2, -1., 2, -1.),
            (Key::L, 2, 1., 2, 1.),
        ];
        for (key, pivot_axis, pivot_sign, rotate_axis, rotate_sign) in arrows {
            if !window.is_key_down(key) {
                continue;
            }
            if pivot_mode {
                app.pivot3[pivot_axis] += 0.01 * pivot_sign;
            } else {
                app.rotation3[rotate_axis] += 0.025 * rotate_sign;
            }
        }
        if window.is_key_down(Key::Q) {
            app.scale3 = (app.scale3 - 0.01).max(0.25);
        }
        if window.is_key_down(Key::E) {
            app.scale3 = (app.scale3 + 0.01).min(2.5);
        }
        if window.is_key_down(Key::I) {
            app.translation3[1] += 0.01;
        }
        if window.is_key_down(Key::K) {
            app.translation3[1] -= 0.01;
        }
        if window.is_key_down(Key::H) {
            app.translation3[0] -= 0.01;
        }
        if window.is_key_down(Key::Semicolon) {
            app.translation3[0] += 0.01;
        }
        if window.is_key_down(Key::N) {
            app.translation3[2] += 0.01;
        }
        if window.is_key_down(Key::B) {
            app.translation3[2] -= 0.01;
        }
        if pressed(Key::M) {
            app.reflect3 = !app.reflect3;
        }
        if window.is_key_down(Key::PageUp) {
            app.shear3 = (app.shear3 + 0.002).min(0.8);
        }
        if window.is_key_down(Key::PageDown) {
            app.shear3 = (app.shear3 - 0.002).max(-0.8);
        }
    } else if app.mode == 1 {
        if window.is_key_down(Key::Left) {
            app.angle -= 0.03;
        }
        if window.is_key_down(Key::Right) {
            app.angle += 0.03;
        }
        if window.is_key_down(Key::Up) {
            app.pivot[1] -= 1.;
        }
        if window.is_key_down(Key::Down) {
            app.pivot[1] += 1.;
        }
        if window.is_key_down(Key::A) {
            app.pivot[0] -= 1.;
        }
        if window.is_key_down(Key::D) {
            app.pivot[0] += 1.;
        }
        for (key, axis, sign) in [
            (Key::I, 1, -1.),
            (Key::K, 1, 1.),
            (Key::J, 0, -1.),
            (Key::L, 0, 1.),
        ] {
            if window.is_key_down(key) {
                app.shift[axis] += sign;
            }
        }
        if window.is_key_down(Key::Q) {
            app.scale[0] = (app.scale[0] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::E) {
            app.scale[0] = (app.scale[0] + 0.01).min(3.);
        }
        if window.is_key_down(Key::U) {
            app.scale[1] = (app.scale[1] - 0.01).max(0.2);
        }
        if window.is_key_down(Key::O) {
            app.scale[1] = (app.scale[1] + 0.01).min(3.);
        }
        if pressed(Key::M) {
            app.reflect2 = !app.reflect2;
        }
        if window.is_key_down(Key::PageUp) {
            app.shear = (app.shear + 0.01).min(1.);
        }
        if window.is_key_down(Key::PageDown) {
            app.shear = (app.shear - 0.01).max(-1.);
        }
    }

    for (key, projection) in [
        (Key::Key1, Projection::OnePoint),
        (Key::Key2, Projection::TwoPoint),
        (Key::Key3, Projection::ThreePoint),
        (Key::Key4, Projection::Orthographic),
    ] {
        if pressed(key) {
            app.projection = projection;
            reset_model_pose(app);
        }
    }
}

/// 无窗口模式：输出四页 PPM，供课程报告插图。
fn shoot(app: &mut App) {
    for (mode, name) in ["primitives", "transforms", "clipping", "model"]
        .iter()
        .enumerate()
    {
        app.mode = mode;
        app.render();
        app.canvas
            .save_ppm(Path::new(&format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

fn main() {
    let mut app = App::new();
    if std::env::args().any(|arg| arg == "--shot") {
        shoot(&mut app);
        return;
    }
    let mut window = Window::new(
        "Graphics Lab — 自编 CPU 光栅化实验台",
        WIDTH,
        HEIGHT,
        WindowOptions {
            resize: false,
            ..WindowOptions::default()
        },
    )
    .expect("无法创建窗口：请检查本机窗口环境");
    window.set_target_fps(60);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        update(&mut app, &window);
        app.render();
        window
            .update_with_buffer(&app.canvas.pixels, WIDTH, HEIGHT)
            .expect("窗口缓冲区更新失败");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demonstration_page_renders_a_nonblank_image() {
        let mut app = App::new();
        for mode in 0..4 {
            app.mode = mode;
            app.render();
            assert!(app.canvas.pixels.iter().any(|&p| p != COLOR_BG));
        }
    }

    #[test]
    fn arbitrary_pivot_stays_fixed_before_requested_translation() {
        let mut app = App::new();
        app.angle = 1.1;
        app.scale = [1.8, 0.7];
        app.shear = -0.4;
        app.reflect2 = true;
        app.shift = [13., -9.];
        let pivot = app.pivot;
        let result = app.transform_2d().apply(pivot);
        assert!((result[0] - (pivot[0] + 13.)).abs() < 1e-9);
        assert!((result[1] - (pivot[1] - 9.)).abs() < 1e-9);
    }

    #[test]
    fn four_projections_produce_distinct_images() {
        let mut app = App::new();
        app.mode = 3;
        let mut images = Vec::new();
        for projection in [
            Projection::OnePoint,
            Projection::TwoPoint,
            Projection::ThreePoint,
            Projection::Orthographic,
        ] {
            app.projection = projection;
            reset_model_pose(&mut app);
            app.render();
            images.push(app.canvas.pixels.clone());
        }
        for i in 0..images.len() {
            for j in i + 1..images.len() {
                assert_ne!(images[i], images[j], "投影 {i} 与 {j} 结果相同");
            }
        }
    }
}
