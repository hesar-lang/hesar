use super::super::spans::line_col_to_byte;
use std::collections::{HashMap, HashSet};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

pub(super) struct CallVisitor<'a> {
    pub pkg_name: &'a str,
    pub module_path: &'a str,
    pub owner_type: Option<&'a str>,
    pub src: &'a str,
    pub line_starts: &'a [usize],
    pub body_abs_start: usize,
    pub uses: &'a HashMap<String, String>,
    pub glob_prefixes: &'a [String],
    pub known_fn_ids: &'a HashSet<String>,
    pub fn_ids_by_tail: &'a HashMap<String, Vec<String>>,
    pub param_types: &'a HashSet<String>,
    pub raw_calls: Vec<(usize, usize, String)>,
}

impl<'a> CallVisitor<'a> {
    fn resolve_path_call(&self, path: &syn::Path) -> Option<String> {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.is_empty() {
            return None;
        }
        let mut cands = Vec::new();
        match segs[0].as_str() {
            "crate" => cands.push(format!("{}::{}", self.pkg_name, segs[1..].join("::"))),
            "self" => cands.push(format!("{}::{}", self.module_path, segs[1..].join("::"))),
            "Self" => if let Some(ty) = self.owner_type {
                cands.push(format!("{}::{ty}::{}", self.module_path, segs[1..].join("::")));
            },
            "super" => {
                let mut base: Vec<&str> = self.module_path.split("::").collect();
                let mut idx = 0;
                while idx < segs.len() && segs[idx] == "super" {
                    if base.len() > 1 {
                        base.pop();
                    }
                    idx += 1;
                }
                base.extend(segs[idx..].iter().map(String::as_str));
                cands.push(base.join("::"));
            },
            first => {
                if let Some(imp) = self.uses.get(first) {
                    let full = if segs.len() == 1 {
                        imp.clone()
                    } else {
                        format!("{imp}::{}", segs[1..].join("::"))
                    };
                    cands.push(format!("{}::{full}", self.pkg_name));
                    cands.push(full);
                }
                cands.push(format!("{}::{}", self.module_path, segs.join("::")));
                for gp in self.glob_prefixes {
                    let joined = segs.join("::");
                    cands.push(format!("{}::{gp}::{joined}", self.pkg_name));
                    cands.push(format!("{gp}::{joined}"));
                }
            }
        }
        if let Some(found) = cands.into_iter().find(|c| self.known_fn_ids.contains(c)) {
            return Some(found);
        }
        if segs.len() >= 2 {
            let suffix = format!("::{}", segs.join("::"));
            let matches: Vec<_> = self.known_fn_ids.iter().filter(|id| id.ends_with(&suffix)).collect();
            if matches.len() == 1 {
                return Some(matches[0].clone());
            }
        }
        None
    }

    fn resolve_method_call(&self, node: &syn::ExprMethodCall) -> Option<String> {
        let method = node.method.to_string();
        if matches!(&*node.receiver, syn::Expr::Path(p) if p.path.is_ident("self")) {
            if let Some(ty) = self.owner_type {
                let direct = format!("{}::{ty}::{method}", self.module_path);
                if self.known_fn_ids.contains(&direct) {
                    return Some(direct);
                }
                let suffix = format!("::{ty}::{method}");
                let matches: Vec<_> = self.known_fn_ids.iter().filter(|id| id.ends_with(&suffix)).collect();
                if matches.len() == 1 {
                    return Some(matches[0].clone());
                }
            }
        }
        let cands = self.fn_ids_by_tail.get(&method)?;
        if cands.len() == 1 {
            return Some(cands[0].clone());
        }
        let by_param: Vec<_> = cands.iter().filter(|id| {
            let p: Vec<_> = id.split("::").collect();
            p.len() >= 2 && self.param_types.contains(p[p.len() - 2])
        }).collect();
        (by_param.len() == 1).then(|| by_param[0].clone())
    }

    fn record_span(&mut self, span: proc_macro2::Span, target_id: String) {
        let s = line_col_to_byte(self.src, self.line_starts, span.start());
        let e = line_col_to_byte(self.src, self.line_starts, span.end());
        if s >= self.body_abs_start && e >= s {
            self.raw_calls.push((s - self.body_abs_start, e - self.body_abs_start, target_id));
        }
    }
}

impl<'ast, 'a> Visit<'ast> for CallVisitor<'a> {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(ep) = &*node.func {
            if let Some(target) = self.resolve_path_call(&ep.path) {
                self.record_span(ep.span(), target);
            }
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if let Some(target) = self.resolve_method_call(node) {
            self.record_span(node.method.span(), target);
        }
        visit::visit_expr_method_call(self, node);
    }
}
