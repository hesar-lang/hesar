use crate::doc_ir::DocItem;
use crate::renderer::html::{esc, item_href};
use pulldown_cmark::{Options, Parser, html};
use std::collections::HashMap;

pub fn render_markdown(
    raw: &str,
    items_by_id: &HashMap<&str, &DocItem>,
    depth: usize,
) -> String {
    let expanded = replace_prose_cites(raw, items_by_id, depth);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(&expanded, opts);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    html_out
}

fn replace_prose_cites(
    raw: &str,
    items_by_id: &HashMap<&str, &DocItem>,
    depth: usize,
) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_fence = false;

    for line in raw.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
            continue;
        }

        let mut rest = line;
        while let Some(start) = rest.find("[[cite:") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 7..];
            if let Some(end) = after.find("]]") {
                let target = after[..end].trim();
                if items_by_id.contains_key(target) {
                    let href = item_href(target, depth);
                    out.push_str(&format!("<a href=\"{href}\"><code>{}</code></a>", esc(target)));
                } else {
                    out.push_str(&format!("<code>{}</code>", esc(target)));
                }
                rest = &after[end + 2..];
            } else {
                out.push_str("[[cite:");
                rest = after;
                break;
            }
        }
        out.push_str(rest);
    }
    out
}
