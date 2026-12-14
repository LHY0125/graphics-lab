//! CPU 图形学核心：几何、模型、渲染、场景与应用状态。
//!
//! Vue/Tauri 只负责界面与像素显示；所有算法和状态都在本库。
//! 旧 `minifb` 窗口与 Rust 位图 UI 已在 Phase 5 删除。

pub mod app;
pub mod config;
pub mod core;
pub mod geometry;
pub mod model;
pub mod render;
pub mod scene;
