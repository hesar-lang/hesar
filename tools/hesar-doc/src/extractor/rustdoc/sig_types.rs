use crate::doc_ir::TypeRef;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

pub(super) fn extract_sig_type_refs(item: &Value, internal_paths: &HashMap<String, String>, signature: &str) -> Vec<TypeRef> {
    let mut targets = BTreeMap::new();
    if let Some(sig) = item["inner"]["function"]["sig"].as_object() {
        if let Some(inputs) = sig.get("inputs").and_then(|v| v.as_array()) {
            for pair in inputs {
                if let Some(ty) = pair.get(1) {
                    walk_json_types(ty, internal_paths, &mut targets);
                }
            }
        }
        if let Some(out_ty) = sig.get("output") {
            walk_json_types(out_ty, internal_paths, &mut targets);
        }
    }
    locate_types_in_signature(signature, &targets)
}

fn walk_json_types(val: &Value, internal_paths: &HashMap<String, String>, out: &mut BTreeMap<String, String>) {
    match val {
        Value::Object(obj) => {
            if let Some(rp) = obj.get("resolved_path").and_then(|v| v.as_object()) {
                if let Some(id) = rp.get("id").and_then(|v| v.as_u64()).map(|n| n.to_string()) {
                    if let Some(target) = internal_paths.get(&id) {
                        if let Some(short) = target.rsplit("::").next() {
                            out.insert(short.to_string(), target.clone());
                        }
                    }
                }
                if let Some(args) = rp.get("args") {
                    walk_json_types(args, internal_paths, out);
                }
            } else {
                for v in obj.values() {
                    walk_json_types(v, internal_paths, out);
                }
            }
        }
        Value::Array(arr) => arr.iter().for_each(|v| walk_json_types(v, internal_paths, out)),
        _ => {}
    }
}

fn locate_types_in_signature(signature: &str, targets: &BTreeMap<String, String>) -> Vec<TypeRef> {
    let search_from = signature.find('(').unwrap_or(0);
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';

    for (name, target_id) in targets {
        let mut idx = search_from;
        while let Some(rel) = signature[idx..].find(name.as_str()) {
            let (start, end) = (idx + rel, idx + rel + name.len());
            let left_ok = start == 0 || !is_ident(signature.as_bytes()[start - 1]);
            let right_ok = end == signature.len() || !is_ident(signature.as_bytes()[end]);
            if left_ok && right_ok && seen.insert((start, end)) {
                found.push(TypeRef { name: name.clone(), target_id: target_id.clone(), byte_start: start, byte_end: end });
            }
            idx = end;
        }
    }
    found.sort_by_key(|t| t.byte_start);
    found
}
