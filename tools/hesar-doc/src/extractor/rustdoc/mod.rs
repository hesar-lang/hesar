mod index;
mod sig_types;

use crate::doc_ir::{TypeRef, Visibility as DocVisibility};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub(super) struct RustdocData {
    pub internal_paths: HashMap<String, String>,
    pub by_file: HashMap<String, Vec<Value>>,
}

pub(super) fn parse_package_name(cargo_toml: &str) -> Option<String> {
    let mut in_pkg = false;
    for line in cargo_toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_pkg = t == "[package]";
        } else if in_pkg && t.starts_with("name") {
            if let Some((_, rhs)) = t.split_once('=') {
                return Some(rhs.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

pub(super) fn run_and_load(manifest_abs: &Path, crate_dir: &Path, pkg_name: &str) -> Result<RustdocData, String> {
    let ok = Command::new("cargo").args(["+nightly", "--version"]).output().is_ok_and(|o| o.status.success());
    if !ok {
        return Err("Stage-0 extraction requires nightly.\nRun: rustup toolchain install nightly".to_string());
    }
    println!("Running nightly rustdoc JSON on `{pkg_name}`...");
    let status = Command::new("cargo")
        .args([
            "+nightly", "rustdoc", "--manifest-path", manifest_abs.to_str().unwrap(),
            "--", "--document-private-items", "-Z", "unstable-options", "--output-format", "json",
        ])
        .status()
        .map_err(|e| format!("failed to invoke cargo +nightly rustdoc: {e}"))?;
    if !status.success() {
        return Err("cargo +nightly rustdoc failed".to_string());
    }

    let json_path = index::locate_json(crate_dir, pkg_name)?;
    let raw = fs::read_to_string(&json_path).map_err(|e| format!("failed to read {}: {e}", json_path.display()))?;
    let root: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid rustdoc json: {e}"))?;
    Ok(RustdocData {
        internal_paths: index::build_internal_paths(&root),
        by_file: index::group_items_by_file(&root),
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_metadata(
    rd: &RustdocData,
    file_keys: &[&str],
    name: &str,
    start_line: usize,
    sig_end_line: usize,
    signature: &str,
    fallback_id: String,
    syn_vis: &syn::Visibility,
) -> (String, DocVisibility, Option<String>, Vec<TypeRef>) {
    let map_vis = |v: &syn::Visibility| match v {
        syn::Visibility::Inherited => DocVisibility::Priv,
        _ => DocVisibility::Public,
    };
    let Some(matched) = index::find_match(rd, file_keys, name, start_line, sig_end_line) else {
        return (fallback_id, map_vis(syn_vis), None, Vec::new());
    };
    let rd_id = matched["id"].as_u64().map(|n| n.to_string()).unwrap_or_default();
    let canonical = rd.internal_paths.get(&rd_id).cloned().unwrap_or(fallback_id);
    let vis = match matched["visibility"].as_str() {
        Some("public" | "restricted" | "crate") => DocVisibility::Public,
        _ => map_vis(syn_vis),
    };
    let docs = matched["docs"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let type_refs = sig_types::extract_sig_type_refs(matched, &rd.internal_paths, signature);
    (canonical, vis, docs, type_refs)
}
