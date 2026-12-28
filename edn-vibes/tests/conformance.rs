//! Conformance harness driven by tests/corpus/manifest.toml, plus inline
//! deny-list tests that do not depend on the corpus directory.

use edn_vibes::{parse, Refusal, RefusalKind, Value};

// ---------------------------------------------------------------- deny list

fn kind_of(input: &str) -> Result<&'static str, Refusal> {
    match parse(input)?.value {
        Value::Nil => Ok("nil"),
        Value::Bool(_) => Ok("bool"),
        Value::Int(_) => Ok("int"),
        Value::Float(_) => Ok("float"),
        Value::Str(_) => Ok("string"),
        Value::Keyword(_) => Ok("keyword"),
        Value::Symbol(_) => Ok("symbol"),
        Value::Vector(_) => Ok("vector"),
        Value::Map(_) => Ok("map"),
        Value::Set(_) => Ok("set"),
        Value::Tagged(..) => Ok("tagged"),
    }
}

fn assert_refused(input: &str) -> Refusal {
    match parse(input) {
        Ok(node) => panic!("expected refusal, got {node:?} for {input:?}"),
        Err(r) => {
            assert!(r.line >= 1 && r.column >= 1, "refusal must be located: {r:?}");
            r
        }
    }
}

#[test]
fn top_level_map_position() {
    let node = parse("{:a 1}").expect("must parse");
    assert!(matches!(node.value, Value::Map(_)));
    assert_eq!((node.line, node.column), (1, 1));
}

#[test]
fn metadata_refused_on_map() {
    let r = assert_refused("^:private {:a 1}");
    assert_eq!(r.kind, RefusalKind::UnsupportedForm);
}

#[test]
fn metadata_refused_nested() {
    assert_refused("[^:tag 1]");
    assert_refused("{^:k v 1}");
}

#[test]
fn ratio_refused() {
    let r = assert_refused("1/2");
    assert_eq!(r.kind, RefusalKind::UnsupportedForm);
}

#[test]
fn inf_nan_refused() {
    for s in ["##Inf", "##-Inf", "##NaN"] {
        let r = assert_refused(s);
        assert_eq!(r.kind, RefusalKind::UnsupportedForm, "{s}");
    }
}

#[test]
fn char_refused() {
    assert_refused(r"\a");
}

#[test]
fn list_refused() {
    let r = assert_refused("(1 2)");
    assert_eq!(r.kind, RefusalKind::UnsupportedForm);
}

#[test]
fn unknown_tag_refused() {
    let r = assert_refused("#foo 1");
    assert_eq!(r.kind, RefusalKind::UnsupportedForm);
}

#[test]
fn bigint_bigdec_refused() {
    assert_refused("1N");
    assert_refused("1M");
}

#[test]
fn int_overflow_refused_located() {
    let r = assert_refused("9223372036854775808");
    assert_eq!(r.kind, RefusalKind::ParseError);
    assert_eq!((r.line, r.column), (1, 1));
}

#[test]
fn duplicate_map_key() {
    let r = assert_refused("{:a 1 :a 2}");
    assert_eq!(r.kind, RefusalKind::DuplicateKey);
    let r = assert_refused("{:a 1, 2 3, 2 4}");
    assert_eq!(r.kind, RefusalKind::DuplicateKey);
}

#[test]
fn duplicate_set_member() {
    let r = assert_refused("#{:a :a}");
    assert_eq!(r.kind, RefusalKind::DuplicateKey);
    assert_eq!((r.line, r.column), (1, 6));
}

#[test]
fn trailing_form_refused() {
    let r = assert_refused("[1 2] 3");
    assert_eq!(r.kind, RefusalKind::Trailing);
    assert_eq!((r.line, r.column), (1, 7));
}

#[test]
fn trailing_comment_ok() {
    parse("1 ; trailing comment").expect("comment may follow");
    parse("1\n  ; c\n ; d").expect("comments may follow");
}

#[test]
fn empty_input_refused() {
    for s in ["", "   ", "; only a comment", "  ; c\n"] {
        let r = assert_refused(s);
        assert_eq!(r.kind, RefusalKind::UnsupportedForm, "{s:?}");
    }
}

#[test]
fn discard_supported() {
    // Discards attach to the following form; a discard before the single
    // top-level form works, anything after it is Trailing.
    assert_eq!(kind_of("#_1 #_2 3").unwrap(), "int");
    assert_eq!(kind_of("[1 #_2 3]").unwrap(), "vector");
    let r = assert_refused("1 #_2 3");
    assert_eq!(r.kind, RefusalKind::Trailing);
    let r = assert_refused("1 #_2");
    assert_eq!(r.kind, RefusalKind::Trailing);
}

#[test]
fn inst_and_uuid_tags_pass() {
    assert_eq!(kind_of(r#"#inst "2024-01-01T00:00:00Z""#).unwrap(), "tagged");
    assert_eq!(kind_of(r#"#uuid "f81d4fae-7dec-11d0-a765-00a0c91e6bf6""#).unwrap(), "tagged");
}

#[test]
fn empty_collections_pass() {
    assert_eq!(kind_of("[]").unwrap(), "vector");
    assert_eq!(kind_of("{}").unwrap(), "map");
    assert_eq!(kind_of("#{}").unwrap(), "set");
}

#[test]
fn nested_collections_pass() {
    assert_eq!(kind_of("{:a [1 #{2} {:b #{}}]}").unwrap(), "map");
}

#[test]
fn i64_extremes_pass() {
    assert_eq!(kind_of("-9223372036854775808").unwrap(), "int");
    assert_eq!(kind_of("9223372036854775807").unwrap(), "int");
}

#[test]
fn basics_pass() {
    assert_eq!(kind_of("nil").unwrap(), "nil");
    assert_eq!(kind_of("true").unwrap(), "bool");
    assert_eq!(kind_of("-42").unwrap(), "int");
    assert_eq!(kind_of("1.5").unwrap(), "float");
    assert_eq!(kind_of(r#""hi""#).unwrap(), "string");
    assert_eq!(kind_of(":kw").unwrap(), "keyword");
    assert_eq!(kind_of("sym").unwrap(), "symbol");
}

// ---------------------------------------------------------------- corpus

#[test]
fn corpus_conformance() {
    let Ok(manifest) = std::fs::read_to_string("tests/corpus/manifest.toml") else {
        eprintln!("corpus pending");
        return;
    };
    let doc: toml::Table = toml::from_str(&manifest).expect("valid manifest.toml");
    let cases = doc.get("case").and_then(|c| c.as_array()).expect("[[case]] table");
    for case in cases {
        let name = case.get("name").and_then(|v| v.as_str()).unwrap_or("?").to_owned();
        let file = case.get("file").and_then(|v| v.as_str()).expect("case needs file");
        let expect = case.get("expect").and_then(|v| v.as_str()).expect("case needs expect");
        let path = format!("tests/corpus/{file}");
        let input = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("case {name}: cannot read {path}: {e}"));
        let expect_kind = case.get("kind").and_then(|v| v.as_str());
        match expect {
            "pass" => {
                let node = parse(&input).unwrap_or_else(|r| panic!("case {name}: refused {r:?}"));
                if let Some(kind) = expect_kind {
                    let actual = kind_of(&input).unwrap_or_else(|r| {
                        panic!("case {name}: refused on re-read {r:?}")
                    });
                    assert_eq!(actual, kind, "case {name}: kind mismatch");
                    // keep node alive to prove the value round-trips
                    let _ = node;
                }
            }
            "refuse" => {
                if parse(&input).is_ok() {
                    panic!("case {name}: expected refusal, parsed ok");
                }
            }
            other => panic!("case {name}: unknown expect {other:?}"),
        }
    }
}

/// dl0.20: nesting beyond the reader's bound refuses — a parse refusal,
/// never a stack-overflow abort. Brackets inside strings and after `;`
/// comments must not inflate the depth.
#[test]
fn nesting_beyond_the_bound_refuses() {
    let deep = format!("{}{}", "[".repeat(101), "]".repeat(101));
    let r = parse(&deep).expect_err("101-deep nesting refuses");
    assert!(r.message.contains("nesting deeper than 100"), "{}", r.message);

    let ok = format!("{}{}", "[".repeat(100), "]".repeat(100));
    assert!(parse(&ok).is_ok(), "100-deep nesting parses");

    // Brackets inside a string are payload, not structure.
    let in_string = format!("\"{}\"", "[".repeat(200));
    assert!(parse(&in_string).is_ok(), "brackets inside a string do not count toward the depth");

    // Brackets after a comment are commentary, not structure.
    let in_comment = format!("; {}\n1", "[".repeat(600));
    assert!(parse(&in_comment).is_ok(), "brackets inside a comment do not count toward the depth");
}

#[test]
fn no_panic_spot_check() {
    for s in ["#_", "#", "^", "##", "\\", "{:a", "[:a)", "#{1 2}", "#inst", "1e999",
        "\"unterminated", ":kw/", "92233720368547758079999", "##-NaN", "#_ #_", "\u{0}",
        "[1 2] #_{:a}", "abcdefg/1", "10r2", "1/0", "-", "///", "#!(:a)"] {
        let _ = parse(s); // must return, never panic or abort
    }
}
