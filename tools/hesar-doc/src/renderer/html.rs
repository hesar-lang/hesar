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
    id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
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

    let head = "<div class=\"sidebar-head\">\
        <span class=\"sidebar-brand\">hesar-doc</span>\
        <button id=\"sidebar-toggle-btn\" class=\"btn\" onclick=\"toggleSidebar()\" title=\"Collapse / Expand\">«</button>\
      </div>";

    let footer = "<div class=\"sidebar-footer\">\
        <div class=\"theme-picker\">\
          <div id=\"theme-menu\" class=\"theme-menu\">\
            <button class=\"theme-opt\" onclick=\"setHesarTheme('minimal-dark')\">Minimal Dark</button>\
            <button class=\"theme-opt\" onclick=\"setHesarTheme('latex')\">LaTeX Paper</button>\
          </div>\
          <button id=\"theme-drawer-btn\" class=\"btn\" style=\"width:100%\" onclick=\"toggleThemeMenu(event)\" title=\"Theme\">\
            <span id=\"theme-label-full\" class=\"theme-label-full\">Theme ▴</span>\
            <span class=\"theme-label-mini\">◐</span>\
          </button>\
        </div>\
        <button class=\"btn\" onclick=\"toggleSettingsModal(true)\" title=\"Settings\">⚙</button>\
      </div>";

    let modal = "<div id=\"settings-modal\" class=\"modal-backdrop\" onclick=\"if(event.target===this)toggleSettingsModal(false)\">\
        <div class=\"modal-card\">\
          <h3 style=\"margin-top:0\">Documentation Settings</h3>\
          <div class=\"modal-row\"><span>Wrap long code lines</span><input id=\"opt-wrap\" type=\"checkbox\" onchange=\"setCodeWrap(this.checked)\"></div>\
          <div class=\"modal-row\"><span>Code font size</span>\
            <select id=\"opt-size\" class=\"btn\" onchange=\"setCodeSize(this.value)\">\
              <option value=\"0.82rem\">Compact</option>\
              <option value=\"0.88rem\">Default</option>\
              <option value=\"0.98rem\">Large</option>\
            </select>\
          </div>\
          <button class=\"btn\" style=\"margin-top:0.5rem\" onclick=\"toggleSettingsModal(false)\">Close</button>\
        </div>\
      </div>";

    format!(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"minimal-dark\">\n<head>\n\
         <meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{} — Hesar Docs</title>\n\
         <link rel=\"stylesheet\" href=\"{prefix}assets/minimal-dark.css\">\n\
         <link rel=\"stylesheet\" href=\"{prefix}assets/latex.css\">\n\
         <script src=\"{prefix}assets/theme.js\"></script>\n\
         </head>\n<body>\n<div class=\"layout\">\n\
         <aside class=\"sidebar\">{head}<div class=\"sidebar-scroll\">{nav}</div>{footer}</aside>\n\
         <main class=\"main\">\n\
         <div class=\"topbar\"><span class=\"muted\">{}</span></div>\n\
         {body_html}\n</main>\n</div>\n{modal}\n</body>\n</html>\n",
        esc(title),
        esc(&format!("{} ({})", index.ir.project.name, index.ir.project.stage))
    )
}
