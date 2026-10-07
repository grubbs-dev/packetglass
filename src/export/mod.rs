pub mod csv;
pub mod json;
use crate::state::Observations;
use chrono::Utc;
use std::{
    fs::OpenOptions,
    path::{Path, PathBuf},
};
use thiserror::Error;
#[derive(Clone, Copy)]
pub enum Format {
    Json,
    Csv,
}
#[derive(Debug, Error)]
pub enum ExportError {
    #[error("export exists: {0}")]
    Exists(PathBuf),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] ::csv::Error),
}
pub fn write(dir: &Path, format: Format, data: &Observations) -> Result<PathBuf, ExportError> {
    let ext = match format {
        Format::Json => "json",
        Format::Csv => "csv",
    };
    let name = format!(
        "packetglass-export-{}.{}",
        Utc::now().format("%Y%m%dT%H%M%SZ"),
        ext
    );
    let path = dir.join(name);
    if path.exists() {
        return Err(ExportError::Exists(path));
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    match format {
        Format::Json => json::write(file, data)?,
        Format::Csv => csv::write(file, data)?,
    };
    Ok(path)
}
