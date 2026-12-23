use serde::Serialize;

use crate::app::{Projection, RayMode};

/// 供 Vue 控件显示的只读状态；Rust 是唯一事实源。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub page: u8,
    pub projection: Projection,
    pub camera: CameraState,
    pub flags: Flags,
    pub transform2d: Transform2d,
    pub transform3d: Transform3d,
    pub ray_samples: usize,
    pub ray_mode: RayMode,
    pub ray_refraction: bool,
    pub ray_ior: f64,
    pub ray_transmission: f64,
    pub ray_light_radius: f64,
    pub ray_shadow_samples: usize,
    pub ray_path_depth: usize,
    pub stats: Stats,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraState {
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    pub fov: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Flags {
    pub cull: bool,
    pub depth: bool,
    pub reverse: bool,
    pub clip_test: bool,
    pub shadows: bool,
    pub reflections: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transform2d {
    pub angle: f64,
    pub pivot: [f64; 2],
    pub shift: [f64; 2],
    pub scale: [f64; 2],
    pub shear: [f64; 2],
    pub mirror: [bool; 2],
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transform3d {
    pub rotation: [f64; 3],
    pub translation: [f64; 3],
    pub pivot: [f64; 3],
    pub scale: [f64; 3],
    pub mirror: [bool; 3],
    pub shear: f64,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub rays: usize,
    pub milliseconds: f64,
}
