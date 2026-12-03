//! EDN value model — the data type the external reader crate (campanas-823)
//! must produce. This crate owns the model; the reader owns text → Value.
//!
//! Subset contract (design §EDN reader): the reader REFUSES, never coerces,
//! ratios / bigint / bigdecimal / ^metadata / unknown tags — so a Value that
//! exists here is always faithfully comparable. Floats are stored as raw bits
//! (reader refuses NaN); float equality is bit equality.
//!
//! Spans (design §EDN reader, campanas-7se): every value parsed from text
//! carries the reader span (1-based line/column) where its form starts, so
//! refusals can name machine, invariant, *and* file:line. Fixture-built
//! values carry no span (`Option::None`) — refusals on them degrade
//! gracefully: the stderr line keeps its shape and simply names no origin.

use std::cmp::Ordering;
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

/// Reader origin: the 1-based line/column where a parsed form starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub line: usize,
    pub column: usize,
}

/// An EDN value from the supported subset.
///
/// Deliberately NOT `#[non_exhaustive]` (2nd RO5U pass): adding a variant
/// must break the reader wrapper's exhaustive match — that compile break
/// is the forced audit trail for widening the reader contract.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValueKind {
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

/// An EDN value plus, for parsed input, the reader span it came from.
///
/// Equality and ordering compare ONLY the kind — spans annotate, never
/// distinguish: a declared set and its extracted twin must compare equal
/// even though they were read from different files, and map/set keys keep
/// one identity regardless of where in the text they were written.
#[derive(Clone, Debug)]
pub struct Value {
    pub kind: ValueKind,
    pub span: Option<Span>,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}
impl Eq for Value {}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> Ordering {
        self.kind.cmp(&other.kind)
    }
}

impl Value {
    /// A fixture-built value: no reader origin (refusals name no file:line).
    pub fn bare(kind: ValueKind) -> Value {
        Value { kind, span: None }
    }

    /// A parsed value: carries the reader span it came from.
    pub fn at(span: Span, kind: ValueKind) -> Value {
        Value { kind, span: Some(span) }
    }

    // --- fixture constructors (span-less) --------------------------------
    //
    // Named like the ValueKind variants they wrap so fixture code reads as
    // EDN literals; every one produces `span: None`. Parsed input — the
    // only span-bearing source — is built exclusively by `read`/`Value::at`.

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Nil() -> Value {
        Value::bare(ValueKind::Nil)
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Bool(b: bool) -> Value {
        Value::bare(ValueKind::Bool(b))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Int(i: i64) -> Value {
        Value::bare(ValueKind::Int(i))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn FloatBits(bits: u64) -> Value {
        Value::bare(ValueKind::FloatBits(bits))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Str(s: String) -> Value {
        Value::bare(ValueKind::Str(s))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Keyword(s: Sym) -> Value {
        Value::bare(ValueKind::Keyword(s))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Symbol(s: Sym) -> Value {
        Value::bare(ValueKind::Symbol(s))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Vector(v: Vec<Value>) -> Value {
        Value::bare(ValueKind::Vector(v))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Map(m: BTreeMap<Value, Value>) -> Value {
        Value::bare(ValueKind::Map(m))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Set(s: BTreeSet<Value>) -> Value {
        Value::bare(ValueKind::Set(s))
    }

    #[allow(non_snake_case)] // constructor facade mirrors the wrapped variants
    pub fn Tagged(tag: Sym, value: Box<Value>) -> Value {
        Value::bare(ValueKind::Tagged { tag, value })
    }

    pub fn k(name: &str) -> Value {
        Value::Keyword(Sym::kw(name))
    }

    /// Reference semantics (2nd RO5U pass): schema references compare by
    /// `Sym` — namespace-blind and keyword/symbol-blind. A namespaced table
    /// key (`:ns/name`) will NOT match a bare reference (`:name`).
    pub fn as_sym(&self) -> Option<&Sym> {
        match &self.kind {
            ValueKind::Keyword(s) | ValueKind::Symbol(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match &self.kind {
            ValueKind::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_vector(&self) -> Option<&[Value]> {
        match &self.kind {
            ValueKind::Vector(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&BTreeMap<Value, Value>> {
        match &self.kind {
            ValueKind::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Map lookup by keyword name, ignoring namespace (schema keys are
    /// written unnamespaced).
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_map()?.get(&Value::Keyword(Sym::kw(key)))
    }

    /// Render as EDN text (P2, campanas-51x): the CLI's stdout contract is
    /// the verdict as EDN data, so the value model owns its serialization.
    /// Deterministic: map/set entries iterate in Ord order (BTree). Strings
    /// escape the two characters EDN requires escaped (`\` and `"`).
    pub fn to_edn(&self) -> String {
        match &self.kind {
            ValueKind::Nil => "nil".into(),
            ValueKind::Bool(b) => b.to_string(),
            ValueKind::Int(i) => i.to_string(),
            ValueKind::FloatBits(bits) => format!("{:?}", f64::from_bits(*bits)),
            ValueKind::Str(s) => {
                let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{escaped}\"")
            }
            ValueKind::Keyword(s) => format!(":{}", sym_to_edn(s)),
            ValueKind::Symbol(s) => sym_to_edn(s),
            ValueKind::Vector(v) => {
                let items: Vec<String> = v.iter().map(|x| x.to_edn()).collect();
                format!("[{}]", items.join(" "))
            }
            ValueKind::Map(m) => {
                let entries: Vec<String> =
                    m.iter().map(|(k, v)| format!("{} {}", k.to_edn(), v.to_edn())).collect();
                format!("{{{}}}", entries.join(" "))
            }
            ValueKind::Set(s) => {
                let items: Vec<String> = s.iter().map(|x| x.to_edn()).collect();
                format!("#{{{}}}", items.join(" "))
            }
            ValueKind::Tagged { tag, value } => format!("#{} {}", sym_to_edn(tag), value.to_edn()),
        }
    }
}

/// Sym rendering shared by keywords and symbols: `ns/name` or `name`.
fn sym_to_edn(s: &Sym) -> String {
    match &s.ns {
        Some(ns) => format!("{}/{}", ns, s.name),
        None => s.name.clone(),
    }
}

/// Non-structural helpers used by tests to build EDN literals in Rust.
/// All fixture-built values carry no span (None origin) — see the module
/// doc: refusals on them degrade gracefully.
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
