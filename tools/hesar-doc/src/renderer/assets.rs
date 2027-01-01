use std::fs;
use std::path::Path;

const MINIMAL_DARK_CSS: &str = include_str!("../../assets/minimal-dark.css");
const LATEX_CSS: &str = include_str!("../../assets/latex.css");
const THEME_JS: &str = include_str!("../../assets/theme.js");

pub fn write_assets(out_dir: &Path) -> Result<(), String> {
    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|e| format!("failed to create assets dir: {e}"))?;
    fs::write(assets_dir.join("minimal-dark.css"), MINIMAL_DARK_CSS)
        .map_err(|e| format!("failed writing minimal-dark.css: {e}"))?;
    fs::write(assets_dir.join("latex.css"), LATEX_CSS)
        .map_err(|e| format!("failed writing latex.css: {e}"))?;
    fs::write(assets_dir.join("theme.js"), THEME_JS)
        .map_err(|e| format!("failed writing theme.js: {e}"))?;
    Ok(())
}
