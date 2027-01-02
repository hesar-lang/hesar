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
        #[arg(long, default_value = "bootstrap/Cargo.toml")]
        manifest: PathBuf,
        #[arg(short, long, default_value = "target/doc-ir.json")]
        out: PathBuf,
    },
    /// Verify boundary docs, citations, and hesar doctests (Track C)
    Check {
        #[arg(long, default_value = "target/doc-ir.json")]
        ir: PathBuf,
        #[arg(long, default_value = "docs")]
        docs: PathBuf,
        #[arg(long, default_value = "bootstrap/Cargo.toml")]
        compiler_manifest: PathBuf,
    },
    /// Build static HTML/CSS documentation site (Track B)
    Build {
        #[arg(long, default_value = "target/doc-ir.json")]
        ir: PathBuf,
        #[arg(long, default_value = "docs")]
        docs: PathBuf,
        #[arg(short, long, default_value = "target/dist")]
        out: PathBuf,
    },
    /// Serve the built documentation site locally
    Serve {
        #[arg(long, default_value = "target/dist")]
        dir: PathBuf,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
    /// Run full pipeline: extract -> check -> build
    All {
        #[arg(long, default_value = "bootstrap/Cargo.toml")]
        manifest: PathBuf,
        #[arg(long, default_value = "target/doc-ir.json")]
        ir: PathBuf,
        #[arg(long, default_value = "docs")]
        docs: PathBuf,
        #[arg(short, long, default_value = "target/dist")]
        out: PathBuf,
        /// Skip Track C gate (handy while backfilling docs)
        #[arg(long)]
        no_check: bool,
    },
}
