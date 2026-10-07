mod app;
mod capture;
mod config;
mod export;
mod model;
mod state;
mod ui;

use std::{path::PathBuf, time::Duration};

use app::App;
use clap::{Parser, ValueEnum};
use config::Config;
use thiserror::Error;

#[derive(Debug, Parser)]
#[command(
    name = "packetglass",
    version,
    about = "Live local network observability"
)]
struct Cli {
    /// Interface to select at startup
    #[arg(short, long)]
    interface: Option<String>,
    /// Refresh interval in milliseconds (100-10000)
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u64).range(100..=10000))]
    refresh_ms: u64,
    /// Export a one-shot snapshot and exit
    #[arg(long)]
    export: Option<ExportFormat>,
    /// Directory for one-shot or interactive exports
    #[arg(long, default_value = ".")]
    export_dir: PathBuf,
    /// Do not attempt enhanced packet capture capability detection
    #[arg(long)]
    no_capture: bool,
}

#[derive(Clone, Debug, ValueEnum)]
enum ExportFormat {
    Json,
    Csv,
}

#[derive(Debug, Error)]
enum MainError {
    #[error("{0}")]
    App(#[from] app::AppError),
    #[error("{0}")]
    Export(#[from] export::ExportError),
}

fn main() -> Result<(), MainError> {
    let cli = Cli::parse();
    let config = Config::load().unwrap_or_default();
    let refresh = Duration::from_millis(cli.refresh_ms);
    let mut app = App::new(
        cli.interface.or(config.interface),
        refresh,
        cli.no_capture,
        cli.export_dir,
    );
    if let Some(format) = cli.export {
        app.collect_once()?;
        let path = app.export(match format {
            ExportFormat::Json => export::Format::Json,
            ExportFormat::Csv => export::Format::Csv,
        })?;
        println!("Exported snapshot to {}", path.display());
        return Ok(());
    }
    Ok(app.run()?)
}
