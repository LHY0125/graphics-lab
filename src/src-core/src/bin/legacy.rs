#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! 旧 `minifb` 交互窗口入口。
//!
//! 只有启用 `legacy-minifb` feature 时才编译；核心库本身不依赖
//! `minifb`。Phase 5 迁移完成后删除本 bin、旧 `ui` 与 feature。

use graphics_lab_core::ui::app::App;
use minifb::{Key, Window, WindowOptions};
use std::path::Path;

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

fn enable_dpi_awareness() {
    #[cfg(windows)]
    unsafe {
        SetProcessDPIAware();
    }
}

#[cfg(windows)]
fn set_window_icon(window: &Window) {
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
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

fn main() {
    enable_dpi_awareness();
    let mut app = App::new();
    let (width, height) = (app.canvas().width, app.canvas().height);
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
    window.set_position(0, 0);
    set_window_icon(&window);
    window.set_target_fps(60);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let save_requested = app.update(&window);
        if let Err(error) = app.render_and_save(save_requested, Path::new(".")) {
            eprintln!("无法保存当前页: {error}");
        }
        window
            .update_with_buffer(&app.canvas().pixels, width, height)
            .expect("窗口缓冲区更新失败");
    }
}
