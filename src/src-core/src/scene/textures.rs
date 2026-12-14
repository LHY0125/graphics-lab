use super::*;
use crate::render::pipeline;
use crate::render::shade::{Light, Material, Shading, Texture};

/// 页 6：颜色、几何与环境三种纹理。
pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let (left, top) = (32, 84);
    let (view_projection, eye) = sphere_stage(app, canvas);
    let (raster_left, raster_top) = canvas.physical_point(left, top);
    let modes = [Texture::Color, Texture::Bump, Texture::Environment];
    for (i, &texture) in modes.iter().enumerate() {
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
            canvas,
            raster_left,
            raster_top,
            &app.sphere,
            view_projection * model,
            options,
        );
    }
}
