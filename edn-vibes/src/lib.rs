//! Fail-closed EDN subset reader.

mod value;

pub use value::{Node, Refusal, RefusalKind, Value};

use clojure_reader::error::Code;
use clojure_reader::parse::{NodeKind, SourceReader, Span};

/// Parse exactly one EDN form from `input`, refusing anything outside the
/// supported subset. Position is the 1-based start of the form.
pub fn parse(input: &str) -> Result<Node, Refusal> {
    if is_effectively_empty(input) {
        return Err(Refusal {
            kind: RefusalKind::UnsupportedForm,
            line: 1,
            column: 1,
            message: "empty input: exactly one top-level form is required".into(),
        });
    }
    reject_deep_nesting(input)?;
    let mut reader = SourceReader::new(input);
    let node = clojure_reader::parse::parse(&mut reader)
        .map_err(|err| refusal_from_error(input, &err))?;
    let node = convert(input, &node)?;
    reject_trailing(input, &mut reader)?;
    Ok(node)
}

/// True when the input contains only whitespace and `;` line comments.
/// dl0.20: the upstream parser is a recursive descent — a pathological
/// nesting depth overflows the stack and aborts the process instead of
/// producing a refusal verdict. A linear, non-recursive scan bounds the
/// bracket depth first: beyond [`MAX_NESTING`] the input is refused (a
/// parse error is a refusal verdict, never a panic). Real tables and
/// declarations nest a handful of levels; 100 is orders of magnitude of
/// headroom and keeps every frame budget safe on even a 2 MiB stack (the
/// upstream parser's frames are large).
///
/// The scan skips string literals (with escapes) and `;` line comments so
/// brackets inside them cannot inflate the depth; no other form in the
/// supported subset carries bracket syntax.
const MAX_NESTING: usize = 100;

fn reject_deep_nesting(input: &str) -> Result<(), Refusal> {
    let bytes = input.as_bytes();
    let mut depth: usize = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i += 1,
                        b'"' => break,
                        _ => {}
                    }
                    i += 1;
                }
            }
            b';' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'[' | b'{' | b'(' => {
                depth += 1;
                if depth > MAX_NESTING {
                    return Err(Refusal {
                        kind: RefusalKind::UnsupportedForm,
                        line: input[..i].bytes().filter(|&b| b == b'\n').count() + 1,
                        column: 1,
                        message: format!(
                            "nesting deeper than {MAX_NESTING} is refused: the reader's parser is recursive and a deeper form would overflow the stack (dl0.20 — fail-closed, not an abort)"
                        ),
                    });
                }
            }
            b']' | b'}' | b')' => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        i += 1;
    }
    Ok(())
}

fn is_effectively_empty(input: &str) -> bool {
    let mut rest = input;
    loop {
        rest = rest.trim_start();
        match rest.strip_prefix(';') {
            Some(after_comment) => {
                rest = match after_comment.split_once('\n') {
                    Some((_, tail)) => tail,
                    None => "",
                };
            }
            None => return rest.is_empty(),
        }
    }
}

fn refusal_from_error(input: &str, err: &clojure_reader::error::Error) -> Refusal {
    let (line, column) = err_position(input, err);
    let kind = match err.code {
        Code::HashMapDuplicateKey | Code::SetDuplicateKey => RefusalKind::DuplicateKey,
        _ => RefusalKind::ParseError,
    };
    Refusal { kind, line, column, message: format!("upstream parse error: {err:?}") }
}

fn err_position(input: &str, err: &clojure_reader::error::Error) -> (usize, usize) {
    if let (Some(line), Some(col)) = (err.line, err.column) {
        return (line, col);
    }
    position_at(input, err.ptr.unwrap_or(0))
}

/// 1-based line/column of the byte offset `ptr` in `input`.
fn position_at(input: &str, ptr: usize) -> (usize, usize) {
    let ptr = ptr.min(input.len());
    let prefix = &input[..ptr];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let column = match prefix.rfind('\n') {
        Some(nl) => prefix[nl + 1..].chars().count() + 1,
        None => prefix.chars().count() + 1,
    };
    (line, column)
}

fn span_start(span: Span) -> (usize, usize) {
    (span.0.line, span.0.column)
}

/// The whole-input contract: exactly one top-level form. Anything after it
/// except whitespace and `;` comments — including `#_` discards, fail-closed —
/// is refused.
fn reject_trailing(input: &str, reader: &mut SourceReader<'_>) -> Result<(), Refusal> {
    let mut rest = reader.remaining();
    loop {
        rest = rest.trim_start();
        match rest.strip_prefix(';') {
            Some(after) => {
                rest = match after.split_once('\n') {
                    Some((_, tail)) => tail,
                    None => "",
                };
            }
            None => break,
        }
    }
    if rest.is_empty() {
        return Ok(());
    }
    let (line, column) = position_at(input, input.len() - rest.len());
    Err(Refusal {
        kind: RefusalKind::Trailing,
        line,
        column,
        message: "more than one top-level form".into(),
    })
}

fn convert(input: &str, node: &clojure_reader::parse::Node<'_>) -> Result<Node, Refusal> {
    let (line, column) = span_start(node.span);
    let refuse = |message: String| Refusal {
        kind: RefusalKind::UnsupportedForm,
        line,
        column,
        message,
    };
    let value = match &node.kind {
        NodeKind::Nil => Value::Nil,
        NodeKind::Bool(b) => Value::Bool(*b),
        NodeKind::Int(i) => Value::Int(*i),
        NodeKind::Double(f) => {
            let f = f.0;
            if !f.is_finite() {
                return Err(refuse(format!("non-finite float {f} is not supported")));
            }
            Value::Float(f)
        }
        NodeKind::Str(s) => Value::Str((*s).to_owned()),
        NodeKind::Key(k) => Value::Keyword((*k).to_owned()),
        NodeKind::Symbol(s) => {
            // Upstream does not understand reader metadata and reads `^form`
            // as a symbol starting with `^`; detect and refuse (fail-closed).
            if s.starts_with('^') {
                return Err(refuse("reader metadata (^form) is not supported".into()));
            }
            Value::Symbol((*s).to_owned())
        }
        NodeKind::Vector(items, _) => Value::Vector(convert_each(input, items)?),
        NodeKind::Set(items, _) => {
            let nodes = convert_each(input, items)?;
            for (i, member) in nodes.iter().enumerate() {
                if nodes[..i].iter().any(|earlier| earlier.value == member.value) {
                    return Err(Refusal {
                        kind: RefusalKind::DuplicateKey,
                        line: member.line,
                        column: member.column,
                        message: "duplicate set member".into(),
                    });
                }
            }
            Value::Set(nodes)
        }
        NodeKind::Map(entries, _) => {
            let mut pairs = Vec::with_capacity(entries.len());
            for (k, v) in entries {
                let key = convert(input, k)?;
                if pairs.iter().any(|(existing, _): &(Node, Node)| existing.value == key.value) {
                    return Err(Refusal {
                        kind: RefusalKind::DuplicateKey,
                        line: key.line,
                        column: key.column,
                        message: "duplicate map key".into(),
                    });
                }
                pairs.push((key, convert(input, v)?));
            }
            Value::Map(pairs)
        }
        NodeKind::List(..) => {
            return Err(refuse("lists are not supported; use a vector".into()));
        }
        NodeKind::Char(c) => {
            return Err(refuse(format!("character literal \\{c} is not supported")));
        }
        NodeKind::Rational((n, d)) => {
            return Err(refuse(format!("ratio {n}/{d} is not supported")));
        }
        NodeKind::Tagged(tag, tag_span, payload) => {
            if *tag != "inst" && *tag != "uuid" {
                let (tag_line, tag_column) = span_start(*tag_span);
                return Err(Refusal {
                    kind: RefusalKind::UnsupportedForm,
                    line: tag_line,
                    column: tag_column,
                    message: format!("tag #{tag} is not in the allowlist (inst, uuid)"),
                });
            }
            Value::Tagged((*tag).to_owned(), Box::new(convert(input, payload)?))
        }
        // NodeKind is non_exhaustive; fail closed on any future upstream variant.
        _ => return Err(refuse("unsupported form".into())),
    };
    Ok(Node { value, line, column })
}

fn convert_each(
    input: &str,
    items: &[clojure_reader::parse::Node<'_>],
) -> Result<Vec<Node>, Refusal> {
    items.iter().map(|item| convert(input, item)).collect()
}
