use std::path::Path;

use graphics_lab_core::scene;
use graphics_lab_core::ui::app::App;

const PAGES: [(&str, usize); 7] = [
    ("primitives", 0),
    ("transforms", 1),
    ("clipping", 2),
    ("model", 3),
    ("lighting", 4),
    ("textures", 5),
    ("raytrace", 6),
];

/// Phase 2 默认：输出七页视口 PPM（1005×726，光追 1005×717）。
fn shoot_viewport(app: &mut App) {
    for (name, mode) in PAGES {
        let canvas = scene::render_viewport(app, mode);
        canvas
            .save_ppm(Path::new(&format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

/// 诊断模式：保留旧完整页（1440×960）用于对照面板和页眉页脚。
fn shoot_full(app: &mut App) {
    for (name, mode) in PAGES {
        app.set_mode(mode);
        app.render();
        app.save_ppm(Path::new(&format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|arg| arg == "--shot" || arg == "--full") {
        eprintln!("用法: graphics-lab-shot --shot [--full]");
        eprintln!("  默认输出视口 PPM；--full 输出旧完整页 PPM");
        std::process::exit(2);
    }

    let mut app = App::new();
    if args.iter().any(|arg| arg == "--full") {
        shoot_full(&mut app);
    } else {
        shoot_viewport(&mut app);
    }
}
