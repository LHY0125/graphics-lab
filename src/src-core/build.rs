//! 将 Windows 图标资源链接进可执行文件。
//!
//! 本项目使用 `x86_64-pc-windows-gnu` 工具链，资源脚本由 MinGW 的
//! `windres` 编译成 COFF 对象，再交给 rustc 的链接器。只在 Windows
//! 目标上执行，避免其他平台构建时依赖 windres。

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=../../assets/graphics_lab.rc");
    println!("cargo:rerun-if-changed=../../assets/graphics_lab.ico");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("缺少 OUT_DIR"));
    let object = out_dir.join("graphics_lab_icon.o");
    // MinGW 的 windres 无法打开含中文的绝对输出路径；相对工程根目录的
    // `target/...` 路径是纯 ASCII，可以让 windres 正常写出。
    let cwd = env::current_dir().expect("无法读取当前目录");
    let compiler_object = object
        .strip_prefix(&cwd)
        .map(PathBuf::from)
        .unwrap_or_else(|_| object.clone());
    let target = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "pe-x86-64",
        Ok("aarch64") => "pe-aarch64-little",
        _ => "pe-i386",
    };
    let compiler = env::var("WINDRES").unwrap_or_else(|_| "windres".to_string());
    let status = Command::new(&compiler)
        .args([
            "--input=../../assets/graphics_lab.rc",
            "--output-format=coff",
            &format!("--target={target}"),
            &format!("--output={}", compiler_object.display()),
            "--include-dir=../../assets",
        ])
        .status()
        .unwrap_or_else(|error| panic!("无法执行 {compiler}: {error}"));
    assert!(status.success(), "windres 编译图标资源失败");
    // OUT_DIR 已是绝对路径；不要 canonicalize，Windows 上它会生成 `\\?\` 前缀，
    // MinGW ld 会把该前缀误判为相对路径而找不到图标对象。
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
