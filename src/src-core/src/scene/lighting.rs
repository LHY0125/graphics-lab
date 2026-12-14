use super::*;
use crate::render::pipeline;
use crate::render::shade::{Light, Material, Shading, Texture};

/// 页 5：同一球体分别用均匀、平滑与 Phong 着色。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app, canvas);
    let (raster_left, raster_top) = canvas.physical_point(left, top);
    let modes = [Shading::Flat, Shading::Gouraud, Shading::Phong];
    for (i, &shading) in modes.iter().enumerate() {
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
            canvas,
            raster_left,
            raster_top,
            &app.sphere,
            view_projection * model,
            options,
        );
    }
}
