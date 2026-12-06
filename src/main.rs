//! 平台入口：`--shot` 批量出图，否则打开窗口并进入事件循环。

mod app;
mod canvas;
mod font;
mod font_data;
mod geom2d;
mod geom3d;
mod mesh;
mod pages;
mod pipeline;
mod raytrace;
mod shade;

use app::App;
use minifb::{Key, Window, WindowOptions};
use std::path::Path;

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
