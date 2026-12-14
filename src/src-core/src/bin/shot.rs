use std::path::Path;

use graphics_lab_core::app::App;
use graphics_lab_core::scene;

/// 无窗口回归模式：输出七页视口 PPM，供算法回归与像素基线比较。
fn shoot() {
    let mut app = App::new();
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
        let canvas = scene::render_viewport(&mut app, mode);
        canvas
            .save_ppm(Path::new(&format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

fn main() {
    if std::env::args().any(|arg| arg == "--shot") {
        shoot();
        return;
    }
    eprintln!("graphics-lab-shot 只支持 --shot");
    std::process::exit(2);
}
