mod doc_ir;
mod cli;

use clap::Parser;
use cli::*;

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Extract { manifest, out } => {
            println!("extract stub: {} -> {}", manifest.display(), out.display());
        }
        Commands::Check { ir, docs } => {
            println!("check stub: ir={}, docs={}", ir.display(), docs.display());
        }
        Commands::Build { ir, docs, out } => {
            println!(
                "build stub: ir={}, docs={} -> {}",
                ir.display(),
                docs.display(),
                out.display()
            );
        }
    }
}
