mod config;
mod match_times;
mod tm;
mod util;

use config::*;
use match_times::*;
use std::env;
use std::fs::{self, OpenOptions};
use tm::*;
use util::*;

#[tauri::command]
fn get_log_file() -> String {
    temp_file(".log")
}

#[tauri::command]
fn get_config_file() -> String {
    temp_file("_config.json")
}

#[tauri::command]
fn get_match_times_file() -> String {
    temp_file("_times.csv")
}

#[tauri::command]
async fn write_config_to_file(path: String, config: Config) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("failed to serialize config: {e}"))?;

    fs::write(&path, json).map_err(|e| format!("failed to write {path}: {e}"))
}

#[tauri::command]
async fn read_config_from_file(path: String) -> Result<Option<Config>, String> {
    let data = fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))?;

    // run() creates an empty config file at startup, so empty means "nothing saved yet"
    if data.trim().is_empty() {
        return Ok(None);
    }

    serde_json::from_str(&data).map_err(|e| format!("invalid config in {path}: {e}"))
}

#[tauri::command]
async fn write_match_time_record(path: String, record: MatchTimeRecord) -> Result<(), String> {
    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|e| format!("failed to open {path}: {e}"))?;

    // has_headers(false): run() already wrote the header, and we're appending
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(file);

    writer
        .serialize(&record)
        .map_err(|e| format!("failed to write {path}: {e}"))?;

    writer
        .flush()
        .map_err(|e| format!("failed to flush {path}: {e}"))
}

#[tauri::command]
fn fetch_tm_auth_options() -> TmAuthOptions {
    TmAuthOptions {
        client_id: VEX_TM_CLIENT_ID,
        client_secret: VEX_TM_CLIENT_SECRET,
        expiration_date: VEX_TM_EXPIRATION_DATE,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    ensure_file(&get_config_file()).expect("error while trying to create config file");
    ensure_csv_with_header(&get_match_times_file(), MATCH_TIMES_HEADER)
        .expect("error while trying to create match times file");

    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_websocket::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Stdout,
                ))
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::Folder {
                        path: env::temp_dir(),
                        file_name: Some(base_name()),
                    },
                ))
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_log_file,
            get_config_file,
            get_match_times_file,
            write_config_to_file,
            read_config_from_file,
            write_match_time_record,
            fetch_tm_auth_options
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
