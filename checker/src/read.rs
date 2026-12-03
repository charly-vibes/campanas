//! Text → Value mapping (campanas-823 P1): parse EDN text with the external
//! reader crate (`edn_vibes`) and map onto the checker's `value::Value`
//! model. The reader REFUSES (never coerces) everything outside the subset
//! contract; this module is a pure mapping — every `edn_vibes::Value`
//! variant is matched exhaustively so a widened reader contract breaks this
//! compile (that audit trail is the point; `value::Value` is deliberately
//! NOT `#[non_exhaustive]` for the same reason).
//!
//! A parse refusal is an `Err(ReadError)` carrying the reader's 1-based
//! line/column — never a panic.
//!
//! Spans (campanas-7se): every parsed node carries the 1-based position
//! where its form starts, and `read` attaches it to the mapped `Value` —
//! so refusals downstream can name machine, invariant, and file:line. The
//! origin FILENAME lives with the CLI (this module sees text only); the
//! `read` signature is unchanged.

use crate::value::{Span, Sym, Value, ValueKind};
use std::collections::{BTreeMap, BTreeSet};

/// Why the reader refused, plus the 1-based position of the offending form.
/// `kind` is a stable label (Debug of `edn_vibes::RefusalKind`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadError {
    pub kind: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "read refused at {}:{} [{}]: {}",
            self.line, self.column, self.kind, self.message
        )
    }
}

/// Parse EDN text into the checker's value model; every mapped value
/// carries the reader span of the form it came from.
pub fn read(input: &str) -> Result<Value, ReadError> {
    let node = edn_vibes::parse(input).map_err(|r| ReadError {
        kind: format!("{:?}", r.kind),
        line: r.line,
        column: r.column,
        message: r.message,
    })?;
    map_node(&node)
}

fn sym(s: &str) -> Sym {
    // Sym::parse accepts a leading `:` and splits the namespace at the
    // first `/` — exactly the reader's keyword/symbol string shape.
    Sym::parse(s)
}

/// Map one reader node: its position becomes the value's span, its kind
/// maps onto the checker's model.
fn map_node(node: &edn_vibes::Node) -> Result<Value, ReadError> {
    let span = Span { line: node.line, column: node.column };
    let kind = match &node.value {
        edn_vibes::Value::Nil => ValueKind::Nil,
        edn_vibes::Value::Bool(b) => ValueKind::Bool(*b),
        edn_vibes::Value::Int(i) => ValueKind::Int(*i),
        edn_vibes::Value::Float(f) => ValueKind::FloatBits(f.to_bits()),
        edn_vibes::Value::Str(s) => ValueKind::Str(s.clone()),
        edn_vibes::Value::Keyword(s) => ValueKind::Keyword(sym(s)),
        edn_vibes::Value::Symbol(s) => ValueKind::Symbol(sym(s)),
        edn_vibes::Value::Vector(nodes) => {
            ValueKind::Vector(nodes.iter().map(map_node).collect::<Result<Vec<_>, _>>()?)
        }
        // Duplicate keys are already refused upstream by the reader, so a
        // BTreeMap here loses nothing.
        edn_vibes::Value::Map(pairs) => {
            let mut m = BTreeMap::new();
            for (k, v) in pairs {
                m.insert(map_node(k)?, map_node(v)?);
            }
            ValueKind::Map(m)
        }
        edn_vibes::Value::Set(nodes) => {
            let mut s = BTreeSet::new();
            for n in nodes {
                s.insert(map_node(n)?);
            }
            ValueKind::Set(s)
        }
        edn_vibes::Value::Tagged(tag, node) => ValueKind::Tagged {
            tag: sym(tag),
            value: Box::new(map_node(node)?),
        },
    };
    Ok(Value::at(span, kind))
}
