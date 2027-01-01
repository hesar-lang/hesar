use super::super::spans::normalize_rel_path;
use super::RustdocData;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub(super) fn locate_json(crate_dir: &Path, pkg_name: &str) -> Result<PathBuf, String> {
    let file_name = format!("{}.json", pkg_name.replace('-', "_"));
    for base in [crate_dir.parent().map(|p| p.join("target/doc")), Some(crate_dir.join("target/doc"))].into_iter().flatten() {
        let p = base.join(&file_name);
        if p.exists() {
            return Ok(p);
        }
    }
    Err(format!("could not locate generated rustdoc JSON ({file_name})"))
}

pub(super) fn build_internal_paths(root: &Value) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(paths) = root["paths"].as_object() {
        for (id, entry) in paths {
            if entry["crate_id"].as_u64() == Some(0) {
                if let Some(parts) = entry["path"].as_array() {
                    let joined: Vec<&str> = parts.iter().filter_map(|p| p.as_str()).collect();
                    if !joined.is_empty() {
                        map.insert(id.clone(), joined.join("::"));
                    }
                }
            }
        }
    }
    map
}

pub(super) fn group_items_by_file(root: &Value) -> HashMap<String, Vec<Value>> {
    let mut by_file: HashMap<String, Vec<Value>> = HashMap::new();
    if let Some(index) = root["index"].as_object() {
        for item in index.values() {
            if item["crate_id"].as_u64() == Some(0) {
                if let Some(file) = item["span"]["filename"].as_str() {
                    by_file.entry(normalize_rel_path(file)).or_default().push(item.clone());
                }
            }
        }
    }
    by_file
}

pub(super) fn find_match<'a>(rd: &'a RustdocData, file_keys: &[&str], name: &str, start: usize, end: usize) -> Option<&'a Value> {
    let items = file_keys.iter().find_map(|k| rd.by_file.get(*k))?;
    items.iter().find(|v| {
        let line = v["span"]["begin"][0].as_u64().unwrap_or(0) as usize;
        v["name"].as_str() == Some(name) && line >= start && line <= end
    })
}
