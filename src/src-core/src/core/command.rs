use serde::Deserialize;

use crate::app::{Projection, RayMode};

/// 前端命令；Rust 校验并修改唯一状态源。
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Command {
    Noop,
    SetPage {
        page: u8,
    },
    SetProjection {
        projection: Projection,
    },
    AlignProjection,
    SetCamera {
        field: FieldCamera,
        value: f64,
    },
    SetFlag {
        flag: Flag,
        value: bool,
    },
    Nudge2d {
        field: Field2d,
        delta: f64,
    },
    Set2d {
        field: Field2d,
        value: f64,
    },
    Nudge3d {
        field: Field3d,
        delta: f64,
    },
    Set3d {
        field: Field3d,
        value: f64,
    },
    SetMirror2d {
        axis: u8,
        value: bool,
    },
    SetMirror3d {
        axis: u8,
        value: bool,
    },
    SetRay {
        shadows: Option<bool>,
        reflections: Option<bool>,
        samples: Option<usize>,
        mode: Option<RayMode>,
        refraction: Option<bool>,
        ior: Option<f64>,
        transmission: Option<f64>,
        #[serde(rename = "lightRadius")]
        light_radius: Option<f64>,
        #[serde(rename = "shadowSamples")]
        shadow_samples: Option<usize>,
        #[serde(rename = "pathDepth")]
        path_depth: Option<usize>,
    },
    LoadObj {
        path: String,
    },
    ResetPage,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Flag {
    Cull,
    Depth,
    Reverse,
    ClipTest,
    Shadows,
    Reflections,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field2d {
    Angle,
    PivotX,
    PivotY,
    ShiftX,
    ShiftY,
    ScaleX,
    ScaleY,
    ShearXByY,
    ShearYByX,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldCamera {
    Yaw,
    Pitch,
    Distance,
    Fov,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field3d {
    RotationX,
    RotationY,
    RotationZ,
    TranslationX,
    TranslationY,
    TranslationZ,
    PivotX,
    PivotY,
    PivotZ,
    ScaleX,
    ScaleY,
    ScaleZ,
    Shear,
}
