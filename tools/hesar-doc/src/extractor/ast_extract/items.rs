use super::super::rustdoc::resolve_metadata;
use super::super::spans::{collapse_ws, line_col_to_byte, slice_span};
use super::{ExtractCtx, PendingFnBody};
use crate::doc_ir::{DocItem, ItemKind, SourceSpan, Visibility as DocVisibility};
use proc_macro2::LineColumn;
use syn::spanned::Spanned;

pub(super) fn extract_file_items(
    syn_items: &[syn::Item],
    ctx: &ExtractCtx<'_>,
    out: &mut Vec<DocItem>,
    pending: &mut Vec<PendingFnBody>,
) {
    for item in syn_items {
        match item {
            syn::Item::Fn(f) => push_fn(
                &f.sig.ident.to_string(), &f.vis, vis_start(&f.vis, f.sig.fn_token.span().start()),
                f.span().end(), f.block.brace_token.span.open().start(), &f.block, None, false, ctx, out, pending,
            ),
            syn::Item::Struct(s) => push_type(
                ItemKind::Struct, &s.ident.to_string(), &s.vis,
                vis_start(&s.vis, s.struct_token.span().start()), s.span().end(), "struct", ctx, out,
            ),
            syn::Item::Enum(e) => push_type(
                ItemKind::Enum, &e.ident.to_string(), &e.vis,
                vis_start(&e.vis, e.enum_token.span().start()), e.span().end(), "enum", ctx, out,
            ),
            syn::Item::Trait(t) => push_type(
                ItemKind::Trait, &t.ident.to_string(), &t.vis,
                vis_start(&t.vis, t.trait_token.span().start()), t.span().end(), "trait", ctx, out,
            ),
            syn::Item::Impl(imp) => {
                let owner = extract_impl_type_name(&imp.self_ty);
                for ii in &imp.items {
                    if let syn::ImplItem::Fn(m) = ii {
                        push_fn(
                            &m.sig.ident.to_string(), &m.vis, vis_start(&m.vis, m.sig.fn_token.span().start()),
                            m.span().end(), m.block.brace_token.span.open().start(), &m.block,
                            owner.as_deref(), imp.trait_.is_some(), ctx, out, pending,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_fn(
    name: &str, vis: &syn::Visibility, start: LineColumn, end: LineColumn, sig_end: LineColumn,
    block: &syn::Block, owner: Option<&str>, force_pub: bool, ctx: &ExtractCtx<'_>,
    out: &mut Vec<DocItem>, pending: &mut Vec<PendingFnBody>,
) {
    let body = slice_span(ctx.src, ctx.line_starts, start, end);
    let signature = collapse_ws(&slice_span(ctx.src, ctx.line_starts, start, sig_end));
    let fallback = match owner {
        Some(ty) => format!("{}::{ty}::{name}", ctx.module_path),
        None => format!("{}::{name}", ctx.module_path),
    };
    let (id, mut visibility, docs_markdown, types_referenced) = resolve_metadata(
        ctx.rd, &ctx.file_keys, name, start.line, sig_end.line, &signature, fallback, vis,
    );
    if force_pub {
        visibility = DocVisibility::Public;
    }
    let param_types = types_referenced.iter().map(|t| t.name.clone()).collect();
    let item_idx = out.len();
    out.push(DocItem {
        id, kind: ItemKind::Function, visibility, module: ctx.module_path.to_string(),
        signature, types_referenced, docs_markdown,
        source: SourceSpan { file: ctx.file_keys[0].to_string(), start_line: start.line, body },
        calls: Vec::new(),
    });
    pending.push(PendingFnBody {
        item_idx, file_idx: ctx.file_idx, body_abs_start: line_col_to_byte(ctx.src, ctx.line_starts, start),
        module_path: ctx.module_path.to_string(), owner_type: owner.map(str::to_string),
        block: block.clone(), param_types,
    });
}

#[allow(clippy::too_many_arguments)]
fn push_type(
    kind: ItemKind, name: &str, vis: &syn::Visibility, start: LineColumn, end: LineColumn,
    kw: &str, ctx: &ExtractCtx<'_>, out: &mut Vec<DocItem>,
) {
    let body = slice_span(ctx.src, ctx.line_starts, start, end);
    let prefix = if matches!(vis, syn::Visibility::Inherited) { "" } else { "pub " };
    let signature = format!("{prefix}{kw} {name}");
    let fallback = format!("{}::{name}", ctx.module_path);
    let (id, visibility, docs_markdown, types_referenced) = resolve_metadata(
        ctx.rd, &ctx.file_keys, name, start.line, end.line, &signature, fallback, vis,
    );
    out.push(DocItem {
        id, kind, visibility, module: ctx.module_path.to_string(),
        signature, types_referenced, docs_markdown,
        source: SourceSpan { file: ctx.file_keys[0].to_string(), start_line: start.line, body },
        calls: Vec::new(),
    });
}

fn vis_start(vis: &syn::Visibility, fallback: LineColumn) -> LineColumn {
    match vis {
        syn::Visibility::Inherited => fallback,
        v => v.span().start(),
    }
}

fn extract_impl_type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(tp) => tp.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}
