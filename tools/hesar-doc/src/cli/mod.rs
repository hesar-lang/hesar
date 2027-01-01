use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "hesar-doc", about = "Hesar documentation toolchain (Stage-0)")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Extract Doc-IR JSON from a Rust compiler crate (Track A)
    Extract {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Verify boundary docs, citations, and hesar doctests (Track C)
    Check {
        #[arg(long)]
        ir: PathBuf,
        #[arg(long)]
        docs: PathBuf,
    },
    /// Build static HTML/CSS documentation site (Track B)
    Build {
        #[arg(long)]
        ir: PathBuf,
        #[arg(long)]
        docs: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    Serve {
        #[arg(long, default_value = "target/dist")]
        dir: PathBuf,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
}

