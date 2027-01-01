pub mod assets;
pub mod backlinks;
pub mod highlight;
pub mod html;
pub mod markdown;
pub mod pages;
pub mod serve;
pub mod syntax;
pub mod tree;

use crate::doc_ir::DocIr;
use std::fs;
use std::path::{Path, PathBuf};

pub fn run_build(ir_path: &Path, docs_dir: &Path, out_dir: &Path) -> Result<(), String> {
    let raw_ir = fs::read_to_string(ir_path)
        .map_err(|e| format!("failed to read {}: {e}", ir_path.display()))?;
    let ir: DocIr = serde_json::from_str(&raw_ir)
        .map_err(|e| format!("failed to parse Doc-IR json: {e}"))?;

    let mut guides = Vec::new();
    if docs_dir.exists() {
        let mut md_files = Vec::new();
        collect_md(docs_dir, &mut md_files)?;
        md_files.sort();
        for p in md_files {
            let rel = p.strip_prefix(docs_dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let name = rel.strip_suffix(".md").unwrap_or(&rel).to_string();
            let text = fs::read_to_string(&p)
                .map_err(|e| format!("failed reading {}: {e}", p.display()))?;
            guides.push((name, text));
        }
    }

    fs::create_dir_all(out_dir).map_err(|e| format!("failed creating {}: {e}", out_dir.display()))?;
    assets::write_assets(out_dir)?;

    let index = backlinks::SiteIndex::build(&ir, &guides);
    pages::write_all_pages(out_dir, &index, &guides)?;

    println!(
        "Built {} item pages, {} module pages, {} guides -> {}",
        ir.items.len(),
        index.modules.len(),
        guides.len(),
        out_dir.display()
    );
    Ok(())
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let p = entry.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            collect_md(&p, out)?;
        } else if p.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(p);
        }
    }
    Ok(())
}
