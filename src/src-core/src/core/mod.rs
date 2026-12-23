//! Tauri 与 Vue 共用的会话、命令和帧协议。

mod command;
mod frame;
mod state;

pub use command::{Command, Field2d, Field3d, FieldCamera, Flag};
pub use frame::{Frame, RenderResult};
pub use state::{CameraState, Flags, Snapshot, Stats, Transform2d, Transform3d};

use std::path::Path;

use crate::app::{
    App, CAMERA_DISTANCE_MAX, CAMERA_DISTANCE_MIN, CAMERA_FOV_MAX, CAMERA_FOV_MIN,
    CAMERA_PITCH_LIMIT, CAMERA_YAW_LIMIT,
};
use crate::config::{PAGE_COUNT, RAYTRACE_PAGE};
use crate::scene;

/// Rust 侧唯一状态源；所有页面、变换和渲染缓存都在这里。
pub struct CoreSession {
    app: App,
}

impl CoreSession {
    pub fn new() -> Self {
        Self { app: App::new() }
    }

    /// 按当前页面渲染并保存视口 PNG；路径由 Tauri 保存对话框提供。
    pub fn save_png(&mut self, path: &Path) -> Result<(), String> {
        let page = self.app.mode;
        let canvas = scene::render_viewport(&mut self.app, page);
        canvas
            .save_png(path)
            .map_err(|error| format!("写入 PNG 失败: {error}"))
    }

    pub fn snapshot(&self) -> Snapshot {
        let app = &self.app;
        let stats = if app.mode == RAYTRACE_PAGE {
            app.rt_stats
                .map(|stats| Stats {
                    rays: stats.rays,
                    milliseconds: stats.milliseconds,
                })
                .unwrap_or_default()
        } else {
            Stats::default()
        };
        Snapshot {
            page: app.mode as u8,
            projection: app.projection,
            camera: CameraState {
                yaw: app.camera_yaw,
                pitch: app.camera_pitch,
                distance: app.camera_distance,
                fov: app.camera_fov,
            },
            flags: Flags {
                cull: app.cull,
                depth: app.depth,
                reverse: app.reverse,
                clip_test: app.clip_test,
                shadows: app.rt_shadows,
                reflections: app.rt_reflections,
            },
            transform2d: Transform2d {
                angle: app.angle,
                pivot: app.pivot,
                shift: app.shift,
                scale: app.scale,
                shear: app.shear2,
                mirror: app.mirror2,
            },
            transform3d: Transform3d {
                rotation: app.rotation3,
                translation: app.translation3,
                pivot: app.pivot3,
                scale: app.scale3,
                mirror: app.mirror3,
                shear: app.shear3,
            },
            ray_samples: app.rt_samples,
            stats,
        }
    }

    /// 校验并应用一条前端命令，返回只读快照。
    pub fn dispatch(&mut self, command: Command) -> Result<Snapshot, String> {
        match command {
            Command::Noop => {}
            Command::SetPage { page } => {
                if page as usize >= PAGE_COUNT {
                    return Err(format!("页面编号无效: {page}"));
                }
                self.app.set_mode(page as usize);
            }
            Command::SetProjection { projection } => self.app.set_projection(projection),
            Command::AlignProjection => self.app.align_projection(),
            Command::SetCamera { field, value } => {
                if !value.is_finite() {
                    return Err("相机参数必须是有限数".to_string());
                }
                match field {
                    FieldCamera::Yaw => {
                        self.app.camera_yaw = value.clamp(-CAMERA_YAW_LIMIT, CAMERA_YAW_LIMIT);
                    }
                    FieldCamera::Pitch => {
                        self.app.camera_pitch =
                            value.clamp(-CAMERA_PITCH_LIMIT, CAMERA_PITCH_LIMIT);
                    }
                    FieldCamera::Distance => {
                        self.app.camera_distance =
                            value.clamp(CAMERA_DISTANCE_MIN, CAMERA_DISTANCE_MAX);
                    }
                    FieldCamera::Fov => {
                        self.app.camera_fov = value.clamp(CAMERA_FOV_MIN, CAMERA_FOV_MAX);
                    }
                }
            }
            Command::SetFlag { flag, value } => match flag {
                Flag::Cull => self.app.cull = value,
                Flag::Depth => self.app.depth = value,
                Flag::Reverse => self.app.reverse = value,
                Flag::ClipTest => self.app.clip_test = value,
                Flag::Shadows => {
                    self.app.rt_shadows = value;
                    self.app.rt_image = None;
                }
                Flag::Reflections => {
                    self.app.rt_reflections = value;
                    self.app.rt_image = None;
                }
            },
            Command::Nudge2d { field, delta } => {
                if !delta.is_finite() {
                    return Err("二维增量必须是有限数".to_string());
                }
                match field {
                    Field2d::Angle => self.app.angle += delta,
                    Field2d::PivotX => self.app.pivot[0] += delta,
                    Field2d::PivotY => self.app.pivot[1] += delta,
                    Field2d::ShiftX => self.app.shift[0] += delta,
                    Field2d::ShiftY => self.app.shift[1] += delta,
                    Field2d::ScaleX => {
                        self.app.scale[0] = (self.app.scale[0] + delta).clamp(0.2, 3.0)
                    }
                    Field2d::ScaleY => {
                        self.app.scale[1] = (self.app.scale[1] + delta).clamp(0.2, 3.0)
                    }
                    Field2d::ShearXByY => {
                        self.app.shear2[0] = (self.app.shear2[0] + delta).clamp(-1.0, 1.0)
                    }
                    Field2d::ShearYByX => {
                        self.app.shear2[1] = (self.app.shear2[1] + delta).clamp(-1.0, 1.0)
                    }
                }
            }
            Command::Nudge3d { field, delta } => {
                if !delta.is_finite() {
                    return Err("三维增量必须是有限数".to_string());
                }
                match field {
                    Field3d::RotationX => self.app.rotation3[0] += delta,
                    Field3d::RotationY => self.app.rotation3[1] += delta,
                    Field3d::RotationZ => self.app.rotation3[2] += delta,
                    Field3d::TranslationX => self.app.translation3[0] += delta,
                    Field3d::TranslationY => self.app.translation3[1] += delta,
                    Field3d::TranslationZ => self.app.translation3[2] += delta,
                    Field3d::PivotX => self.app.pivot3[0] += delta,
                    Field3d::PivotY => self.app.pivot3[1] += delta,
                    Field3d::PivotZ => self.app.pivot3[2] += delta,
                    Field3d::ScaleX => {
                        self.app.scale3[0] = (self.app.scale3[0] + delta).clamp(0.25, 2.5)
                    }
                    Field3d::ScaleY => {
                        self.app.scale3[1] = (self.app.scale3[1] + delta).clamp(0.25, 2.5)
                    }
                    Field3d::ScaleZ => {
                        self.app.scale3[2] = (self.app.scale3[2] + delta).clamp(0.25, 2.5)
                    }
                    Field3d::Shear => self.app.shear3 = (self.app.shear3 + delta).clamp(-0.8, 0.8),
                }
            }
            Command::Set2d { field, value } => {
                if !value.is_finite() {
                    return Err("二维参数必须是有限数".to_string());
                }
                match field {
                    Field2d::Angle => self.app.angle = value,
                    Field2d::PivotX => self.app.pivot[0] = value,
                    Field2d::PivotY => self.app.pivot[1] = value,
                    Field2d::ShiftX => self.app.shift[0] = value,
                    Field2d::ShiftY => self.app.shift[1] = value,
                    Field2d::ScaleX => self.app.scale[0] = value.clamp(0.2, 3.0),
                    Field2d::ScaleY => self.app.scale[1] = value.clamp(0.2, 3.0),
                    Field2d::ShearXByY => self.app.shear2[0] = value.clamp(-1.0, 1.0),
                    Field2d::ShearYByX => self.app.shear2[1] = value.clamp(-1.0, 1.0),
                }
            }
            Command::Set3d { field, value } => {
                if !value.is_finite() {
                    return Err("三维参数必须是有限数".to_string());
                }
                match field {
                    Field3d::RotationX => self.app.rotation3[0] = value,
                    Field3d::RotationY => self.app.rotation3[1] = value,
                    Field3d::RotationZ => self.app.rotation3[2] = value,
                    Field3d::TranslationX => self.app.translation3[0] = value,
                    Field3d::TranslationY => self.app.translation3[1] = value,
                    Field3d::TranslationZ => self.app.translation3[2] = value,
                    Field3d::PivotX => self.app.pivot3[0] = value,
                    Field3d::PivotY => self.app.pivot3[1] = value,
                    Field3d::PivotZ => self.app.pivot3[2] = value,
                    Field3d::ScaleX => self.app.scale3[0] = value.clamp(0.25, 2.5),
                    Field3d::ScaleY => self.app.scale3[1] = value.clamp(0.25, 2.5),
                    Field3d::ScaleZ => self.app.scale3[2] = value.clamp(0.25, 2.5),
                    Field3d::Shear => self.app.shear3 = value.clamp(-0.8, 0.8),
                }
            }
            Command::SetMirror2d { axis, value } => {
                let axis = axis as usize;
                if axis > 1 {
                    return Err(format!("二维镜像轴无效: {axis}"));
                }
                self.app.mirror2[axis] = value;
            }
            Command::SetMirror3d { axis, value } => {
                let axis = axis as usize;
                if axis > 2 {
                    return Err(format!("镜像轴无效: {axis}"));
                }
                self.app.mirror3[axis] = value;
            }
            Command::SetRay {
                shadows,
                reflections,
                samples,
            } => {
                if let Some(value) = shadows {
                    self.app.rt_shadows = value;
                    self.app.rt_image = None;
                }
                if let Some(value) = reflections {
                    self.app.rt_reflections = value;
                    self.app.rt_image = None;
                }
                if let Some(value) = samples {
                    self.app.rt_samples = value.clamp(1, 4);
                    self.app.rt_image = None;
                }
            }
            Command::LoadObj { path } => {
                let source = std::fs::read_to_string(&path)
                    .map_err(|error| format!("读取 OBJ 失败: {error}"))?;
                self.app.load_model_from_obj(&source)?;
            }
            Command::ResetPage => self.app.reset_page(),
        }
        Ok(self.snapshot())
    }

    /// 渲染当前页；`scene::render_viewport` 会刷新 F7 光追缓存。
    pub fn render_frame(&mut self, frame_id: u32) -> (Frame, RenderResult) {
        let page = self.app.mode as u8;
        let canvas = scene::render_viewport(&mut self.app, page as usize);
        let width = u16::try_from(canvas.width).expect("视口宽度超过 u16");
        let height = u16::try_from(canvas.height).expect("视口高度超过 u16");
        let mut rgba = Vec::with_capacity(canvas.pixels.len() * 4);
        for pixel in canvas.pixels {
            rgba.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8, 255]);
        }
        let snapshot = self.snapshot();
        let stats = snapshot.stats;
        (
            Frame {
                width,
                height,
                page,
                frame_id,
                rgba,
            },
            RenderResult {
                frame_id,
                width,
                height,
                page,
                stats,
                snapshot,
            },
        )
    }
}

impl Default for CoreSession {
    fn default() -> Self {
        Self::new()
    }
}
