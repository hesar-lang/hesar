mod checker;
mod cli;
mod doc_ir;
mod extractor;
mod renderer;

use clap::Parser;
use cli::{Cli, Commands};
use std::path::Path;

fn run_check(ir: &Path, compiler_manifest: &Path) -> Result<bool, String> {
    let raw = std::fs::read_to_string(ir)
        .map_err(|e| format!("failed to read {}: {e}", ir.display()))?;
    // Adjust `DocIr` if your root struct in doc_ir/mod.rs has a different name
    let doc_ir: doc_ir::DocIr = serde_json::from_str(&raw)
        .map_err(|e| format!("failed to parse {}: {e}", ir.display()))?;
    let compiler = compiler_manifest.to_string_lossy();
    Ok(checker::run_all_checks(&doc_ir.items, &compiler))
}

fn die(err: impl std::fmt::Display) -> ! {
    eprintln!("error: {err}");
    std::process::exit(1);
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Extract { manifest, out } => {
            if let Err(err) = extractor::run_extract(&manifest, &out) {
                die(err);
            }
        }
        Commands::Check { ir, docs: _, compiler_manifest } => {
            match run_check(&ir, &compiler_manifest) {
                Ok(true) => {}
                Ok(false) => std::process::exit(1),
                Err(err) => die(err),
            }
        }
        Commands::Build { ir, docs, out } => {
            if let Err(err) = renderer::run_build(&ir, &docs, &out) {
                die(err); // fixed: previously didn't exit(1)!
            }
        }
        Commands::Serve { dir, port } => {
            if let Err(err) = renderer::serve::run_serve(&dir, port) {
                die(err);
            }
        }
        Commands::All { manifest, ir, docs, out, no_check } => {
            if let Err(err) = extractor::run_extract(&manifest, &ir) {
                die(err);
            }
            if !no_check {
                match run_check(&ir, &manifest) {
                    Ok(true) => {}
                    Ok(false) => std::process::exit(1),
                    Err(err) => die(err),
                }
            }
            if let Err(err) = renderer::run_build(&ir, &docs, &out) {
                die(err);
            }
        }
    }
}
