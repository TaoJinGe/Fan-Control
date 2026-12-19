//! Fan-Control 库入口：硬件适配、安全状态机、设置、后台服务与界面模块。
//!
//! 可测试逻辑放在库中；`src/main.rs` 只负责进程级装配（单实例、CLI、eframe 启动）。

pub mod app;
pub mod brand;
pub mod cli;
pub mod fan_model;
pub mod hardware;
pub mod safety;
pub mod settings;
pub mod single_instance;
pub mod tray;
pub mod update;
pub mod worker;
