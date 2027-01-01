mod doc_ir;
mod extractor;
mod cli;
mod renderer;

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
            if let Err(err) = renderer::run_build(&ir, &docs, &out) {
                eprintln!("error: {err}");
            }
        }
        Commands::Serve { dir, port } => {
            if let Err(err) = renderer::serve::run_serve(&dir, port) {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
    }
}
