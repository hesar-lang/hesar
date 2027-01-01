use crate::doc_ir::{CallRef, DocItem, TypeRef};
use crate::renderer::html::{esc, item_href};
use crate::renderer::syntax::{emit_slice, tokenize_rust};
use std::collections::HashMap;

pub fn render_signature(
    signature: &str,
    types_referenced: &[TypeRef],
    items_by_id: &HashMap<&str, &DocItem>,
    depth: usize,
) -> String {
    let needs_block = signature.contains("fn ") && !signature.contains('{') && !signature.ends_with(';');
    let spans = tokenize_rust(signature, needs_block);
    let mut refs: Vec<&TypeRef> = types_referenced.iter().collect();
    refs.sort_by_key(|r| r.byte_start);

    let mut out = String::new();
    let mut cursor = 0usize;
    for tr in refs {
        if tr.byte_start < cursor || tr.byte_end > signature.len() || tr.byte_start > tr.byte_end {
            continue;
        }
        emit_slice(&spans, signature, cursor, tr.byte_start, &mut out);
        let text = esc(&signature[tr.byte_start..tr.byte_end]);
        if items_by_id.contains_key(tr.target_id.as_str()) {
            let href = item_href(&tr.target_id, depth);
            out.push_str(&format!("<a class=\"sig-type\" href=\"{href}\">{text}</a>"));
        } else {
            out.push_str(&text);
        }
        cursor = tr.byte_end;
    }
    emit_slice(&spans, signature, cursor, signature.len(), &mut out);
    out
}

pub fn render_body(
    body: &str,
    calls: &[CallRef],
    items_by_id: &HashMap<&str, &DocItem>,
    depth: usize,
) -> String {
    let spans = tokenize_rust(body, false);
    let mut sorted: Vec<&CallRef> = calls.iter().collect();
    sorted.sort_by_key(|c| c.byte_start);

    let mut out = String::new();
    let mut cursor = 0usize;
    for c in sorted {
        if c.byte_start < cursor || c.byte_end > body.len() || c.byte_start > c.byte_end {
            continue;
        }
        emit_slice(&spans, body, cursor, c.byte_start, &mut out);
        let text = esc(&body[c.byte_start..c.byte_end]);
        if items_by_id.contains_key(c.target_id.as_str()) {
            let href = item_href(&c.target_id, depth);
            let n = c.citation_index;
            out.push_str(&format!(
                "<a class=\"fn-call\" href=\"{href}\">{text}</a>\
                 <sup class=\"cite-num\"><a href=\"#ref-{n}\">[{n}]</a></sup>"
            ));
        } else {
            out.push_str(&text);
        }
        cursor = c.byte_end;
    }
    emit_slice(&spans, body, cursor, body.len(), &mut out);
    out
}
