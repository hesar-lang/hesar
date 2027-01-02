use std::collections::HashMap;

pub(super) fn collect_file_uses(items: &[syn::Item], pkg: &str, mod_path: &str) -> (HashMap<String, String>, Vec<String>) {
    let (mut uses, mut globs) = (HashMap::new(), Vec::new());
    for item in items {
        if let syn::Item::Use(u) = item {
            walk_use_tree(&u.tree, Vec::new(), pkg, mod_path, &mut uses, &mut globs);
        }
    }
    (uses, globs)
}

fn walk_use_tree(
    tree: &syn::UseTree,
    mut prefix: Vec<String>,
    pkg: &str,
    mod_path: &str,
    uses: &mut HashMap<String, String>,
    globs: &mut Vec<String>,
) {
    match tree {
        syn::UseTree::Path(p) => {
            let seg = p.ident.to_string();
            if prefix.is_empty() && seg == "crate" {
                prefix.push(pkg.to_string());
            } else if prefix.is_empty() && seg == "self" {
                prefix.extend(mod_path.split("::").map(str::to_string));
            } else if seg == "super" {
                if prefix.is_empty() {
                    prefix.extend(mod_path.split("::").map(str::to_string));
                }
                if prefix.len() > 1 {
                    prefix.pop();
                }
            } else {
                prefix.push(seg);
            }
            walk_use_tree(&p.tree, prefix, pkg, mod_path, uses, globs);
        }
        syn::UseTree::Name(n) => {
            let name = n.ident.to_string();
            if name == "self" {
                if let Some(last) = prefix.last().cloned() {
                    uses.insert(last, prefix.join("::"));
                }
            } else {
                prefix.push(name.clone());
                uses.insert(name, prefix.join("::"));
            }
        }
        syn::UseTree::Rename(r) => {
            prefix.push(r.ident.to_string());
            uses.insert(r.rename.to_string(), prefix.join("::"));
        }
        syn::UseTree::Glob(_) if !prefix.is_empty() => globs.push(prefix.join("::")),
        syn::UseTree::Group(g) => g.items.iter().for_each(|i| walk_use_tree(i, prefix.clone(), pkg, mod_path, uses, globs)),
        _ => {}
    }
}
