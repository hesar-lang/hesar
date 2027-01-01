use proc_macro2::LineColumn;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn compute_line_starts(src: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, b) in src.bytes().enumerate() {
        if b == b'\n' {
            starts.push(i + 1);
        }
    }
    starts
}

pub(super) fn line_col_to_byte(src: &str, line_starts: &[usize], lc: LineColumn) -> usize {
    let line_idx = lc.line.saturating_sub(1).min(line_starts.len().saturating_sub(1));
    let base = line_starts[line_idx];
    let rest = &src[base..];
    let char_offset = rest
        .char_indices()
        .nth(lc.column)
        .map(|(i, _)| i)
        .unwrap_or(rest.len());
    (base + char_offset).min(src.len())
}

pub(super) fn slice_span(src: &str, line_starts: &[usize], start: LineColumn, end: LineColumn) -> String {
    let s = line_col_to_byte(src, line_starts, start);
    let e = line_col_to_byte(src, line_starts, end);
    if s <= e { src[s..e].to_string() } else { String::new() }
}

pub(super) fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn normalize_rel_path(p: &str) -> String {
    p.replace('\\', "/").trim_start_matches("./").to_string()
}

pub(super) fn module_from_rel(pkg_name: &str, rel_from_crate: &str) -> String {
    let stripped = rel_from_crate
        .strip_prefix("src/")
        .unwrap_or(rel_from_crate)
        .strip_suffix(".rs")
        .unwrap_or(rel_from_crate);
    if stripped == "main" || stripped == "lib" {
        return pkg_name.to_string();
    }
    let parts: Vec<&str> = stripped.split('/').filter(|s| *s != "mod").collect();
    if parts.is_empty() { pkg_name.to_string() } else { format!("{pkg_name}::{}", parts.join("::")) }
}

pub(super) fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

pub(super) fn git_short_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dev".to_string())
}
