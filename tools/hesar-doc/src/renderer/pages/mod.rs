mod item;

use crate::doc_ir::{DocItem, Visibility};
use crate::renderer::backlinks::SiteIndex;
use crate::renderer::html::{esc, guide_href, item_href, slug, wrap_page};
use crate::renderer::markdown::render_markdown;
use std::fs;
use std::path::Path;

pub fn write_all_pages(
    out_dir: &Path,
    index: &SiteIndex<'_>,
    guides: &[(String, String)],
) -> Result<(), String> {
    let guide_names: Vec<String> = guides.iter().map(|(n, _)| n.clone()).collect();
    fs::create_dir_all(out_dir.join("modules")).map_err(|e| e.to_string())?;
    fs::create_dir_all(out_dir.join("items")).map_err(|e| e.to_string())?;
    fs::create_dir_all(out_dir.join("guides")).map_err(|e| e.to_string())?;

    let idx_html = render_index_page(index, &guide_names);
    fs::write(out_dir.join("index.html"), idx_html).map_err(|e| e.to_string())?;

    for (mod_name, items) in &index.modules {
        let html = render_module_page(mod_name, items, index, &guide_names);
        fs::write(out_dir.join(format!("modules/{}.html", slug(mod_name))), html)
            .map_err(|e| e.to_string())?;
    }

    for it in &index.ir.items {
        let html = item::render_item_page(it, index, &guide_names);
        fs::write(out_dir.join(format!("items/{}.html", slug(&it.id))), html)
            .map_err(|e| e.to_string())?;
    }

    for (name, md) in guides {
        let rendered = render_markdown(md, &index.items_by_id, 1);
        let page = wrap_page(name, 1, index, &guide_names, &rendered);
        fs::write(out_dir.join(format!("guides/{}.html", slug(name))), page)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn render_index_page(index: &SiteIndex<'_>, guide_names: &[String]) -> String {
    let mut body = format!(
        "<h1>{} Documentation</h1>\
         <p class=\"muted\">Stage: {} | Commit: {} | {} indexed items</p>\
         <input id=\"symbol-search\" class=\"search-box\" type=\"search\" placeholder=\"Filter symbols or modules...\">",
        esc(&index.ir.project.name),
        esc(&index.ir.project.stage),
        esc(&index.ir.project.commit),
        index.ir.items.len()
    );

    if !guide_names.is_empty() {
        body.push_str("<h2>Guides &amp; Specifications</h2><ul>");
        for g in guide_names {
            body.push_str(&format!("<li><a href=\"{}\">{}</a></li>", guide_href(g, 0), esc(g)));
        }
        body.push_str("</ul>");
    }

    body.push_str("<h2>All Symbols</h2><ul>");
    for it in &index.ir.items {
        let vis = if it.visibility == Visibility::Priv { "priv" } else { "pub" };
        body.push_str(&format!(
            "<li data-search-item=\"{}\"><a href=\"{}\"><code>{}</code></a> <span class=\"badge\">{vis}</span></li>",
            esc(&it.id),
            item_href(&it.id, 0),
            esc(&it.id)
        ));
    }
    body.push_str("</ul>");
    wrap_page("Index", 0, index, guide_names, &body)
}

fn render_module_page(
    mod_name: &str,
    items: &[&DocItem],
    index: &SiteIndex<'_>,
    guide_names: &[String],
) -> String {
    let mut body = format!("<h1>Module <code>{}</code></h1><ul>", esc(mod_name));
    for it in items {
        let vis = if it.visibility == Visibility::Priv { "priv" } else { "pub" };
        body.push_str(&format!(
            "<li><a href=\"{}\"><code>{}</code></a> <span class=\"badge\">{vis}</span></li>",
            item_href(&it.id, 1),
            esc(&it.id)
        ));
    }
    body.push_str("</ul>");
    wrap_page(mod_name, 1, index, guide_names, &body)
}
