//! audio-transcriber — transcribe WAV audio with Whisper (CUDA) into
//! TXT + SRT + VTT artifacts, exposed through a CLI or a dark-theme web UI.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

mod config;
mod jobs;
mod subtitles;
mod transcribe;
mod web;

/// Transcribe WAV audio with Whisper and produce transcription.txt,
/// subtitles.srt and subtitles.vtt.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// WAV file to transcribe (one-shot mode). Omit to start the web server.
    #[arg(long, value_name = "FILE")]
    input: Option<PathBuf>,

    /// Whisper model name or path. Highest precedence: overrides the
    /// WHISPER_MODEL environment variable and config.toml.
    #[arg(long, value_name = "NAME")]
    model: Option<String>,
}

fn main() -> ExitCode {
    // Structured logging; verbosity controlled via RUST_LOG.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    // TODO(T03/T05/T06): route --input to one-shot transcription and the
    // absence of --input to the axum web server.
    let mut cfg = match config::Config::load() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("error: {err:#}");
            return ExitCode::FAILURE;
        }
    };

    // CLI --model wins over env vars and config.toml.
    if let Some(model) = cli.model {
        cfg.model = model;
    }

    println!("model:      {}", cfg.model);
    println!("port:       {}", cfg.port);
    println!("output_dir: {}", cfg.output_dir.display());
    match &cli.input {
        Some(path) => println!("input:      {}", path.display()),
        None => println!("input:      (none — would start the web server)"),
    }

    ExitCode::SUCCESS
}
