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

use crate::value::{Sym, Value};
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

/// Parse EDN text into the checker's value model.
pub fn read(input: &str) -> Result<Value, ReadError> {
    let node = edn_vibes::parse(input).map_err(|r| ReadError {
        kind: format!("{:?}", r.kind),
        line: r.line,
        column: r.column,
        message: r.message,
    })?;
    map_value(&node.value)
}

fn sym(s: &str) -> Sym {
    // Sym::parse accepts a leading `:` and splits the namespace at the
    // first `/` — exactly the reader's keyword/symbol string shape.
    Sym::parse(s)
}

fn map_value(v: &edn_vibes::Value) -> Result<Value, ReadError> {
    match v {
        edn_vibes::Value::Nil => Ok(Value::Nil),
        edn_vibes::Value::Bool(b) => Ok(Value::Bool(*b)),
        edn_vibes::Value::Int(i) => Ok(Value::Int(*i)),
        edn_vibes::Value::Float(f) => Ok(Value::FloatBits(f.to_bits())),
        edn_vibes::Value::Str(s) => Ok(Value::Str(s.clone())),
        edn_vibes::Value::Keyword(s) => Ok(Value::Keyword(sym(s))),
        edn_vibes::Value::Symbol(s) => Ok(Value::Symbol(sym(s))),
        edn_vibes::Value::Vector(nodes) => {
            nodes.iter().map(|n| map_value(&n.value)).collect::<Result<Vec<_>, _>>().map(Value::Vector)
        }
        // Duplicate keys are already refused upstream by the reader, so a
        // BTreeMap here loses nothing.
        edn_vibes::Value::Map(pairs) => {
            let mut m = BTreeMap::new();
            for (k, v) in pairs {
                m.insert(map_value(&k.value)?, map_value(&v.value)?);
            }
            Ok(Value::Map(m))
        }
        edn_vibes::Value::Set(nodes) => {
            let mut s = BTreeSet::new();
            for n in nodes {
                s.insert(map_value(&n.value)?);
            }
            Ok(Value::Set(s))
        }
        edn_vibes::Value::Tagged(tag, node) => Ok(Value::Tagged {
            tag: sym(tag),
            value: Box::new(map_value(&node.value)?),
        }),
    }
}
