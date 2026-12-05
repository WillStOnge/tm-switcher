use chrono::{DateTime, Local};
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::LazyLock;

// Fixed at first use, so one session = one set of files, even past midnight
static DATE: LazyLock<DateTime<Local>> = LazyLock::new(Local::now);

pub fn base_name() -> String {
    format!("tm_switcher_{}", DATE.format("%Y-%m-%d"))
}

pub fn temp_file(suffix: &str) -> String {
    env::temp_dir()
        .join(format!("{}{}", base_name(), suffix))
        .to_string_lossy()
        .into_owned()
}

/// Creates the file if it doesn't exist. If it's new or empty, writes the header row.
/// Existing contents are never touched, so restarting mid-event keeps your records.
pub fn ensure_csv_with_header(path: &str, header: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;

    if file.metadata()?.len() == 0 {
        writeln!(file, "{header}")?;
    }

    Ok(())
}

/// Creates the file if it doesn't exist, without touching existing contents.
pub fn ensure_file(path: &str) -> std::io::Result<()> {
    OpenOptions::new().create(true).append(true).open(path)?;
    Ok(())
}
