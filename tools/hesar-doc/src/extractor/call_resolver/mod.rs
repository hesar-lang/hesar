mod visitor;

use super::ast_extract::{ParsedFileData, PendingFnBody};
use crate::doc_ir::{CallKind, CallRef, DocItem, ItemKind};
use std::collections::{HashMap, HashSet};
use syn::visit::Visit;
use visitor::CallVisitor;

pub(super) fn resolve_all_calls(
    pkg_name: &str,
    doc_items: &mut [DocItem],
    parsed_files: &[ParsedFileData],
    pending_bodies: Vec<PendingFnBody>,
) -> usize {
    let (known_fn_ids, fn_ids_by_tail) = build_fn_index(doc_items);
    let mut total = 0;

    for pending in pending_bodies {
        let fdata = &parsed_files[pending.file_idx];
        let mut v = CallVisitor {
            pkg_name,
            module_path: &pending.module_path,
            owner_type: pending.owner_type.as_deref(),
            src: &fdata.src_text,
            line_starts: &fdata.line_starts,
            body_abs_start: pending.body_abs_start,
            uses: &fdata.uses,
            glob_prefixes: &fdata.glob_prefixes,
            known_fn_ids: &known_fn_ids,
            fn_ids_by_tail: &fn_ids_by_tail,
            param_types: &pending.param_types,
            raw_calls: Vec::new(),
        };
        v.visit_block(&pending.block);
        let calls = number_citations(v.raw_calls);
        total += calls.len();
        doc_items[pending.item_idx].calls = calls;
    }
    total
}

fn build_fn_index(items: &[DocItem]) -> (HashSet<String>, HashMap<String, Vec<String>>) {
    let (mut known, mut by_tail) = (HashSet::new(), HashMap::new());
    for item in items.iter().filter(|i| i.kind == ItemKind::Function) {
        known.insert(item.id.clone());
        if let Some(tail) = item.id.rsplit("::").next() {
            by_tail.entry(tail.to_string()).or_insert_with(Vec::new).push(item.id.clone());
        }
    }
    (known, by_tail)
}

fn number_citations(mut raw: Vec<(usize, usize, String)>) -> Vec<CallRef> {
    raw.sort_by_key(|(s, _, _)| *s);
    let (mut seen, mut next_idx, mut out) = (HashMap::new(), 1usize, Vec::new());
    for (byte_start, byte_end, target_id) in raw {
        let citation_index = *seen.entry(target_id.clone()).or_insert_with(|| {
            let idx = next_idx;
            next_idx += 1;
            idx
        });
        out.push(CallRef { target_id, kind: CallKind::Internal, byte_start, byte_end, citation_index });
    }
    out
}
