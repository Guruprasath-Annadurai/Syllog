//! AST-validated, comment-preserving, idempotent formatter for Syllog source files.

use std::fmt::Write as _;
use thiserror::Error;

/// Failure returned when a source file cannot be parsed prior to formatting.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// The source contains syntax errors and cannot be safely formatted.
    #[error("cannot format invalid Syllog syntax: {0}")]
    InvalidSyntax(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    LineComment,
    BlockComment,
    StringLit,
    IdentOrKw,
    Number,
    Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    kind: TokenKind,
    text: String,
    blank_line_before: bool,
}

/// Formats a UTF-8 Syllog source file deterministically, preserving comments and semantics.
///
/// # Errors
///
/// Returns [`FormatError::InvalidSyntax`] if [`syllog_parser::parse_syl`] rejects `source`.
pub fn format_source(source: &str) -> Result<String, FormatError> {
    let orig_ast = syllog_parser::parse_syl(source)
        .map_err(|err| FormatError::InvalidSyntax(err.to_string()))?;
    let tokens = tokenize(source);
    let formatted = emit_formatted(&tokens);
    let formatted_ast = syllog_parser::parse_syl(&formatted).map_err(|err| {
        FormatError::InvalidSyntax(format!("internal formatter verification failed: {err}"))
    })?;
    if !normalized_ast_eq(&orig_ast, &formatted_ast) {
        return Err(FormatError::InvalidSyntax(
            "internal formatter verification failed: normalized AST mismatch".to_owned(),
        ));
    }
    Ok(formatted)
}

fn normalized_ast_eq(left: &syllog_parser::Ast, right: &syllog_parser::Ast) -> bool {
    let (Ok(mut lv), Ok(mut rv)) = (serde_json::to_value(left), serde_json::to_value(right)) else {
        return false;
    };
    strip_spans(&mut lv);
    strip_spans(&mut rv);
    lv == rv
}

fn strip_spans(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("span");
            for v in map.values_mut() {
                strip_spans(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr {
                strip_spans(v);
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_lines)]
fn tokenize(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut newlines_since_last = 0_usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            newlines_since_last = newlines_since_last.saturating_add(1);
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        let blank_line_before = newlines_since_last >= 2 && !tokens.is_empty();
        newlines_since_last = 0;

        // Line comment
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let start = i;
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::LineComment,
                text: chars[start..i]
                    .iter()
                    .collect::<String>()
                    .trim_end()
                    .to_owned(),
                blank_line_before,
            });
            continue;
        }

        // Block comment
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start = i;
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            if i + 1 < chars.len() {
                i += 2;
            } else {
                i = chars.len();
            }
            tokens.push(Token {
                kind: TokenKind::BlockComment,
                text: chars[start..i].iter().collect(),
                blank_line_before,
            });
            continue;
        }

        // String literal
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                } else if chars[i] == '"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            tokens.push(Token {
                kind: TokenKind::StringLit,
                text: chars[start..i].iter().collect(),
                blank_line_before,
            });
            continue;
        }

        // Identifier or keyword (including @attribute / #attribute prefix)
        if is_ident_start(ch) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::IdentOrKw,
                text: chars[start..i].iter().collect(),
                blank_line_before,
            });
            continue;
        }

        // Number literal
        if ch.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                if chars[i] == '.' && i + 1 < chars.len() && !chars[i + 1].is_ascii_digit() {
                    break;
                }
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                text: chars[start..i].iter().collect(),
                blank_line_before,
            });
            continue;
        }

        // Multi-char operators
        let two = if i + 1 < chars.len() {
            Some((ch, chars[i + 1]))
        } else {
            None
        };
        let text = match two {
            Some((':', ':')) => {
                i += 2;
                "::".to_owned()
            }
            Some(('-', '>')) => {
                i += 2;
                "->".to_owned()
            }
            Some(('=', '>')) => {
                i += 2;
                "=>".to_owned()
            }
            Some(('=', '=')) => {
                i += 2;
                "==".to_owned()
            }
            Some(('!', '=')) => {
                i += 2;
                "!=".to_owned()
            }
            Some(('<', '=')) => {
                i += 2;
                "<=".to_owned()
            }
            Some(('>', '=')) => {
                i += 2;
                ">=".to_owned()
            }
            Some(('&', '&')) => {
                i += 2;
                "&&".to_owned()
            }
            Some(('|', '|')) => {
                i += 2;
                "||".to_owned()
            }
            _ => {
                i += 1;
                ch.to_string()
            }
        };
        tokens.push(Token {
            kind: TokenKind::Symbol,
            text,
            blank_line_before,
        });
    }

    tokens
}

fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_ident_continue(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn emit_formatted(tokens: &[Token]) -> String {
    let mut out = String::new();
    let mut indent: usize = 0;
    let mut at_line_start = true;
    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;

    for (idx, tok) in tokens.iter().enumerate() {
        let prev = idx.checked_sub(1).and_then(|p| tokens.get(p));
        let next = tokens.get(idx + 1);

        if tok.text == "}" {
            indent = indent.saturating_sub(1);
            if !at_line_start {
                out.push('\n');
                at_line_start = true;
            }
        } else if tok.blank_line_before
            && at_line_start
            && !out.is_empty()
            && !out.ends_with("\n\n")
        {
            out.push('\n');
        }

        if at_line_start {
            let _ = write!(out, "{}", "    ".repeat(indent));
            at_line_start = false;
        } else if needs_space(prev, tok, paren_depth) {
            out.push(' ');
        }

        out.push_str(&tok.text);

        match tok.text.as_str() {
            "(" => paren_depth += 1,
            ")" => paren_depth = paren_depth.saturating_sub(1),
            "[" => bracket_depth += 1,
            "]" => bracket_depth = bracket_depth.saturating_sub(1),
            _ => {}
        }

        let is_comment = matches!(tok.kind, TokenKind::LineComment | TokenKind::BlockComment);
        let next_is_inline_comment = next.is_some_and(|n| {
            matches!(n.kind, TokenKind::LineComment | TokenKind::BlockComment)
                && !n.blank_line_before
        });

        if tok.kind == TokenKind::LineComment {
            out.push('\n');
            at_line_start = true;
        } else if tok.text == "{" {
            // Keep empty `{}` on one line if immediately closed, otherwise indent block.
            if next.is_some_and(|n| n.text == "}") {
                // Handled when `}` is emitted? No, `}` always decrements and newlines unless we keep `{}`.
                // Let's keep `{` opening a block cleanly:
                indent += 1;
                out.push('\n');
                at_line_start = true;
            } else {
                indent += 1;
                out.push('\n');
                at_line_start = true;
            }
        } else if tok.text == "}" {
            if next.is_some_and(|n| matches!(n.text.as_str(), "," | ";" | ")")) {
                // Keep `,` or `;` attached after `}` when inside expressions/arms.
            } else if !next_is_inline_comment {
                out.push('\n');
                at_line_start = true;
                if indent == 0 && next.is_some_and(|n| !n.blank_line_before && n.text != "}") {
                    out.push('\n');
                }
            }
        } else if tok.text == ";" && paren_depth == 0 && bracket_depth == 0 {
            if !next_is_inline_comment {
                out.push('\n');
                at_line_start = true;
            }
        } else if tok.text == "," && paren_depth == 0 && bracket_depth == 0 && indent > 0 {
            if !next_is_inline_comment || next.is_some_and(|n| n.text == "}") {
                out.push('\n');
                at_line_start = true;
            }
        } else if is_comment
            && tok.kind == TokenKind::BlockComment
            && next.is_some_and(|n| n.kind != TokenKind::LineComment)
        {
            // Keep block comment inline if not at line start, or newline if followed by item.
        }
    }

    let trimmed = out.trim_end();
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}

fn needs_space(prev: Option<&Token>, curr: &Token, _paren_depth: usize) -> bool {
    let Some(prev) = prev else {
        return false;
    };
    if matches!(curr.kind, TokenKind::LineComment | TokenKind::BlockComment) {
        return true;
    }
    if matches!(prev.kind, TokenKind::BlockComment) {
        return true;
    }
    match (prev.text.as_str(), curr.text.as_str()) {
        (_, "," | ";" | ")" | "]" | "::" | "." | ":")
        | ("(" | "[" | "::" | "." | "#" | "@", _)
        | ("!", "{") => false,
        ("&", _) if curr.kind == TokenKind::IdentOrKw => false,
        // Function call `foo(` vs `match (` / `if (` / `return (`
        (_, "(") if prev.kind == TokenKind::IdentOrKw => {
            matches!(prev.text.as_str(), "return" | "match" | "if" | "while")
        }
        // `enum`, `fn`, `type`, etc. before `{` or `(`
        _ => true,
    }
}
