use std::path::Path;

use graphics_lab_core::ui::app::App;

/// 无窗口模式：输出七页 PPM，供课程报告插图与回归比较。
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
        app.set_mode(mode);
        app.render();
        app.save_ppm(Path::new(&format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

fn main() {
    let mut app = App::new();
    if std::env::args().any(|arg| arg == "--shot") {
        shoot(&mut app);
        return;
    }
    eprintln!("graphics-lab-shot 只支持 --shot；交互窗口请使用 graphics-lab-legacy");
    std::process::exit(2);
}
