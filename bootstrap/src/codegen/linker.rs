use std::fs;
use std::process::Command;

pub fn write_and_link(obj_bytes: &[u8], obj_path: &str, bin_path: &str) -> Result<(), String> {
    fs::write(obj_path, obj_bytes).map_err(|e| format!("failed to write {obj_path}: {e}"))?;

    let status = Command::new("cc")
        .args([obj_path, "-o", bin_path])
        .status()
        .map_err(|e| format!("failed to run cc linker: {e}"))?;

    if !status.success() {
        return Err(format!("linker exited with status: {status}"));
    }
    Ok(())
}
