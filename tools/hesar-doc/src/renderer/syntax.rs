use crate::renderer::html::esc;
use std::sync::OnceLock;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

const HIGHLIGHT_NAMES: &[&str] = &[
    "attribute", "comment", "constant", "constant.builtin", "constructor",
    "escape", "function", "function.builtin", "function.macro", "function.method",
    "keyword", "label", "number", "operator", "property", "string",
    "string.special", "type", "type.builtin", "variable.builtin",
];

fn rust_config() -> &'static HighlightConfiguration {
    static CFG: OnceLock<HighlightConfiguration> = OnceLock::new();
    CFG.get_or_init(|| {
        let mut cfg = HighlightConfiguration::new(
            tree_sitter_rust::LANGUAGE.into(),
            "rust",
            tree_sitter_rust::HIGHLIGHTS_QUERY,
            tree_sitter_rust::INJECTIONS_QUERY,
            "",
        )
        .expect("valid tree-sitter-rust highlight configuration");
        cfg.configure(HIGHLIGHT_NAMES);
        cfg
    })
}

fn class_for(idx: usize) -> Option<&'static str> {
    match HIGHLIGHT_NAMES.get(idx).copied()? {
        "comment" => Some("tok-cmt"),
        "keyword" => Some("tok-kw"),
        "string" | "string.special" | "escape" => Some("tok-str"),
        "number" | "constant" | "constant.builtin" => Some("tok-num"),
        "function.macro" | "attribute" => Some("tok-mac"),
        "type" | "type.builtin" | "constructor" => Some("tok-ty"),
        "function" | "function.builtin" | "function.method" => Some("tok-fn"),
        "operator" => Some("tok-op"),
        "label" | "variable.builtin" => Some("tok-lt"),
        _ => None,
    }
}

pub struct SpanToken {
    pub start: usize,
    pub end: usize,
    pub class: Option<&'static str>,
}

pub fn tokenize_rust(src: &str, append_dummy_block: bool) -> Vec<SpanToken> {
    let parse_src = if append_dummy_block {
        format!("{src} {{}}")
    } else {
        src.to_string()
    };
    let mut highlighter = Highlighter::new();
    let Ok(events) = highlighter.highlight(rust_config(), parse_src.as_bytes(), None, |_| None) else {
        return vec![SpanToken { start: 0, end: src.len(), class: None }];
    };

    let mut stack: Vec<usize> = Vec::new();
    let mut spans = Vec::new();
    for ev in events.flatten() {
        match ev {
            HighlightEvent::HighlightStart(h) => stack.push(h.0),
            HighlightEvent::HighlightEnd => {
                stack.pop();
            }
            HighlightEvent::Source { start, end } => {
                if start >= src.len() {
                    continue;
                }
                let clamped_end = end.min(src.len());
                if start < clamped_end {
                    spans.push(SpanToken {
                        start,
                        end: clamped_end,
                        class: stack.last().copied().and_then(class_for),
                    });
                }
            }
        }
    }
    spans
}

pub fn emit_slice(spans: &[SpanToken], src: &str, from: usize, to: usize, out: &mut String) {
    if from >= to || to > src.len() {
        return;
    }
    let mut cursor = from;
    for sp in spans {
        if sp.end <= from || sp.start >= to {
            continue;
        }
        let s = sp.start.max(from);
        let e = sp.end.min(to);
        if cursor < s {
            out.push_str(&esc(&src[cursor..s]));
        }
        match sp.class {
            Some(cls) => out.push_str(&format!("<span class=\"{cls}\">{}</span>", esc(&src[s..e]))),
            None => out.push_str(&esc(&src[s..e])),
        }
        cursor = e;
    }
    if cursor < to {
        out.push_str(&esc(&src[cursor..to]));
    }
}
