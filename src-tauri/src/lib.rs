//! System Activity Tracker - Tauri Application
//!
//! A beautiful GUI for viewing system metrics collected by the daemon.

mod commands;
mod db;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::get_current_metrics,
            commands::get_realtime_metrics,
            commands::get_latest_system_metrics,
            commands::get_top_processes,
            commands::get_app_usage,
            commands::get_power_stats,
            commands::get_sessions,
            commands::get_process_history,
            commands::export_to_csv,
            commands::get_database_stats,
            commands::is_daemon_running,
            commands::get_daemon_status,
            commands::get_processes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
