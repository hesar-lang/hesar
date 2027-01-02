use crate::doc_ir::{CallRef, DocItem, Visibility};
use crate::renderer::backlinks::SiteIndex;
use crate::renderer::highlight::{render_body, render_signature};
use crate::renderer::html::{esc, item_href, module_href, wrap_page};
use crate::renderer::markdown::render_markdown;
use std::collections::BTreeMap;

pub(super) fn render_item_page(
    item: &DocItem,
    index: &SiteIndex<'_>,
    guide_names: &[String],
) -> String {
    let vis = if item.visibility == Visibility::Priv { "priv" } else { "pub" };
    let sig_html = render_signature(&item.signature, &item.types_referenced, &index.items_by_id, 1);
    let body_html = render_body(&item.source.body, &item.calls, &index.items_by_id, 1);

    let display_name = item
        .id
        .strip_prefix(&item.module)
        .and_then(|s| s.strip_prefix("::"))
        .unwrap_or(&item.id);

    let mut out = format!(
        "<h1><code>{}</code> <span class=\"badge\">{vis}</span></h1>\
         <p class=\"muted\">Module: <a href=\"{}\">{}</a> | Source: <code>{}:{}</code></p>\
         <pre class=\"sig\"><code>{sig_html}</code></pre>",
        esc(display_name),
        module_href(&item.module, 1),
        esc(&item.module),
        esc(&item.source.file),
        item.source.start_line
    );

    if let Some(docs) = &item.docs_markdown {
        out.push_str(&render_markdown(docs, &index.items_by_id, 1));
    } else if item.visibility == Visibility::Priv {
        out.push_str("<p class=\"muted\"><em>File-private helper (doc block optional).</em></p>");
    }

    out.push_str(&format!("<h2>Source</h2><pre class=\"code-body\"><code>{body_html}</code></pre>"));

    let mut refs: BTreeMap<usize, &CallRef> = BTreeMap::new();
    for c in &item.calls {
        refs.entry(c.citation_index).or_insert(c);
    }
    if !refs.is_empty() {
        out.push_str("<h2>References</h2><ol class=\"ref-list\">");
        for (n, c) in refs {
            let loc = index.items_by_id.get(c.target_id.as_str())
                .map(|t| format!(" ({}:{})", t.source.file, t.source.start_line))
                .unwrap_or_default();
            out.push_str(&format!(
                "<li id=\"ref-{n}\"><a href=\"{}\">{}</a><span class=\"muted\">{}</span></li>",
                item_href(&c.target_id, 1),
                esc(&c.target_id),
                esc(&loc)
            ));
        }
        out.push_str("</ol>");
    }

    if let Some(bls) = index.called_by.get(&item.id) {
        out.push_str("<h2>Called By</h2><ul class=\"backlink-list\">");
        for bl in bls {
            out.push_str(&format!(
                "<li><a href=\"{}\">{}</a> <span class=\"badge\">{}</span></li>",
                bl.href_from_item, esc(&bl.label), esc(&bl.reason)
            ));
        }
        out.push_str("</ul>");
    }

    wrap_page(&item.id, 1, index, guide_names, &out)
}
