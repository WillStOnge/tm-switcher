use std::env;
use chrono::prelude::*;
use chrono::{Local, DateTime};
use std::sync::LazyLock;
use std::fs::File;

struct Config {

}

static DATE: LazyLock<DateTime<Local>> = LazyLock::new(|| Local::now());

#[tauri::command]
fn get_log_file() -> String {
    format!("{}/tm_switcher_{}.log", env::temp_dir().display(), DATE.date_naive().format("%Y-%m-%d").to_string())
}

#[tauri::command]
fn get_config_file() -> String {
    format!("{}/tm_switcher_{}_config.json", env::temp_dir().display(), DATE.date_naive().format("%Y-%m-%d").to_string())
}

#[tauri::command]
fn get_match_times_file() -> String {
    format!("{}/tm_switcher_{}_times.csv", env::temp_dir().display(), DATE.date_naive().format("%Y-%m-%d").to_string())
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
async fn connect_to_vex_tm(address: &str, api_key: &str) -> Result<u8, ()> {
    Ok(0)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    File::create(get_config_file());
    File::create(get_match_times_file());

    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ))
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Folder {
                        path: env::temp_dir(),
                        file_name: format!("tm_switcher_{}", DATE.date_naive().format("%Y-%m-%d").to_string()).into(),
                    },
                ))
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_log_file, get_config_file, get_match_times_file, connect_to_vex_tm])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
