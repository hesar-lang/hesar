use crate::renderer::html::esc;

const KEYWORDS: &[&str] = &[
    "fn", "pub", "let", "mut", "match", "if", "else", "for", "in", "while", "loop",
    "return", "struct", "enum", "impl", "trait", "use", "mod", "self", "Self",
    "crate", "super", "true", "false", "const", "static", "type", "where", "as",
    "ref", "move", "break", "continue", "priv", "defer", "unsafe", "async", "await",
];

pub fn highlight_code(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len() * 2);
    let mut i = 0usize;

    while i < b.len() {
        if b[i..].starts_with(b"//") {
            let end = src[i..].find('\n').map(|n| i + n).unwrap_or(b.len());
            out.push_str(&format!("<span class=\"tok-cmt\">{}</span>", esc(&src[i..end])));
            i = end;
        } else if b[i..].starts_with(b"/*") {
            let end = src[i + 2..].find("*/").map(|n| i + 4 + n).unwrap_or(b.len());
            out.push_str(&format!("<span class=\"tok-cmt\">{}</span>", esc(&src[i..end])));
            i = end;
        } else if b[i] == b'"' {
            let end = scan_string(b, i + 1);
            out.push_str(&format!("<span class=\"tok-str\">{}</span>", esc(&src[i..end])));
            i = end;
        } else if b[i] == b'\'' {
            if let Some(end) = scan_char_lit(b, i) {
                out.push_str(&format!("<span class=\"tok-str\">{}</span>", esc(&src[i..end])));
                i = end;
            } else {
                let mut end = i + 1;
                while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'_') {
                    end += 1;
                }
                out.push_str(&format!("<span class=\"tok-lt\">{}</span>", esc(&src[i..end])));
                i = end;
            }
        } else if b[i..].starts_with(b"->") || b[i..].starts_with(b"=>") {
            out.push_str(&format!("<span class=\"tok-op\">{}</span>", esc(&src[i..i + 2])));
            i += 2;
        } else if b[i].is_ascii_digit() {
            let mut end = i + 1;
            while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'_' || b[end] == b'.') {
                end += 1;
            }
            out.push_str(&format!("<span class=\"tok-num\">{}</span>", esc(&src[i..end])));
            i = end;
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let mut end = i + 1;
            while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'_') {
                end += 1;
            }
            let word = &src[i..end];
            if end < b.len() && b[end] == b'!' && !b[end..].starts_with(b"!=") {
                out.push_str(&format!("<span class=\"tok-mac\">{}!</span>", esc(word)));
                i = end + 1;
            } else if KEYWORDS.contains(&word) {
                out.push_str(&format!("<span class=\"tok-kw\">{}</span>", esc(word)));
                i = end;
            } else if word.as_bytes()[0].is_ascii_uppercase() {
                out.push_str(&format!("<span class=\"tok-ty\">{}</span>", esc(word)));
                i = end;
            } else if b.get(end) == Some(&b'(') {
                out.push_str(&format!("<span class=\"tok-fn\">{}</span>", esc(word)));
                i = end;
            } else {
                out.push_str(&esc(word));
                i = end;
            }
        } else {
            let ch = src[i..].chars().next().unwrap();
            out.push_str(&esc(&src[i..i + ch.len_utf8()]));
            i += ch.len_utf8();
        }
    }
    out
}

fn scan_string(b: &[u8], mut i: usize) -> usize {
    while i < b.len() {
        if b[i] == b'\\' {
            i = (i + 2).min(b.len());
            continue;
        }
        if b[i] == b'"' {
            return i + 1;
        }
        i += 1;
    }
    b.len()
}

fn scan_char_lit(b: &[u8], i: usize) -> Option<usize> {
    if i + 2 < b.len() && b[i + 1] != b'\\' && b[i + 2] == b'\'' {
        return Some(i + 3);
    }
    if i + 3 < b.len() && b[i + 1] == b'\\' && b[i + 3] == b'\'' {
        return Some(i + 4);
    }
    None
}
