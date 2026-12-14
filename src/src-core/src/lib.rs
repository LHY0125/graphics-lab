//! CPU 图形学核心：几何、模型、渲染与当前七页界面。
//!
//! `ui` 目前仍包含旧 Rust 位图界面；Tauri 迁移会在后续阶段把纯场景拆到
//! `scene` 并让 Vue 接管面板。库本身不依赖 `minifb`；窗口入口由
//! `legacy-minifb` feature 下的独立 bin 提供。

pub mod core;
pub mod geometry;
pub mod model;
pub mod render;
pub mod scene;
pub mod ui;
