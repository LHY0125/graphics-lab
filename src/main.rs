#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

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

// Win32：DPI 感知、从 EXE 资源加载图标并发送到窗口标题栏/任务栏。
#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn LoadIconW(instance: *mut std::ffi::c_void, name: *const u16) -> *mut std::ffi::c_void;
    fn SendMessageW(
        window: *mut std::ffi::c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut std::ffi::c_void;
}

/// 让窗口按物理像素创建，避免 Windows 把 1440×960 缓冲再次放大。
fn enable_dpi_awareness() {
    #[cfg(windows)]
    unsafe {
        SetProcessDPIAware();
    }
}

/// 从 EXE 的图标资源设置窗口图标，标题栏与任务栏不再使用系统默认图标。
#[cfg(windows)]
fn set_window_icon(window: &Window) {
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    unsafe {
        // 资源脚本把图标编号为 1；null 句柄表示当前可执行文件。
        let module = GetModuleHandleW(std::ptr::null());
        // MAKEINTRESOURCE(1)：资源 ID 直接作为指针值传入，不能用普通空指针。
        let name = std::ptr::without_provenance::<u16>(1);
        let icon = LoadIconW(module, name);
        if icon.is_null() {
            return;
        }
        let handle = window.get_window_handle();
        SendMessageW(handle, WM_SETICON, ICON_SMALL, icon as isize);
        SendMessageW(handle, WM_SETICON, ICON_BIG, icon as isize);
    }
}

#[cfg(not(windows))]
fn set_window_icon(_window: &Window) {}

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

/// 完成本帧绘制后再保存，使页面编号、变换参数与写出的像素保持一致。
fn render_frame(app: &mut App, save_requested: bool, output_dir: &Path) -> std::io::Result<()> {
    app.render();
    if save_requested {
        let name = format!("graphics-lab-page{}.ppm", app.mode + 1);
        app.canvas.save_ppm(&output_dir.join(&name))?;
        println!("已保存 {name}");
    }
    Ok(())
}

/// 程序入口：无窗口的 `--shot` 出图模式，或创建窗口进入 60 FPS 交互循环。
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
    set_window_icon(&window);
    window.set_target_fps(60);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let save_requested = app.update(&window);
        if let Err(error) = render_frame(&mut app, save_requested, Path::new(".")) {
            eprintln!("无法保存当前页: {error}");
        }
        window
            .update_with_buffer(&app.canvas.pixels, width, height)
            .expect("窗口缓冲区更新失败");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SnapshotDir(PathBuf);

    impl SnapshotDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "graphics-lab-save-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for SnapshotDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn ppm_bytes(app: &App) -> Vec<u8> {
        let mut bytes =
            format!("P6\n{} {}\n255\n", app.canvas.width, app.canvas.height).into_bytes();
        for &pixel in &app.canvas.pixels {
            bytes.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]);
        }
        bytes
    }

    #[test]
    fn saving_after_page_switch_and_transform_uses_the_current_frame() {
        let dir = SnapshotDir::new();
        let mut app = App::new();
        render_frame(&mut app, false, &dir.0).unwrap();
        let previous_page = app.canvas.pixels.clone();

        app.mode = 1;
        app.shift = [20.0, -10.0];
        render_frame(&mut app, true, &dir.0).unwrap();
        let filename = dir.0.join("graphics-lab-page2.ppm");
        let first_save = fs::read(&filename).unwrap();
        assert_eq!(first_save, ppm_bytes(&app));
        assert_ne!(app.canvas.pixels, previous_page);
        assert!(!dir.0.join("graphics-lab-page1.ppm").exists());

        app.angle += 0.5;
        render_frame(&mut app, true, &dir.0).unwrap();
        let second_save = fs::read(&filename).unwrap();
        assert_eq!(second_save, ppm_bytes(&app));
        assert_ne!(first_save, second_save);

        render_frame(&mut app, true, &dir.0).unwrap();
        assert_eq!(fs::read(filename).unwrap(), second_save);
    }

    #[test]
    fn saving_failure_keeps_the_rendered_frame_and_allows_the_next_save() {
        let dir = SnapshotDir::new();
        let invalid_dir = dir.0.join("regular-file");
        fs::write(&invalid_dir, b"occupied").unwrap();
        let mut app = App::new();
        app.mode = 1;

        render_frame(&mut app, false, &invalid_dir).unwrap();
        let previous_frame = app.canvas.pixels.clone();
        app.shift[0] += 40.0;
        assert!(render_frame(&mut app, true, &invalid_dir).is_err());
        assert_ne!(app.canvas.pixels, previous_frame);
        render_frame(&mut app, true, &dir.0).unwrap();
        assert_eq!(
            fs::read(dir.0.join("graphics-lab-page2.ppm")).unwrap(),
            ppm_bytes(&app)
        );
    }
}
