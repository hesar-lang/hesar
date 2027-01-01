mod ast_extract;
mod call_resolver;
mod rustdoc;
mod spans;

use crate::doc_ir::{DocIr, ProjectInfo};
use std::fs;
use std::path::Path;

pub fn run_extract(manifest: &Path, out: &Path) -> Result<(), String> {
    let manifest_abs = fs::canonicalize(manifest)
        .map_err(|e| format!("failed to resolve manifest {}: {e}", manifest.display()))?;
    let crate_dir = manifest_abs.parent().ok_or("manifest has no parent directory")?;
    let cargo_toml = fs::read_to_string(&manifest_abs)
        .map_err(|e| format!("failed to read {}: {e}", manifest_abs.display()))?;
    let pkg_name = rustdoc::parse_package_name(&cargo_toml)
        .ok_or("could not find [package] name in manifest")?;

    let rd = rustdoc::run_and_load(&manifest_abs, crate_dir, &pkg_name)?;
    let (mut items, files, pending) = ast_extract::extract_sources(crate_dir, &pkg_name, &rd)?;
    let total_calls = call_resolver::resolve_all_calls(&pkg_name, &mut items, &files, pending);

    let doc_ir = DocIr {
        schema_version: "1.2".to_string(),
        project: ProjectInfo { name: "hesar".to_string(), stage: "stage0-rust".to_string(), commit: spans::git_short_commit() },
        items,
    };
    write_doc_ir(out, &doc_ir)?;
    println!("Extracted {} items and {} internal call citations -> {}", doc_ir.items.len(), total_calls, out.display());
    Ok(())
}

fn write_doc_ir(out: &Path, doc_ir: &DocIr) -> Result<(), String> {
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create output dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(doc_ir).map_err(|e| format!("serialize failed: {e}"))?;
    fs::write(out, json).map_err(|e| format!("failed to write {}: {e}", out.display()))
}
