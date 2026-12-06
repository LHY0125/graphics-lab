//! 七个演示页与窗口内的页眉、页脚和面板文字。

use crate::app::{App, Projection, RT_HEIGHT, RT_WIDTH};
use crate::canvas::Canvas;
use crate::font;
use crate::geom2d;
use crate::geom3d::Mat4;
use crate::pipeline;
use crate::shade::{Light, Material, Shading, Texture};

pub(crate) const COLOR_BG: u32 = 0x00101622;
const COLOR_PANEL: u32 = 0x00182030;
const COLOR_TEXT: u32 = 0x00DDE6F2;
const COLOR_ACCENT: u32 = 0x0057D3FF;
const COLOR_GRID: u32 = 0x00263242;
const COLOR_RED: u32 = 0x00FF796C;
const COLOR_GREEN: u32 = 0x006FE3A1;
const COLOR_GOLD: u32 = 0x00FFD166;
/// 变换前的参考轮廓。
const GHOST: u32 = 0x00858C99;

pub(crate) fn draw(app: &mut App) {
    app.canvas.clear(COLOR_BG);
    header(&mut app.canvas, app.mode);
    match app.mode {
        0 => primitives(app),
        1 => transforms(app),
        2 => clipping(app),
        3 => model(app),
        4 => lighting(app),
        5 => textures(app),
        _ => raytrace_page(app),
    }
    controls(&mut app.canvas, app.mode);
}

/// 页 1：Bresenham 直线、中点圆与边函数填充三角形。
fn primitives(app: &mut App) {
    let (x, y) = (32, 84);
    app.canvas.fill_rect(x, y, 670, 478, 0x000C111A);
    grid(&mut app.canvas, x, y, 670, 478);
    app.canvas.line([60, 130], [640, 478], COLOR_ACCENT);
    app.canvas.line([68, 475], [638, 122], COLOR_RED);
    app.canvas.circle([186, 266], 83, COLOR_GOLD);
    app.canvas
        .triangle([[300, 450], [470, 142], [620, 450]], COLOR_GREEN);
    // 叠画三角形边界，便于比较填充与图元采样是否一致。
    app.canvas.line([300, 450], [470, 142], COLOR_TEXT);
    app.canvas.line([470, 142], [620, 450], COLOR_TEXT);
    app.canvas.line([620, 450], [300, 450], COLOR_TEXT);
    app.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 106, "RASTER", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 150, "BRESENHAM", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 177, "ALL OCTANTS", 1, COLOR_GREEN);
    font::draw(&mut app.canvas, 744, 224, "MIDPOINT", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 251, "CIRCLE", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 306, "EDGE FUNCTION", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 333, "TRIANGLE FILL", 1, COLOR_TEXT);
}

/// 页 2：同一轮廓的变换前后对照，金色十字为任意变换中心。
fn transforms(app: &mut App) {
    let (left, top) = (32, 84);
    app.canvas.fill_rect(left, top, 670, 478, 0x000C111A);
    grid(&mut app.canvas, left, top, 670, 478);
    let local = [[-84., -57.], [94., -38.], [77., 66.], [-74., 83.]];
    let before: Vec<_> = local.iter().map(|p| [p[0] + 230., p[1] + 290.]).collect();
    let affine = app.transform_2d();
    let after: Vec<_> = before.iter().map(|p| affine.apply(*p)).collect();
    polyline(&mut app.canvas, &before, GHOST);
    polyline(&mut app.canvas, &after, COLOR_ACCENT);
    for point in [app.pivot, [230., 290.]] {
        let p = point.map(|n| n.round() as i32);
        app.canvas
            .line([p[0] - 10, p[1]], [p[0] + 10, p[1]], COLOR_GOLD);
        app.canvas
            .line([p[0], p[1] - 10], [p[0], p[1] + 10], COLOR_GOLD);
        app.canvas.circle(p, 4, COLOR_GOLD);
    }
    app.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 106, "2D MATRIX", 2, COLOR_ACCENT);
    let mirror = if app.reflect2 {
        "MIRROR ON"
    } else {
        "MIRROR OFF"
    };
    let rows = [
        format!(
            "ROTATE {}",
            (app.angle * 180. / std::f64::consts::PI) as i32
        ),
        format!("PIVOT X {}", app.pivot[0] as i32),
        format!("PIVOT Y {}", app.pivot[1] as i32),
        format!("SCALE X {:.1}", app.scale[0]),
        format!("SCALE Y {:.1}", app.scale[1]),
        format!("SHEAR {:.1}", app.shear),
        mirror.to_string(),
    ];
    for (i, row) in rows.iter().enumerate() {
        let color = if i == 1 || i == 2 || i == 6 {
            COLOR_GOLD
        } else {
            COLOR_TEXT
        };
        font::draw(&mut app.canvas, 744, 148 + i as i32 * 27, row, 1, color);
    }
    font::draw(&mut app.canvas, 744, 383, "GHOST=BEFORE", 1, GHOST);
    font::draw(&mut app.canvas, 744, 406, "CYAN=AFTER", 1, COLOR_ACCENT);
}

/// 页 3：同一组线段分别用两种算法裁剪，灰线为裁剪前。
fn clipping(app: &mut App) {
    let (left, top) = (32, 84);
    app.canvas.fill_rect(left, top, 670, 478, 0x000C111A);
    grid(&mut app.canvas, left, top, 670, 478);
    let rect = geom2d::Rect::new(175., 190., 495., 390.);
    let corners = [[175., 190.], [495., 190.], [495., 390.], [175., 390.]];
    for (i, corner) in corners.iter().copied().enumerate() {
        app.canvas.line(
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
        app.canvas
            .line(a.map(|n| n as i32), b.map(|n| n as i32), 0x00536070);
        let clipped = if app.clip_test {
            geom2d::clip_liang_barsky(rect, a, b)
        } else {
            geom2d::clip_cohen_sutherland(rect, a, b)
        };
        if let Some([start, end]) = clipped {
            app.canvas.line(
                start.map(|n| n.round() as i32),
                end.map(|n| n.round() as i32),
                [COLOR_ACCENT, COLOR_RED, COLOR_GREEN, COLOR_GOLD][i],
            );
        }
    }
    app.canvas.fill_rect(726, 84, 202, 478, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 106, "LINE CLIP", 2, COLOR_ACCENT);
    font::draw(
        &mut app.canvas,
        744,
        154,
        if app.clip_test {
            "LIANG-BARSKY"
        } else {
            "COHEN-SUTH"
        },
        1,
        COLOR_TEXT,
    );
    font::draw(&mut app.canvas, 744, 224, "T TO SWITCH", 1, COLOR_GOLD);
}

/// 页 4：OBJ 立方体走完整的三维管线。
fn model(app: &mut App) {
    let (left, top) = (32, 80);
    let (view_w, view_h) = (670_usize, 484_usize);
    app.canvas.fill_rect(left, top, view_w, view_h, 0x000C111A);
    grid(&mut app.canvas, left, top, view_w as i32, view_h as i32);

    // 一点透视把相机放在 z 轴上，两点透视抬高到 y=0，三点透视再加俯仰。
    let eye = match app.projection {
        Projection::OnePoint => [0., 0., 6.],
        Projection::TwoPoint => [4.5, 0., 4.5],
        Projection::ThreePoint => [4.5, 4.8, 5.1],
        Projection::Orthographic => [3.4, 2.7, 5.2],
    };
    let view = Mat4::look_at(eye, [0., 0., 0.]);
    let aspect = view_w as f64 / view_h as f64;
    let proj = match app.projection {
        Projection::Orthographic => Mat4::orthographic(1.35, aspect, 0.1, 100.),
        _ => Mat4::perspective(50_f64.to_radians(), aspect, 0.1, 100.),
    };

    let operation = Mat4::rotation(2, app.rotation3[2])
        * Mat4::rotation(1, app.rotation3[1])
        * Mat4::rotation(0, app.rotation3[0])
        * Mat4::shear(0, app.shear3)
        * Mat4::scale([app.scale3, app.scale3, app.scale3])
        * if app.reflect3 {
            Mat4::reflect(0)
        } else {
            Mat4::IDENTITY
        };
    let model = Mat4::translation(app.translation3) * operation.about(app.pivot3);
    let view_projection = proj * view;

    app.rasterizer.clear_depth();
    let stats = app.rasterizer.draw_mesh(
        &mut app.canvas,
        left,
        top,
        &app.cube,
        view_projection * model,
        pipeline::DrawOptions {
            backface_cull: app.cull,
            flip_winding: app.reflect3,
            depth_test: app.depth,
            reverse_order: app.reverse,
            near: 0.1,
            far: 100.,
            ..pipeline::DrawOptions::default()
        },
    );
    if let Some((x, y)) = pivot_screen(
        view_projection,
        (left, top),
        (view_w, view_h),
        app.pivot3,
        app.translation3,
    ) {
        crosshair(&mut app.canvas, x, y);
    }

    app.canvas.fill_rect(726, 80, 202, 484, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 101, "MODEL / VIEW", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 132, "PROJECTION", 1, COLOR_TEXT);
    for (i, name) in ["1 POINT", "2 POINT", "3 POINT", "ORTHO"]
        .iter()
        .enumerate()
    {
        let color = if app.projection as usize == i {
            COLOR_GOLD
        } else {
            COLOR_TEXT
        };
        font::draw(&mut app.canvas, 746, 151 + i as i32 * 23, name, 1, color);
    }
    font::draw(&mut app.canvas, 744, 264, "PIPELINE", 2, COLOR_ACCENT);
    let toggles = [
        (app.cull, "CULL ON", "CULL OFF"),
        (app.depth, "ZBUFFER ON", "ZBUFFER OFF"),
        (app.reverse, "REVERSE DRAW", "NORMAL DRAW"),
    ];
    for (i, (on, yes, no)) in toggles.into_iter().enumerate() {
        font::draw(
            &mut app.canvas,
            744,
            296 + i as i32 * 24,
            if on { yes } else { no },
            1,
            if on { COLOR_GREEN } else { COLOR_TEXT },
        );
    }
    font::draw(&mut app.canvas, 744, 391, "TRIANGLES", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        410,
        &stats.triangles.to_string(),
        2,
        COLOR_GOLD,
    );
    font::draw(&mut app.canvas, 744, 444, "CULLED", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        463,
        &stats.culled.to_string(),
        2,
        COLOR_GOLD,
    );
    font::draw(
        &mut app.canvas,
        744,
        486,
        &format!("SCALE {:.1}", app.scale3),
        1,
        COLOR_TEXT,
    );
    font::draw(
        &mut app.canvas,
        744,
        509,
        "SHIFT+ARROWS PIVOT",
        1,
        COLOR_TEXT,
    );
    font::draw(
        &mut app.canvas,
        744,
        532,
        "M MIRROR PG SHEAR",
        1,
        COLOR_GOLD,
    );
}

/// 页 5：同一球体分别用均匀、平滑与 Phong 着色。
fn lighting(app: &mut App) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app);
    let modes = [Shading::Flat, Shading::Gouraud, Shading::Phong];
    let names = ["FLAT", "GOURAUD", "PHONG"];
    for (i, (&shading, name)) in modes.iter().zip(names).enumerate() {
        let model = Mat4::translation([-2.25 + 2.25 * i as f64, 0., 0.]);
        let options = pipeline::DrawOptions {
            backface_cull: true,
            shading,
            texture: Texture::None,
            material: Material {
                base: [0.86, 0.40, 0.24],
                specular: 0.55,
                shininess: 64.0,
            },
            light: Light::default(),
            camera: eye,
            model,
            ..pipeline::DrawOptions::default()
        };
        app.rasterizer.draw_mesh(
            &mut app.canvas,
            left,
            top,
            &app.sphere,
            view_projection * model,
            options,
        );
        font::draw(
            &mut app.canvas,
            left + 44 + i as i32 * 212,
            top + 438,
            name,
            2,
            COLOR_TEXT,
        );
    }

    app.canvas.fill_rect(726, 84, 202, 484, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 103, "LIGHTING", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 146, "FLAT", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 164, "ONE FACE NORMAL", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 198, "GOURAUD", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 216, "VERTEX COLORS", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 250, "PHONG", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 268, "PER PIXEL", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 302, "BLINN-PHONG", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 334, "AMBIENT 0.16", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 356, "1 DIRECTIONAL", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 390, "MATERIAL", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 408, "BASE ORANGE", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "SPECULAR 0.55", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 444, "SHININESS 64", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 492, "F5 / 3 SPHERES", 1, COLOR_GOLD);
}

/// 页 6：颜色、几何与环境三种纹理。
fn textures(app: &mut App) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app);
    let modes = [Texture::Color, Texture::Bump, Texture::Environment];
    let names = ["COLOR", "BUMP", "ENV MAP"];
    for (i, (&texture, name)) in modes.iter().zip(names).enumerate() {
        let model = Mat4::translation([-2.25 + 2.25 * i as f64, 0., 0.]);
        let material = match texture {
            Texture::Color => Material {
                base: [0.9, 0.9, 0.9],
                specular: 0.25,
                shininess: 32.0,
            },
            Texture::Bump => Material {
                base: [0.28, 0.50, 0.86],
                specular: 0.8,
                shininess: 110.0,
            },
            _ => Material {
                base: [0.07, 0.08, 0.09],
                specular: 0.95,
                shininess: 180.0,
            },
        };
        let options = pipeline::DrawOptions {
            backface_cull: true,
            shading: Shading::Phong,
            texture,
            material,
            light: Light::default(),
            camera: eye,
            model,
            ..pipeline::DrawOptions::default()
        };
        app.rasterizer.draw_mesh(
            &mut app.canvas,
            left,
            top,
            &app.sphere,
            view_projection * model,
            options,
        );
        font::draw(
            &mut app.canvas,
            left + 44 + i as i32 * 212,
            top + 438,
            name,
            2,
            COLOR_TEXT,
        );
    }

    app.canvas.fill_rect(726, 84, 202, 484, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 103, "TEXTURES", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 146, "COLOR", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 164, "UV CHECKER 8X8", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 198, "BUMP", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 216, "SINE HEIGHT", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 234, "NORMAL PERTURB", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 268, "ENVIRONMENT", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 286, "REFLECTED SKY", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 304, "SUN HIGHLIGHT", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 338, "SHADING PHONG", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 370, "UV FROM OBJ VT", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 392, "OR SPHERE UV", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "BUMP STRENGTH", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 444, "0.018", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 492, "F6 / 3 SPHERES", 1, COLOR_GOLD);
}

/// 页 7：CPU 光线跟踪，含硬阴影与递归反射。
fn raytrace_page(app: &mut App) {
    let (left, top) = (32, 84);
    app.canvas
        .fill_rect(left, top, RT_WIDTH, RT_HEIGHT, 0x000A0E16);
    if let Some(image) = &app.rt_image {
        app.canvas.blit(left, top, RT_WIDTH, RT_HEIGHT, image);
    }
    app.canvas.line(
        [left, top + RT_HEIGHT as i32 - 1],
        [left + RT_WIDTH as i32 - 1, top + RT_HEIGHT as i32 - 1],
        COLOR_GRID,
    );

    app.canvas.fill_rect(726, 84, 202, 484, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 103, "RAY TRACE", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 134, "WHITTED / CPU", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 170, "SHADOWS", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        190,
        if app.rt_shadows { "ON" } else { "OFF" },
        2,
        if app.rt_shadows {
            COLOR_GREEN
        } else {
            COLOR_RED
        },
    );
    font::draw(&mut app.canvas, 744, 226, "REFLECT", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        246,
        if app.rt_reflections { "ON" } else { "OFF" },
        2,
        if app.rt_reflections {
            COLOR_GREEN
        } else {
            COLOR_RED
        },
    );
    let (rays, milliseconds) = app
        .rt_stats
        .map(|stats| (stats.rays.to_string(), stats.milliseconds))
        .unwrap_or_else(|| ("-".to_string(), 0.0));
    font::draw(&mut app.canvas, 744, 292, "RAYS", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 310, &rays, 2, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 346, "TIME MS", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        364,
        &format!("{milliseconds:.0}"),
        2,
        COLOR_GOLD,
    );
    font::draw(&mut app.canvas, 744, 406, "1 SHADOWS", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "2 REFLECT", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 446, "R RERENDER", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        482,
        "3 SPHERES + FLOOR",
        1,
        COLOR_GOLD,
    );
    font::draw(&mut app.canvas, 744, 500, "4X AA 3 BOUNCES", 1, COLOR_TEXT);
}

/// 光照/纹理页共用的暗色舞台、相机与深度清理。
fn sphere_stage(app: &mut App) -> (Mat4, [f64; 3]) {
    let (left, top) = (32, 84);
    app.canvas.fill_rect(left, top, 670, 484, 0x000A0E16);
    app.canvas
        .line([left, top + 400], [left + 669, top + 400], COLOR_GRID);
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

fn crosshair(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.circle([x, y], 7, COLOR_GOLD);
    canvas.line([x - 11, y], [x + 11, y], COLOR_GOLD);
    canvas.line([x, y - 11], [x, y + 11], COLOR_GOLD);
}

fn header(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 0, crate::app::WIDTH, 64, 0x000B0F16);
    font::draw(
        canvas,
        28,
        14,
        "GRAPHICS LAB / SOFTWARE RASTERIZER",
        2,
        COLOR_TEXT,
    );
    font::draw(
        canvas,
        720,
        19,
        &format!("PAGE {}/7", mode + 1),
        1,
        COLOR_ACCENT,
    );
}

fn controls(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 580, crate::app::WIDTH, 60, 0x000B0F16);
    let pages = [
        (18, "F1 PRIM"),
        (104, "F2 XFORM"),
        (198, "F3 CLIP"),
        (286, "F4 MODEL"),
        (382, "F5 LIGHT"),
        (476, "F6 TEX"),
        (562, "F7 RAY"),
    ];
    for (i, (x, name)) in pages.iter().enumerate() {
        font::draw(
            canvas,
            *x,
            592,
            name,
            1,
            if mode == i { COLOR_GOLD } else { COLOR_TEXT },
        );
    }
    font::draw(canvas, 646, 592, "S SAVE PPM", 1, COLOR_GREEN);
    font::draw(canvas, 756, 592, "ESC QUIT", 1, COLOR_TEXT);
    let hint = match mode {
        1 => Some("2D: IJKL MOVE AD PIVOT Q/E U/O SCALE M MIRROR PG SHEAR"),
        3 => Some("3D: ARROWS/JL ROTATE H/; IK/NB MOVE Q/E SCALE M MIRROR PG SHEAR"),
        4 => Some("LIGHTING: FLAT FACE / GOURAUD VERTEX / PHONG PIXEL"),
        5 => Some("TEXTURES: COLOR CHECKER / SINE BUMP / ENVIRONMENT MAP"),
        6 => Some("RAY TRACE: 1 SHADOWS 2 REFLECT R RERENDER"),
        _ => None,
    };
    if let Some(hint) = hint {
        font::draw(canvas, 24, 614, hint, 1, COLOR_GOLD);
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
