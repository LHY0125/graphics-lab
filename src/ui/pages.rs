//! 七个演示页与窗口内的页眉、页脚和面板文字。
//!
//! 每页左侧是 670×484 左右的演示视口，右侧 202 宽的状态/图例面板；
//! 页眉显示课程名，页脚列出当前页键位。页面只负责组织场景和调用
//! `render` 下的光栅化/光追模块，具体算法不在这里实现。

use crate::geometry::geom2d;
use crate::geometry::geom3d::Mat4;
use crate::render::canvas::Canvas;
use crate::render::pipeline;
use crate::render::shade::{Light, Material, Shading, Texture};
use crate::ui::app::{App, Projection, RT_HEIGHT, RT_PIXEL_HEIGHT, RT_PIXEL_WIDTH, RT_WIDTH};
use crate::ui::font;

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

/// 绘制当前页：先清屏并画公共页眉，再按 `App::mode` 分派到七个页面，
/// 最后画底部键位提示。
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
    font::draw(&mut app.canvas, 744, 106, "光栅化", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 150, "Bresenham 直线", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 177, "全部八象限", 1, COLOR_GREEN);
    font::draw(&mut app.canvas, 744, 224, "中点圆", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 306, "边函数", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 333, "三角形填充", 1, COLOR_TEXT);
}

/// 页 2：同一轮廓的变换前后对照，金色十字为任意变换中心。
fn transforms(app: &mut App) {
    let (left, top) = (32, 84);
    app.canvas.fill_rect(left, top, 670, 478, 0x000C111A);
    grid(&mut app.canvas, left, top, 670, 478);
    // 先画固定的灰色参考轮廓，再用当前复合矩阵变换同一组点。
    // 金色十字同时标出用户中心和原始中心，便于观察“绕任意点”是否保持不动。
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
    font::draw(&mut app.canvas, 744, 106, "二维变换", 2, COLOR_ACCENT);
    let mirror = if app.reflect2 {
        "镜像 开"
    } else {
        "镜像 关"
    };
    let rows = [
        format!("旋转 {}", (app.angle * 180. / std::f64::consts::PI) as i32),
        format!("中心 X {}", app.pivot[0] as i32),
        format!("中心 Y {}", app.pivot[1] as i32),
        format!("缩放 X {:.1}", app.scale[0]),
        format!("缩放 Y {:.1}", app.scale[1]),
        format!("错切 {:.1}", app.shear),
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
    font::draw(&mut app.canvas, 744, 383, "灰色 = 变换前", 1, GHOST);
    font::draw(&mut app.canvas, 744, 406, "青色 = 变换后", 1, COLOR_ACCENT);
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
    // 四条测试线分别覆盖：两点在外、上下穿过、一端在外、与边界共线。
    // 灰线是原始线段，彩色线是当前算法裁剪后的可见部分。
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
    font::draw(&mut app.canvas, 744, 106, "直线裁剪", 2, COLOR_ACCENT);
    font::draw(
        &mut app.canvas,
        744,
        154,
        if app.clip_test {
            "梁友栋 Liang-Barsky"
        } else {
            "编码裁剪 Cohen-Suth"
        },
        1,
        COLOR_TEXT,
    );
    font::draw(&mut app.canvas, 744, 224, "T 键切换", 1, COLOR_GOLD);
}

/// 页 4：Blender 导出的 OBJ 与 PNG 贴图走完整三维管线。
fn model(app: &mut App) {
    let (left, top) = (32, 80);
    let (view_w, view_h) = (670_usize, 484_usize);
    app.canvas.fill_rect(left, top, view_w, view_h, 0x000C111A);
    grid(&mut app.canvas, left, top, view_w as i32, view_h as i32);

    // 投影方式靠相机位置区分：一点透视把相机放在 z 轴上，只有 z 方向
    // 的平行线汇聚；两点透视把相机抬到 y=0，竖直边保持平行，x/z 两组
    // 平行线各有一个灭点；三点透视再给相机 y 方向高度，三个轴都汇聚。
    // 正交投影不除以 w，所有平行线保持平行。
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

    let model_matrix = app.transform_3d();
    let flip_winding = app.mirror_flips_winding();
    let view_projection = proj * view;

    app.rasterizer.clear_depth();
    let (raster_left, raster_top) = app.canvas.physical_point(left, top);
    let stats = app.rasterizer.draw_mesh(
        &mut app.canvas,
        raster_left,
        raster_top,
        &app.model,
        view_projection * model_matrix,
        pipeline::DrawOptions {
            backface_cull: app.cull,
            flip_winding,
            depth_test: app.depth,
            reverse_order: app.reverse,
            near: 0.1,
            far: 100.,
            shading: Shading::Phong,
            texture: Texture::Pbr,
            material: Material {
                base: [1.0, 1.0, 1.0],
                specular: 0.45,
                shininess: 48.0,
            },
            camera: eye,
            model: model_matrix,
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
    font::draw(&mut app.canvas, 744, 101, "Blender 模型", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 132, "投影", 1, COLOR_TEXT);
    for (i, name) in ["一点", "两点", "三点", "正交"].iter().enumerate() {
        let color = if app.projection as usize == i {
            COLOR_GOLD
        } else {
            COLOR_TEXT
        };
        font::draw(&mut app.canvas, 746, 151 + i as i32 * 23, name, 1, color);
    }
    font::draw(&mut app.canvas, 744, 264, "管线", 2, COLOR_ACCENT);
    let toggles = [
        (app.cull, "剔除 开", "剔除 关"),
        (app.depth, "深度 开", "深度 关"),
        (app.reverse, "反向绘制", "正常绘制"),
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
    font::draw(&mut app.canvas, 744, 391, "三角形", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        410,
        &stats.triangles.to_string(),
        2,
        COLOR_GOLD,
    );
    font::draw(&mut app.canvas, 744, 444, "已剔除", 1, COLOR_TEXT);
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
        &format!(
            "缩放 {:.1}/{:.1}/{:.1}",
            app.scale3[0], app.scale3[1], app.scale3[2]
        ),
        1,
        COLOR_TEXT,
    );
    font::draw(
        &mut app.canvas,
        744,
        509,
        &format!(
            "镜像 X{} Y{} Z{}",
            if app.mirror3[0] { "+" } else { "-" },
            if app.mirror3[1] { "+" } else { "-" },
            if app.mirror3[2] { "+" } else { "-" }
        ),
        1,
        COLOR_TEXT,
    );
    font::draw(&mut app.canvas, 744, 532, "PBR MAPS", 1, COLOR_GREEN);
}

/// 页 5：同一球体分别用均匀、平滑与 Phong 着色。
fn lighting(app: &mut App) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app);
    let (raster_left, raster_top) = app.canvas.physical_point(left, top);
    // 三个球体使用完全相同的网格、相机、材质和光源，只切换着色模式：
    // Flat 每个三角形用面法线算一次；Gouraud 在三个顶点算色后插值；
    // Phong 插值法线，再对每个像素调用一次光照函数。
    let modes = [Shading::Flat, Shading::Gouraud, Shading::Phong];
    let names = ["均匀着色", "平滑着色", "Phong"];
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
            raster_left,
            raster_top,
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
    font::draw(&mut app.canvas, 744, 103, "光照", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 146, "均匀着色", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 164, "单个面法线", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 198, "平滑着色", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 216, "顶点颜色", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 250, "Phong 着色", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 268, "逐像素法线", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 302, "Blinn-Phong", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 334, "环境光 0.16", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 356, "1 个方向光", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 390, "材质", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 408, "橙色基色", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "高光 0.55", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 444, "光泽度 64", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 492, "F5 / 三个球体", 1, COLOR_GOLD);
}

/// 页 6：颜色、几何与环境三种纹理。
fn textures(app: &mut App) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app);
    let (raster_left, raster_top) = app.canvas.physical_point(left, top);
    // 同一球体分别采样颜色棋盘、正弦高度场扰动法线、环境反射；
    // 三者都使用 Phong 着色，方便对比“改基色/改法线/改环境光”的差异。
    let modes = [Texture::Color, Texture::Bump, Texture::Environment];
    let names = ["颜色", "凹凸", "环境"];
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
            raster_left,
            raster_top,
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
    font::draw(&mut app.canvas, 744, 103, "纹理", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 146, "颜色", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 164, "UV 棋盘 8x8", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 198, "凹凸", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 216, "正弦高度", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 234, "法线扰动", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 268, "环境", 1, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 286, "反射天空", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 304, "太阳高光", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 338, "Phong 着色", 1, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 370, "UV 来自 OBJ", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 392, "或球体 UV", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "凹凸强度", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 444, "0.018", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 492, "F6 / 三个球体", 1, COLOR_GOLD);
}

/// 页 7：CPU 光线跟踪，含硬阴影与递归反射。
///
/// 光追图分辨率与左侧视口一致；`blit` 时按 1.5 倍物理像素放大。
/// `rt_image` 为空表示需要重算，渲染完成后缓存到 `App`，后续帧直接贴图。
fn raytrace_page(app: &mut App) {
    let (left, top) = (32, 84);
    app.canvas
        .fill_rect(left, top, RT_WIDTH, RT_HEIGHT, 0x000A0E16);
    if let Some(image) = &app.rt_image {
        app.canvas
            .blit(left, top, RT_PIXEL_WIDTH, RT_PIXEL_HEIGHT, image);
    }
    app.canvas.line(
        [left, top + RT_HEIGHT as i32 - 1],
        [left + RT_WIDTH as i32 - 1, top + RT_HEIGHT as i32 - 1],
        COLOR_GRID,
    );

    app.canvas.fill_rect(726, 84, 202, 484, COLOR_PANEL);
    font::draw(&mut app.canvas, 744, 103, "光线跟踪", 2, COLOR_ACCENT);
    font::draw(&mut app.canvas, 744, 134, "Whitted / CPU", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 170, "阴影", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        190,
        if app.rt_shadows { "开" } else { "关" },
        2,
        if app.rt_shadows {
            COLOR_GREEN
        } else {
            COLOR_RED
        },
    );
    font::draw(&mut app.canvas, 744, 226, "反射", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        246,
        if app.rt_reflections { "开" } else { "关" },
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
    font::draw(&mut app.canvas, 744, 292, "光线数", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 310, &rays, 2, COLOR_GOLD);
    font::draw(&mut app.canvas, 744, 346, "耗时 ms", 1, COLOR_TEXT);
    font::draw(
        &mut app.canvas,
        744,
        364,
        &format!("{milliseconds:.0}"),
        2,
        COLOR_GOLD,
    );
    font::draw(&mut app.canvas, 744, 406, "1 阴影", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 426, "2 反射", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 446, "R 重新渲染", 1, COLOR_TEXT);
    font::draw(&mut app.canvas, 744, 482, "3 球体 + 地面", 1, COLOR_GOLD);
    font::draw(
        &mut app.canvas,
        744,
        500,
        "4x 超采样 3 次反弹",
        1,
        COLOR_TEXT,
    );
}

/// 光照/纹理页共用的暗色舞台、相机与深度清理。
///
/// 相机在 (0,0,7.6) 看向原点，40° 垂直视场；每页绘制前清空深度，
/// 避免上一页的 Z 值残留影响本页遮挡。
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

/// 画金色十字准星，用于标出变换中心或投影采样点。
fn crosshair(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.circle([x, y], 7, COLOR_GOLD);
    canvas.line([x - 11, y], [x + 11, y], COLOR_GOLD);
    canvas.line([x, y - 11], [x, y + 11], COLOR_GOLD);
}

/// 顶部页眉：课程标题与当前页码。
fn header(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 0, crate::ui::app::WIDTH, 64, 0x000B0F16);
    font::draw(
        canvas,
        28,
        14,
        "图形学绘制实验台 / 自编 CPU 光栅化",
        2,
        COLOR_TEXT,
    );
    font::draw(
        canvas,
        720,
        19,
        &format!("第 {}/7 页", mode + 1),
        1,
        COLOR_ACCENT,
    );
}

/// 底部键位栏：F1–F7 页签、保存提示与当前页专用操作。
fn controls(canvas: &mut Canvas, mode: usize) {
    canvas.fill_rect(0, 580, crate::ui::app::WIDTH, 60, 0x000B0F16);
    let pages = [
        (18, "F1 图元"),
        (104, "F2 变换"),
        (198, "F3 裁剪"),
        (286, "F4 模型"),
        (374, "F5 光照"),
        (462, "F6 纹理"),
        (550, "F7 光追"),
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
    font::draw(canvas, 660, 592, "S 保存图像", 1, COLOR_GREEN);
    font::draw(canvas, 800, 592, "Esc 退出", 1, COLOR_TEXT);
    let hint = match mode {
        1 => Some("二维  IJKL 平移  A/D 中心  Q/E U/O 缩放  M 镜像  PgUp/PgDn 错切"),
        3 => Some(
            "三维  方向键/JL 旋转  Shift+方向键 中心  H/; IK/NB 平移  Q/E U/O [/] 缩放  5/6/7 镜像  PgUp/Dn 错切",
        ),
        4 => Some("光照  均匀着色（面法线）/ 平滑着色（顶点颜色）/ Phong（逐像素）"),
        5 => Some("纹理  颜色棋盘 / 正弦凹凸 / 环境反射"),
        6 => Some("光追  1 阴影  2 反射  R 重新渲染"),
        _ => None,
    };
    if let Some(hint) = hint {
        font::draw(canvas, 24, 614, hint, 1, COLOR_GOLD);
    }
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
