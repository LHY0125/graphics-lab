use super::*;
use crate::app::Projection;
use crate::geometry::geom3d::Mat4;
use crate::render::pipeline;
use crate::render::shade::{Material, Shading, Texture};

/// 页 4：Blender 导出的 OBJ 与 PNG 贴图走完整三维管线。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 80);
    let (view_w, view_h) = (PANEL_WIDTH, PANEL_HEIGHT);
    canvas.fill_rect(left, top, view_w, view_h, 0x000C111A);
    grid(canvas, left, top, view_w as i32, view_h as i32);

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
    let (raster_left, raster_top) = canvas.physical_point(left, top);
    let _stats = app.rasterizer.draw_mesh(
        canvas,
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
        crosshair(canvas, x, y);
    }
}
