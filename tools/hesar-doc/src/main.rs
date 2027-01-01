mod doc_ir;
mod extractor;
mod cli;

use clap::Parser;
use cli::*;

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Extract { manifest, out } => {
            if let Err(err) = extractor::run_extract(&manifest, &out) {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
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
