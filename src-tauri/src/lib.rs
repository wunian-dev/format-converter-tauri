//! 全能格式转换工具 · Tauri 入口：注册命令与共享状态

mod commands;
mod engine;
mod job;
mod model;

use job::JobRegistry;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(JobRegistry::new())
        .invoke_handler(tauri::generate_handler![
            commands::probe_environment,
            commands::inspect_files,
            commands::start_job,
            commands::cancel_job,
            commands::load_settings,
            commands::save_settings,
            commands::open_path,
            commands::reveal_path,
            commands::app_info,
            commands::open_external,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
