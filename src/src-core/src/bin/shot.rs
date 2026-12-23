use std::path::Path;

use graphics_lab_core::app::App;
use graphics_lab_core::config::SHOT_PAGES;
use graphics_lab_core::scene;

/// 无窗口回归模式：输出八页视口 PPM，供算法回归与像素基线比较。
fn shoot(out_dir: &Path) {
    std::fs::create_dir_all(out_dir).expect("无法创建输出目录");
    let mut app = App::new();
    for (name, mode) in SHOT_PAGES {
        let canvas = scene::render_viewport(&mut app, mode);
        canvas
            .save_ppm(&out_dir.join(format!("graphics-lab-{name}.ppm")))
            .expect("PPM 输出失败");
    }
}

fn main() {
    let mut out_dir = Path::new(".").to_path_buf();
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|arg| arg == "--shot") {
        eprintln!("graphics-lab-shot 只支持 --shot [--out-dir <目录>]");
        std::process::exit(2);
    }
    if let Some(index) = args.iter().position(|arg| arg == "--out-dir") {
        let Some(value) = args.get(index + 1) else {
            eprintln!("--out-dir 缺少目录参数");
            std::process::exit(2);
        };
        out_dir = Path::new(value).to_path_buf();
    }
    shoot(&out_dir);
}
