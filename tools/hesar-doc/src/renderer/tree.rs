use crate::doc_ir::DocItem;
use crate::renderer::html::{esc, module_href};
use std::collections::BTreeMap;

#[derive(Default)]
struct TreeNode {
    full_module: Option<String>,
    children: BTreeMap<String, TreeNode>,
}

impl TreeNode {
    fn insert(&mut self, parts: &[&str], full_name: &str) {
        let Some((head, tail)) = parts.split_first() else {
            return;
        };
        let child = self.children.entry((*head).to_string()).or_default();
        if tail.is_empty() {
            child.full_module = Some(full_name.to_string());
        } else {
            child.insert(tail, full_name);
        }
    }
}

pub fn render_module_tree(modules: &BTreeMap<&str, Vec<&DocItem>>, depth: usize) -> String {
    let mut root = TreeNode::default();
    for mod_name in modules.keys() {
        let parts: Vec<&str> = mod_name.split("::").collect();
        root.insert(&parts, mod_name);
    }

    let mut out = String::from("<div class=\"mod-tree\">");
    for (name, node) in &root.children {
        render_node(name, node, depth, true, &mut out);
    }
    out.push_str("</div>");
    out
}

fn render_node(label: &str, node: &TreeNode, depth: usize, open_by_default: bool, out: &mut String) {
    let label_html = match &node.full_module {
        Some(full) => format!("<a href=\"{}\">{}</a>", module_href(full, depth), esc(label)),
        None => format!("<span class=\"tree-folder\">{}</span>", esc(label)),
    };

    if node.children.is_empty() {
        out.push_str(&format!("<div class=\"tree-leaf\">{label_html}</div>"));
        return;
    }

    let open_attr = if open_by_default { " open" } else { "" };
    out.push_str(&format!("<details class=\"tree-group\"{open_attr}><summary>{label_html}</summary>"));
    out.push_str("<div class=\"tree-children\">");
    for (child_name, child) in &node.children {
        render_node(child_name, child, depth, false, out);
    }
    out.push_str("</div></details>");
}
