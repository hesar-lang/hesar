mod items;
mod uses;

use super::rustdoc::RustdocData;
use super::spans::{collect_rs_files, compute_line_starts, module_from_rel};
use crate::doc_ir::DocItem;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

pub(super) struct PendingFnBody {
    pub item_idx: usize,
    pub file_idx: usize,
    pub body_abs_start: usize,
    pub module_path: String,
    pub owner_type: Option<String>,
    pub block: syn::Block,
    pub param_types: HashSet<String>,
}

pub(super) struct ParsedFileData {
    pub src_text: String,
    pub line_starts: Vec<usize>,
    pub uses: HashMap<String, String>,
    pub glob_prefixes: Vec<String>,
}

pub(super) struct ExtractCtx<'a> {
    pub rd: &'a RustdocData,
    pub file_idx: usize,
    pub src: &'a str,
    pub line_starts: &'a [usize],
    pub file_keys: [&'a str; 2],
    pub module_path: &'a str,
}

pub(super) fn extract_sources(
    crate_dir: &Path,
    pkg_name: &str,
    rd: &RustdocData,
) -> Result<(Vec<DocItem>, Vec<ParsedFileData>, Vec<PendingFnBody>), String> {
    let mut rs_files = Vec::new();
    collect_rs_files(&crate_dir.join("src"), &mut rs_files)?;
    rs_files.sort();

    let (mut doc_items, mut files, mut pending) = (Vec::new(), Vec::new(), Vec::new());
    for rs_path in rs_files {
        let src_text = fs::read_to_string(&rs_path).map_err(|e| format!("failed to read {}: {e}", rs_path.display()))?;
        let parsed = syn::parse_file(&src_text).map_err(|e| format!("syn parse error in {}: {e}", rs_path.display()))?;
        let rel = rs_path.strip_prefix(crate_dir).unwrap_or(&rs_path).to_string_lossy().replace('\\', "/");
        let pkg_rel = format!("{pkg_name}/{rel}");
        let module_path = module_from_rel(pkg_name, &rel);
        let line_starts = compute_line_starts(&src_text);
        let (file_uses, glob_prefixes) = uses::collect_file_uses(&parsed.items, pkg_name, &module_path);

        let file_idx = files.len();
        files.push(ParsedFileData { src_text, line_starts, uses: file_uses, glob_prefixes });
        let ctx = ExtractCtx {
            rd, file_idx, src: &files[file_idx].src_text, line_starts: &files[file_idx].line_starts,
            file_keys: [&pkg_rel, &rel], module_path: &module_path,
        };
        items::extract_file_items(&parsed.items, &ctx, &mut doc_items, &mut pending);
    }
    Ok((doc_items, files, pending))
}
