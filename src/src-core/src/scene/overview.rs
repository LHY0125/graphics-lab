//! 第8页：同一花瓶模型的四阶段图形真实感展示。
//!
//! 四格共用模型、相机、投影与光照，只改变渲染阶段：
//! 线框 → Phong 着色 → PBR 纹理 → 地面投影阴影。

use std::collections::BTreeSet;

use super::*;
use crate::config::{
    OVERVIEW_CAMERA_DISTANCE, OVERVIEW_CAMERA_FOV_DEG, OVERVIEW_CAMERA_PITCH,
    OVERVIEW_CAMERA_TARGET, OVERVIEW_CAMERA_YAW, OVERVIEW_CELL_HEIGHT, OVERVIEW_CELL_WIDTH,
    OVERVIEW_CELL_X, OVERVIEW_CELL_Y, OVERVIEW_CLIP_EPSILON, OVERVIEW_GROUND_COLOR,
    OVERVIEW_GROUND_EPSILON, OVERVIEW_GROUND_HALF_EXTENT, OVERVIEW_GROUND_Y,
    OVERVIEW_MATERIAL_BASE, OVERVIEW_MATERIAL_SHININESS, OVERVIEW_MATERIAL_SPECULAR,
    OVERVIEW_PANEL_BG, OVERVIEW_PROJECTION_FAR, OVERVIEW_PROJECTION_NEAR,
    OVERVIEW_PROJECTION_W_EPSILON, OVERVIEW_SCENE_BG, OVERVIEW_SCENE_HEIGHT, OVERVIEW_SHADOW_COLOR,
    OVERVIEW_SHADOW_DIRECTION_EPSILON, OVERVIEW_WIREFRAME_COLOR, UI_SCALE,
};
use crate::geometry::geom2d::{clip_liang_barsky, Rect};
use crate::geometry::geom3d::Mat4;
use crate::model::mesh::Mesh;
use crate::render::pipeline::{self, DrawOptions};
use crate::render::shade::{Light, Material, Shading, Texture};

struct MeshDraw<'a> {
    mesh: &'a Mesh,
    view_projection: Mat4,
    panel: &'a Panel,
    eye: [f64; 3],
    light: Light,
    texture: Texture,
    material: Material,
}

#[derive(Clone, Copy)]
struct Panel {
    cell_x: i32,
    cell_y: i32,
    phys_left: i32,
    phys_top: i32,
    phys_w: usize,
    phys_h: usize,
    scene_x: f64,
    scene_y: f64,
    scene_w: f64,
    scene_h: f64,
}

pub(super) fn draw(app: &mut App, canvas: &mut Canvas) {
    let panels = layout_panels(canvas);
    let eye = camera_eye();

    for (index, panel) in panels.iter().enumerate() {
        draw_panel_frame(canvas, panel);
        let aspect = panel.phys_w as f64 / panel.phys_h as f64;
        let view = Mat4::look_at(eye, OVERVIEW_CAMERA_TARGET);
        let projection = Mat4::perspective(
            OVERVIEW_CAMERA_FOV_DEG.to_radians(),
            aspect,
            OVERVIEW_PROJECTION_NEAR,
            OVERVIEW_PROJECTION_FAR,
        );
        let view_projection = projection * view;
        let light = Light::default();

        match index {
            0 => draw_wireframe(canvas, &app.vase_wireframe, view_projection, panel),
            1 => draw_mesh(
                canvas,
                MeshDraw {
                    mesh: &app.vase_model,
                    view_projection,
                    panel,
                    eye,
                    light,
                    texture: Texture::None,
                    material: Material {
                        base: OVERVIEW_MATERIAL_BASE,
                        specular: OVERVIEW_MATERIAL_SPECULAR,
                        shininess: OVERVIEW_MATERIAL_SHININESS,
                    },
                },
            ),
            2 => draw_mesh(
                canvas,
                MeshDraw {
                    mesh: &app.vase_model,
                    view_projection,
                    panel,
                    eye,
                    light,
                    texture: Texture::VasePbr,
                    material: Material::default(),
                },
            ),
            3 => draw_shadow_scene(canvas, &app.vase_model, view_projection, panel, eye, light),
            _ => {}
        }
    }
}

fn layout_panels(canvas: &Canvas) -> [Panel; 4] {
    let mut panels = [Panel {
        cell_x: 0,
        cell_y: 0,
        phys_left: 0,
        phys_top: 0,
        phys_w: 0,
        phys_h: 0,
        scene_x: 0.0,
        scene_y: 0.0,
        scene_w: 0.0,
        scene_h: 0.0,
    }; 4];
    for (index, panel) in panels.iter_mut().enumerate() {
        let cell_x = OVERVIEW_CELL_X[index % 2];
        let cell_y = OVERVIEW_CELL_Y[index / 2];
        let (left, top) = canvas.physical_point(cell_x, cell_y);
        let (right, bottom) =
            canvas.physical_point(cell_x + OVERVIEW_CELL_WIDTH, cell_y + OVERVIEW_SCENE_HEIGHT);
        let phys_w = (right - left).max(1) as usize;
        let phys_h = (bottom - top).max(1) as usize;
        *panel = Panel {
            cell_x,
            cell_y,
            phys_left: left,
            phys_top: top,
            phys_w,
            phys_h,
            scene_x: cell_x as f64,
            scene_y: cell_y as f64,
            scene_w: phys_w as f64 / UI_SCALE,
            scene_h: phys_h as f64 / UI_SCALE,
        };
    }
    panels
}

fn camera_eye() -> [f64; 3] {
    let cos_pitch = OVERVIEW_CAMERA_PITCH.cos();
    [
        OVERVIEW_CAMERA_DISTANCE * cos_pitch * OVERVIEW_CAMERA_YAW.sin(),
        OVERVIEW_CAMERA_DISTANCE * OVERVIEW_CAMERA_PITCH.sin(),
        OVERVIEW_CAMERA_DISTANCE * cos_pitch * OVERVIEW_CAMERA_YAW.cos(),
    ]
}

fn draw_panel_frame(canvas: &mut Canvas, panel: &Panel) {
    canvas.fill_rect(
        panel.cell_x,
        panel.cell_y,
        OVERVIEW_CELL_WIDTH as usize,
        OVERVIEW_CELL_HEIGHT as usize,
        OVERVIEW_PANEL_BG,
    );
    canvas.fill_rect(
        panel.cell_x,
        panel.cell_y,
        OVERVIEW_CELL_WIDTH as usize,
        OVERVIEW_SCENE_HEIGHT as usize,
        OVERVIEW_SCENE_BG,
    );
    let left = panel.cell_x;
    let top = panel.cell_y;
    let right = left + OVERVIEW_CELL_WIDTH - 1;
    let bottom = top + OVERVIEW_CELL_HEIGHT - 1;
    let scene_bottom = top + OVERVIEW_SCENE_HEIGHT;
    canvas.line([left, top], [right, top], COLOR_GRID);
    canvas.line([left, top], [left, bottom], COLOR_GRID);
    canvas.line([right, top], [right, bottom], COLOR_GRID);
    canvas.line([left, bottom], [right, bottom], COLOR_GRID);
    canvas.line([left, scene_bottom], [right, scene_bottom], COLOR_GRID);
}

fn draw_wireframe(canvas: &mut Canvas, mesh: &Mesh, view_projection: Mat4, panel: &Panel) {
    let model = Mat4::IDENTITY;
    let vp = view_projection * model;
    let rect = Rect::new(
        panel.scene_x,
        panel.scene_y,
        panel.scene_x + panel.scene_w,
        panel.scene_y + panel.scene_h,
    );
    let mut edges = BTreeSet::new();
    for [a, b, c] in &mesh.triangles {
        for (i, j) in [(*a, *b), (*b, *c), (*c, *a)] {
            edges.insert(if i <= j { (i, j) } else { (j, i) });
        }
    }
    for (a, b) in edges {
        let (Some(start), Some(end)) = (
            project_point(vp, mesh.vertices[a], panel),
            project_point(vp, mesh.vertices[b], panel),
        ) else {
            continue;
        };
        let Some(clipped) = clip_liang_barsky(rect, start, end) else {
            continue;
        };
        canvas.line(
            [clipped[0][0].round() as i32, clipped[0][1].round() as i32],
            [clipped[1][0].round() as i32, clipped[1][1].round() as i32],
            OVERVIEW_WIREFRAME_COLOR,
        );
    }
}

fn draw_mesh(canvas: &mut Canvas, draw: MeshDraw) {
    let MeshDraw {
        mesh,
        view_projection,
        panel,
        eye,
        light,
        texture,
        material,
    } = draw;
    let mut rasterizer = pipeline::Rasterizer::new(panel.phys_w, panel.phys_h);
    let options = DrawOptions {
        backface_cull: true,
        flip_winding: false,
        depth_test: true,
        reverse_order: false,
        near: OVERVIEW_PROJECTION_NEAR,
        far: OVERVIEW_PROJECTION_FAR,
        shading: Shading::Phong,
        texture,
        material,
        light,
        camera: eye,
        model: Mat4::IDENTITY,
    };
    rasterizer.draw_mesh(
        canvas,
        panel.phys_left,
        panel.phys_top,
        mesh,
        view_projection,
        options,
    );
}

fn draw_shadow_scene(
    canvas: &mut Canvas,
    mesh: &Mesh,
    view_projection: Mat4,
    panel: &Panel,
    eye: [f64; 3],
    light: Light,
) {
    // 地面先画，阴影和模型再依次覆盖，保证前后关系稳定。
    let ground_extent = OVERVIEW_GROUND_HALF_EXTENT;
    let ground = [
        [-ground_extent, OVERVIEW_GROUND_Y, ground_extent],
        [ground_extent, OVERVIEW_GROUND_Y, ground_extent],
        [ground_extent, OVERVIEW_GROUND_Y, -ground_extent],
        [-ground_extent, OVERVIEW_GROUND_Y, -ground_extent],
    ];
    fill_world_polygon(
        canvas,
        view_projection,
        panel,
        &ground,
        OVERVIEW_GROUND_COLOR,
    );

    let direction = light.direction;
    if direction[1].abs() > OVERVIEW_SHADOW_DIRECTION_EPSILON {
        for [a, b, c] in &mesh.triangles {
            let mut shadow = [[0.0; 2]; 3];
            let mut valid = true;
            for (slot, index) in shadow.iter_mut().zip([*a, *b, *c]) {
                let vertex = mesh.vertices[index];
                let world = Mat4::IDENTITY.apply([vertex[0], vertex[1], vertex[2], 1.0]);
                if world[1] <= OVERVIEW_GROUND_Y + OVERVIEW_GROUND_EPSILON {
                    valid = false;
                    break;
                }
                let t = (world[1] - OVERVIEW_GROUND_Y) / direction[1];
                let projected_world = [
                    world[0] - direction[0] * t,
                    OVERVIEW_GROUND_Y,
                    world[2] - direction[2] * t,
                ];
                let Some(point) = project_point(view_projection, projected_world, panel) else {
                    valid = false;
                    break;
                };
                *slot = point;
            }
            if valid {
                fill_polygon(
                    canvas,
                    &clip_polygon_to_panel(&shadow, panel),
                    OVERVIEW_SHADOW_COLOR,
                );
            }
        }
    }

    draw_mesh(
        canvas,
        MeshDraw {
            mesh,
            view_projection,
            panel,
            eye,
            light,
            texture: Texture::VasePbr,
            material: Material::default(),
        },
    );
}

fn project_point(view_projection: Mat4, point: [f64; 3], panel: &Panel) -> Option<[f64; 2]> {
    let clip = view_projection.apply([point[0], point[1], point[2], 1.0]);
    if !clip[3].is_finite() || clip[3] <= OVERVIEW_PROJECTION_W_EPSILON {
        return None;
    }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    if !ndc.iter().all(|value| value.is_finite()) {
        return None;
    }
    let px = (ndc[0] * 0.5 + 0.5) * panel.phys_w as f64;
    let py = (0.5 - ndc[1] * 0.5) * panel.phys_h as f64;
    Some([panel.scene_x + px / UI_SCALE, panel.scene_y + py / UI_SCALE])
}

fn fill_world_polygon(
    canvas: &mut Canvas,
    view_projection: Mat4,
    panel: &Panel,
    points: &[[f64; 3]],
    color: u32,
) {
    let projected: Vec<[f64; 2]> = points
        .iter()
        .filter_map(|point| project_point(view_projection, *point, panel))
        .collect();
    if projected.len() < 3 {
        return;
    }
    let clipped = clip_polygon_to_panel(&projected, panel);
    fill_polygon(canvas, &clipped, color);
}

fn clip_polygon_to_panel(points: &[[f64; 2]], panel: &Panel) -> Vec<[f64; 2]> {
    let mut polygon = points.to_vec();
    let min_x = panel.scene_x;
    let max_x = panel.scene_x + panel.scene_w;
    let min_y = panel.scene_y;
    let max_y = panel.scene_y + panel.scene_h;
    for (axis, bound, keep_greater) in [
        (0, min_x, true),
        (0, max_x, false),
        (1, min_y, true),
        (1, max_y, false),
    ] {
        polygon = clip_polygon_plane(&polygon, axis, bound, keep_greater);
        if polygon.len() < 3 {
            return Vec::new();
        }
    }
    polygon
}

fn clip_polygon_plane(
    points: &[[f64; 2]],
    axis: usize,
    bound: f64,
    keep_greater: bool,
) -> Vec<[f64; 2]> {
    let inside = |point: [f64; 2]| {
        if keep_greater {
            point[axis] >= bound
        } else {
            point[axis] <= bound
        }
    };
    let mut output = Vec::with_capacity(points.len() + 1);
    for index in 0..points.len() {
        let current = points[index];
        let next = points[(index + 1) % points.len()];
        let current_inside = inside(current);
        let next_inside = inside(next);
        if current_inside {
            output.push(current);
        }
        if current_inside != next_inside {
            let denominator = next[axis] - current[axis];
            if denominator.abs() > OVERVIEW_CLIP_EPSILON {
                let t = (bound - current[axis]) / denominator;
                let other = 1 - axis;
                let mut intersection = current;
                intersection[axis] = bound;
                intersection[other] = current[other] + (next[other] - current[other]) * t;
                output.push(intersection);
            }
        }
    }
    output
}

fn fill_polygon(canvas: &mut Canvas, points: &[[f64; 2]], color: u32) {
    if points.len() < 3 {
        return;
    }
    let first = [points[0][0].round() as i32, points[0][1].round() as i32];
    for index in 1..points.len() - 1 {
        let b = [
            points[index][0].round() as i32,
            points[index][1].round() as i32,
        ];
        let c = [
            points[index + 1][0].round() as i32,
            points[index + 1][1].round() as i32,
        ];
        canvas.triangle([first, b, c], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene;

    fn panel_checksum(canvas: &Canvas, index: usize) -> (usize, u64) {
        let panels = layout_panels(canvas);
        let panel = panels[index];
        let mut changed = 0usize;
        let mut hash = 1469598103934665603u64;
        let top = panel.phys_top.max(0) as usize;
        let left = panel.phys_left.max(0) as usize;
        for y in top..top + panel.phys_h {
            for x in left..left + panel.phys_w {
                let pixel = canvas.pixels[y * canvas.width + x];
                if pixel != OVERVIEW_SCENE_BG && pixel != OVERVIEW_PANEL_BG && pixel != COLOR_BG {
                    changed += 1;
                }
                hash ^= pixel as u64;
                hash = hash.wrapping_mul(1099511628211);
            }
        }
        (changed, hash)
    }

    #[test]
    fn overview_renders_four_nonblank_panels() {
        let mut app = App::new();
        let canvas = scene::render_viewport(&mut app, crate::config::OVERVIEW_PAGE);
        let counts: Vec<usize> = (0..4).map(|i| panel_checksum(&canvas, i).0).collect();
        assert!(
            counts.iter().all(|&count| count > 500),
            "四格应包含模型像素: {counts:?}"
        );
    }

    #[test]
    fn overview_stages_are_visually_distinct() {
        let mut app = App::new();
        let canvas = scene::render_viewport(&mut app, crate::config::OVERVIEW_PAGE);
        let hashes: Vec<u64> = (0..4).map(|i| panel_checksum(&canvas, i).1).collect();
        for first in 0..4 {
            for second in first + 1..4 {
                assert_ne!(
                    hashes[first], hashes[second],
                    "阶段{first}与阶段{second}不应相同"
                );
            }
        }
    }

    #[test]
    fn overview_render_is_deterministic() {
        let mut first_app = App::new();
        let mut second_app = App::new();
        let first = scene::render_viewport(&mut first_app, crate::config::OVERVIEW_PAGE);
        let second = scene::render_viewport(&mut second_app, crate::config::OVERVIEW_PAGE);
        assert_eq!(first.pixels, second.pixels);
    }
}
