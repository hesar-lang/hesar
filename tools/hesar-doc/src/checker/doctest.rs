// tools/hesar-doc/src/checker/doctest.rs

use crate::doc_ir::DocItem;
use std::fs;
use std::process::Command;

/// Extracts all Hesar snippets and tests them by calling the compiler subprocess.
pub fn run_doctests(items: &[DocItem], compiler_manifest: &str) -> bool {
    let mut passed = true;
    println!("Starting Doctest Runner...");

    for item in items {
        if let Some(docs) = &item.docs_markdown {
            let snippets = extract_hesar_blocks(docs);
            
            for (i, snippet) in snippets.iter().enumerate() {
                // Create a unique name for this test
                let test_name = format!("{}_test_{}", item.id.replace("::", "_"), i);
                
                if !execute_subprocess_test(&test_name, snippet, compiler_manifest) {
                    passed = false;
                }
            }
        }
    }

    if passed {
        println!("✅ ALL DOCTESTS PASSED.");
    } else {
        println!("🚨 DOCTESTS FAILED: Broken code found in documentation!");
    }

    passed
}

/// A simple parser to extract code blocks from markdown text
fn extract_hesar_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut in_block = false;
    let mut current_block = String::new();

    for line in markdown.lines() {
        if line.starts_with("```hesar") {
            in_block = true;
            continue;
        }
        if in_block && line.starts_with("```") {
            in_block = false;
            blocks.push(current_block.clone());
            current_block.clear();
            continue;
        }
        if in_block {
            current_block.push_str(line);
            current_block.push('\n');
        }
    }
    blocks
}

/// The Manager calls the Worker (Subprocess)
fn execute_subprocess_test(name: &str, code: &str, compiler_manifest: &str) -> bool {
    // 1. File I/O: Write the snippet to a temporary file
    let temp_file = format!("/tmp/{}.hr", name);
    if fs::write(&temp_file, code).is_err() {
        println!("❌ Failed to create temp file for {}", name);
        return false;
    }

    // 2. Subprocess: Call Cargo to run our Hesar compiler on the temp file!
    // This is equivalent to running: cargo run --manifest-path ... -- build /tmp/file.hr
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            compiler_manifest,
            "--",
            "build",
            &temp_file,
        ])
        .status();

    // 3. Check if the compiler crashed or succeeded
    match status {
        Ok(exit_status) if exit_status.success() => {
            println!("  ✅ {} ... ok", name);
            true
        }
        _ => {
            println!("  ❌ {} ... FAILED TO COMPILE", name);
            false
        }
    }
}
