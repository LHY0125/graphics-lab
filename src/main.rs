//! 程序入口与整体数据流。
//!
//! `App::new` 创建 960×640 逻辑画布、固定分辨率的 Z-buffer 光栅化器和
//! Blender 模型/球体网格。主循环每帧先调用 `App::update` 处理键位，再调用
//! `App::render`：`render` 在 F7 页按需刷新光线跟踪缓存，最后统一交给
//! `ui::pages::draw` 绘制七页。窗口只负责显示最终像素，几何变换、裁剪、
//! 着色、纹理和光线跟踪全部由 CPU 完成。
//!
//! `--shot` 不创建窗口，按 F1–F7 顺序输出七张 PPM，供报告插图使用。

mod geometry;
mod model;
mod render;
mod ui;

use minifb::{Key, Window, WindowOptions};
use std::path::Path;
use ui::app::App;

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
}

/// 让窗口按物理像素创建，避免 Windows 把 1440×960 缓冲再次放大。
fn enable_dpi_awareness() {
    #[cfg(windows)]
    unsafe {
        SetProcessDPIAware();
    }
}

/// 无窗口模式：输出七页 PPM，供课程报告插图。
fn shoot(app: &mut App) {
    for (mode, name) in [
        "primitives",
        "transforms",
        "clipping",
        "model",
        "lighting",
        "textures",
        "raytrace",
    ]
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
    enable_dpi_awareness();
    let mut app = App::new();
    if std::env::args().any(|arg| arg == "--shot") {
        shoot(&mut app);
        return;
    }
    let (width, height) = (app.canvas.width, app.canvas.height);
    let mut window = Window::new(
        "图形学绘制实验台 — 自编 CPU 光栅化",
        width,
        height,
        WindowOptions {
            resize: false,
            ..WindowOptions::default()
        },
    )
    .expect("无法创建窗口：请检查本机窗口环境");
    // 1440×960 客户区在 1152 高的屏幕上居中会被任务栏盖住底部提示行。
    window.set_position(0, 0);
    window.set_target_fps(60);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        app.update(&window);
        app.render();
        window
            .update_with_buffer(&app.canvas.pixels, width, height)
            .expect("窗口缓冲区更新失败");
    }
}
