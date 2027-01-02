// tools/hesar-doc/src/checker/mod.rs

pub mod audit;
pub mod doctest;

use crate::doc_ir::DocItem;

/// The master switch for Track C. 
/// Piyush's CLI will call this single function when `hesar-doc check` is run.
pub fn run_all_checks(items: &[DocItem], compiler_manifest: &str) -> bool {
    println!("=== 🛡️ HESAR DOC GATEKEEPER 🛡️ ===");
    
    // 1. Run the Structural Audit (Public docs exist? Links working?)
    let audit_passed = audit::run_structural_audit(items);
    
    // 2. Run the Doctests (Code blocks compile?)
    let doctests_passed = doctest::run_doctests(items, compiler_manifest);
    
    println!("=====================================");

    // The entire check only passes if BOTH the audit and the doctests pass!
    audit_passed && doctests_passed
}
