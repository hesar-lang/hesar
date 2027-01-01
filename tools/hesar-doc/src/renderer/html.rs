use crate::renderer::backlinks::SiteIndex;
use crate::renderer::tree::render_module_tree;

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn slug(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn item_href(id: &str, depth: usize) -> String {
    format!("{}items/{}.html", "../".repeat(depth), slug(id))
}

pub fn module_href(module: &str, depth: usize) -> String {
    format!("{}modules/{}.html", "../".repeat(depth), slug(module))
}

pub fn guide_href(name: &str, depth: usize) -> String {
    format!("{}guides/{}.html", "../".repeat(depth), slug(name))
}

pub fn wrap_page(
    title: &str,
    depth: usize,
    index: &SiteIndex<'_>,
    guide_names: &[String],
    body_html: &str,
) -> String {
    let prefix = "../".repeat(depth);
    let mut nav = format!("<p><a href=\"{prefix}index.html\"><strong>Overview</strong></a></p>");

    if !guide_names.is_empty() {
        nav.push_str("<h2>Guides &amp; Specs</h2><ul>");
        for g in guide_names {
            nav.push_str(&format!("<li><a href=\"{}\">{}</a></li>", guide_href(g, depth), esc(g)));
        }
        nav.push_str("</ul>");
    }

    nav.push_str("<h2>Modules</h2>");
    nav.push_str(&render_module_tree(&index.modules, depth));

    format!(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"minimal-dark\">\n<head>\n\
         <meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{} — Hesar Docs</title>\n\
         <link rel=\"stylesheet\" href=\"{prefix}assets/minimal-dark.css\">\n\
         <link rel=\"stylesheet\" href=\"{prefix}assets/latex.css\">\n\
         <script src=\"{prefix}assets/theme.js\"></script>\n\
         </head>\n<body>\n<div class=\"layout\">\n\
         <aside class=\"sidebar\">{nav}</aside>\n\
         <main class=\"main\">\n\
         <div class=\"topbar\"><span class=\"muted\">{}</span>\
         <button id=\"theme-toggle-btn\" class=\"btn\" onclick=\"toggleHesarTheme()\">Switch Theme</button></div>\n\
         {body_html}\n</main>\n</div>\n</body>\n</html>\n",
        esc(title),
        esc(&format!("{} ({})", index.ir.project.name, index.ir.project.stage))
    )
}
