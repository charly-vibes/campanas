//! Public value and refusal types.

/// A parsed EDN form with the 1-based position where it starts.
#[derive(Debug)]
pub struct Node {
    pub value: Value,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Keyword(String),
    Symbol(String),
    Vector(Vec<Node>),
    Map(Vec<(Node, Node)>),
    Set(Vec<Node>),
    /// Tagged literal; tag is restricted to the allowlist ("inst", "uuid").
    Tagged(String, Box<Node>),
}

// Structural equality is used for duplicate-key detection.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        use Value::*;
        match (self, other) {
            (Nil, Nil) => true,
            (Bool(a), Bool(b)) => a == b,
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a == b,
            (Str(a), Str(b)) => a == b,
            (Keyword(a), Keyword(b)) => a == b,
            (Symbol(a), Symbol(b)) => a == b,
            (Vector(a), Vector(b)) | (Set(a), Set(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b).all(|(x, y)| x.value == y.value)
            }
            (Map(a), Map(b)) => {
                a.len() == b.len()
                    && a.iter().zip(b).all(|((xk, xv), (yk, yv))| {
                        xk.value == yk.value && xv.value == yv.value
                    })
            }
            (Tagged(a, ax), Tagged(b, bx)) => a == b && ax.value == bx.value,
            _ => false,
        }
    }
}

/// Why an input was refused. Every refusal carries the 1-based position of the
/// offending form.
#[derive(Debug)]
pub struct Refusal {
    pub kind: RefusalKind,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RefusalKind {
    UnsupportedForm,
    ParseError,
    DuplicateKey,
    Trailing,
}
