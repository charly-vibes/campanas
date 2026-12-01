//! EDN value model — the data type the external reader crate (campanas-823)
//! must produce. This crate owns the model; the reader owns text → Value.
//!
//! Subset contract (design §EDN reader): the reader REFUSES, never coerces,
//! ratios / bigint / bigdecimal / ^metadata / unknown tags — so a Value that
//! exists here is always faithfully comparable. Floats are stored as raw bits
//! (reader refuses NaN); float equality is bit equality.

use std::collections::{BTreeMap, BTreeSet};

/// An EDN symbol or keyword name, optionally namespaced (`:ns/name`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sym {
    pub ns: Option<String>,
    pub name: String,
}

impl Sym {
    /// Parse `:ns/name`, `:name`, `name`. A leading `:` makes it a keyword
    /// (represented the same; callers distinguish via `Value` variant).
    pub fn parse(s: &str) -> Sym {
        let s = s.strip_prefix(':').unwrap_or(s);
        match s.split_once('/') {
            Some((ns, name)) => Sym {
                ns: Some(ns.to_string()),
                name: name.to_string(),
            },
            None => Sym {
                ns: None,
                name: s.to_string(),
            },
        }
    }

    pub fn kw(name: &str) -> Sym {
        Sym::parse(name)
    }
}

/// An EDN value from the supported subset.
///
/// Deliberately NOT `#[non_exhaustive]` (2nd RO5U pass): adding a variant
/// must break the reader wrapper's exhaustive match — that compile break
/// is the forced audit trail for widening the reader contract.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    /// IEEE-754 bits; the reader refuses NaN, so bits are total-ordered keys.
    FloatBits(u64),
    Str(String),
    Keyword(Sym),
    Symbol(Sym),
    Vector(Vec<Value>),
    Map(BTreeMap<Value, Value>),
    Set(BTreeSet<Value>),
    Tagged { tag: Sym, value: Box<Value> },
}

impl Value {
    pub fn k(name: &str) -> Value {
        Value::Keyword(Sym::kw(name))
    }

    /// Reference semantics (2nd RO5U pass): schema references compare by
    /// `Sym` — namespace-blind and keyword/symbol-blind. A namespaced table
    /// key (`:ns/name`) will NOT match a bare reference (`:name`).
    pub fn as_sym(&self) -> Option<&Sym> {
        match self {
            Value::Keyword(s) | Value::Symbol(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_vector(&self) -> Option<&[Value]> {
        match self {
            Value::Vector(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&BTreeMap<Value, Value>> {
        match self {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Map lookup by keyword name, ignoring namespace (schema keys are
    /// written unnamespaced).
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_map()?
            .get(&Value::Keyword(Sym::kw(key)))
    }
}

/// Non-structural helpers used by tests to build EDN literals in Rust.
pub fn k(name: &str) -> Value {
    Value::k(name)
}

pub fn map(entries: Vec<(Value, Value)>) -> Value {
    Value::Map(entries.into_iter().collect())
}

pub fn vec(items: Vec<Value>) -> Value {
    Value::Vector(items)
}

pub fn set(items: Vec<Value>) -> Value {
    Value::Set(items.into_iter().collect())
}
