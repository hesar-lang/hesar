// tools/hesar-doc/src/checker/audit.rs

// We import both DocItem AND the Visibility enum from Piyush's contract
use crate::doc_ir::{DocItem, Visibility};

/// This function acts as the Health Inspector for our documentation rules.
/// It returns 'true' if the project passes the audit, and 'false' if it fails.
pub fn run_structural_audit(items: &[DocItem]) -> bool {
    let mut passed = true;

    println!("Starting Structural Audit...");

    for item in items {
        // RULE 1: If a function is public, it MUST have documentation!
        // We now use the strict Enum variant instead of a raw string!
        if item.visibility == Visibility::Public {
            // We check if docs_markdown is empty or None
            let has_docs = match &item.docs_markdown {
                Some(docs) => !docs.trim().is_empty(),
                None => false,
            };

            if !has_docs {
                println!(
                    "❌ AUDIT FAILED: Public item '{}' is missing documentation!",
                    item.id
                );
                passed = false;
            }
        }
        
        // RULE 2: (We will add broken link checking here later!)
    }

    if passed {
        println!("✅ AUDIT PASSED: All public items are documented.");
    } else {
        println!("🚨 AUDIT REJECTED: Please add missing documentation.");
    }

    passed
}
