//! 平台入口：`--shot` 批量出图，否则打开窗口并进入事件循环。

mod app;
mod canvas;
mod font;
mod geom2d;
mod geom3d;
mod mesh;
mod pages;
mod pipeline;
mod raytrace;
mod shade;

use app::{App, HEIGHT, WIDTH};
use minifb::{Key, Window, WindowOptions};
use std::path::Path;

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
    let mut app = App::new();
    if std::env::args().any(|arg| arg == "--shot") {
        shoot(&mut app);
        return;
    }
    let mut window = Window::new(
        "Graphics Lab — 自编 CPU 光栅化实验台",
        WIDTH,
        HEIGHT,
        WindowOptions {
            resize: false,
            ..WindowOptions::default()
        },
    )
    .expect("无法创建窗口：请检查本机窗口环境");
    window.set_target_fps(60);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        app.update(&window);
        app.render();
        window
            .update_with_buffer(&app.canvas.pixels, WIDTH, HEIGHT)
            .expect("窗口缓冲区更新失败");
    }
}
