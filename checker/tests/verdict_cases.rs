//! Runs `fixtures/verdict_cases.edn`: false proceeds and false refusals over
//! one corpus of small changes to declarations that proceed.
//!
//! Known-wrong cases carry `:gap true`. The suite stays green while gaps are
//! open, fails on any new wrong verdict, and fails when a gap is fixed but
//! still marked. Print the report with:
//! `cargo test -p campanas-checker --test verdict_cases -- --nocapture`

use campanas_checker::compare::evaluate;
use campanas_checker::read::read;
use campanas_checker::schema::{validate_declaration, validate_table};
use campanas_checker::value::{Value, ValueKind};
use campanas_checker::verdict::{schema_refusal, Verdict};
use std::collections::BTreeSet;

fn load(name: &str) -> Value {
    let path = format!("{}/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    read(&text).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}

fn text<'a>(case: &'a Value, key: &str) -> Option<&'a str> {
    case.get(key).and_then(Value::as_str)
}

fn keyword<'a>(case: &'a Value, key: &str) -> Option<&'a str> {
    case.get(key).and_then(Value::as_sym).map(|s| s.name.as_str())
}

/// Set, append or remove the value at `path`. A path that does not resolve
/// panics: a change that misses its target would test the unchanged base.
fn apply(target: &mut Value, path: &[Value], new: &Value) {
    let (step, rest) = path.split_first().expect("a change path is never empty");
    let remove = *new == Value::k("case/remove");
    match &mut target.kind {
        ValueKind::Map(entries) if rest.is_empty() && remove => {
            entries.remove(step).unwrap_or_else(|| panic!("nothing to remove at {step:?}"));
        }
        ValueKind::Map(entries) if rest.is_empty() => {
            entries.insert(step.clone(), new.clone());
        }
        ValueKind::Map(entries) => {
            let next = entries.get_mut(step).unwrap_or_else(|| panic!("no entry at {step:?}"));
            apply(next, rest, new);
        }
        ValueKind::Vector(items) => {
            let ValueKind::Int(i) = step.kind else { panic!("vector step {step:?} is not an index") };
            let i = usize::try_from(i).expect("vector index is not negative");
            if !rest.is_empty() {
                apply(&mut items[i], rest, new);
            } else if remove {
                items.remove(i);
            } else if i == items.len() {
                items.push(new.clone());
            } else {
                items[i] = new.clone();
            }
        }
        other => panic!("cannot step {step:?} into {other:?}"),
    }
}

/// Same order as the CLI: table, declaration, then evaluation.
fn check(table: &Value, declaration: &Value, bundle: &Value, reference_time: Option<&str>) -> Verdict {
    let table = match validate_table(table) {
        Ok(t) => t,
        Err(r) => return Verdict::Refuse(schema_refusal(r.detail, r.predicate, None)),
    };
    if let Err(r) = validate_declaration(declaration, &table) {
        return Verdict::Refuse(schema_refusal(r.detail, r.predicate, None));
    }
    evaluate(declaration, &table, bundle, reference_time)
}

/// `None` when the verdict is right, otherwise what is wrong with it.
fn problem(case: &Value, verdict: &Verdict) -> Option<String> {
    let detail = match verdict {
        Verdict::Proceed { .. } => String::new(),
        Verdict::Refuse(r) => r.detail.clone(),
    };
    match (keyword(case, "expect"), verdict) {
        (Some("refuse"), Verdict::Proceed { .. }) => return Some("FALSE PROCEED".into()),
        (Some("proceed"), Verdict::Refuse(_)) => return Some(format!("FALSE REFUSAL: {detail}")),
        (Some("refuse"), _) | (Some("proceed"), _) => {}
        (other, _) => panic!("unknown :expect {other:?}"),
    }
    let hidden = text(case, "hide")?;
    (verdict.to_edn().contains(hidden) || detail.contains(hidden)).then(|| "LEAK".into())
}

#[test]
fn verdict_cases_match_or_are_marked_gaps() {
    let corpus = load("tests/fixtures/verdict_cases.edn");
    let table = load("table.edn");
    let bases = corpus.get("bases").expect(":bases");
    let cases = corpus.get("cases").and_then(Value::as_vector).expect(":cases");

    let mut ids = BTreeSet::new();
    let mut failures = Vec::new();
    let (mut proceeds, mut refusals, mut leaks) = (0, 0, 0);
    let (mut should_refuse, mut should_proceed, mut pending) = (0, 0, 0);

    for case in cases {
        let id = text(case, "id").expect("every case has an :id");
        assert!(ids.insert(id), "duplicate case id {id}");
        if let Some(input) = keyword(case, "needs") {
            assert!(
                text(case, "ticket").is_some(),
                "{id}: :needs without a :ticket — name the enabler"
            );
            println!("PENDING {id}: needs :{input}");
            pending += 1;
            continue;
        }
        let base = bases
            .get(keyword(case, "base").expect(":base"))
            .unwrap_or_else(|| panic!("{id}: unknown :base"));
        let mut input = base.clone();
        // dl0.1: the corpus exercises the bundle-age rule before the
        // canonical table opts in (task 2.7 — adopters flip via their own
        // sequencing), so the runner adds :max-bundle-age PT1H to the
        // canonical table for every case. All base-bundle entries are
        // within ten minutes of the bases' :caller-time.
        let mut table = table.clone();
        apply(&mut table, &[Value::k("max-bundle-age")], &Value::Str("PT1H".into()));
        apply(&mut input, &[Value::k("table")], &table);
        for change in case.get("change").and_then(Value::as_vector).expect(":change") {
            let [path, value] = change.as_vector().expect("a change is a vector") else {
                panic!("{id}: a change is [path value]")
            };
            apply(&mut input, path.as_vector().expect("a path is a vector"), value);
        }
        match keyword(case, "expect") {
            Some("refuse") => should_refuse += 1,
            _ => should_proceed += 1,
        }

        let part = |key| input.get(key).expect("table, declaration and bundle");
        // The caller's reference moment: the case's own :at (the woken
        // time cases carry one) or the base's :caller-time. A bundle's own
        // :reference-time is never authoritative (dl0.1).
        let caller_time = case
            .get("at")
            .and_then(|v| v.as_str())
            .or_else(|| input.get("caller-time").and_then(|v| v.as_str()));
        let found = problem(case, &check(part("table"), part("declaration"), part("bundle"), caller_time));
        let gap = case.get("gap") == Some(&Value::Bool(true));
        if let Some(p) = &found {
            match p.as_str() {
                "FALSE PROCEED" => proceeds += 1,
                "LEAK" => leaks += 1,
                _ => refusals += 1,
            }
            println!("{} {id} [{}]: {p}", if gap { "GAP    " } else { "FAIL   " }, text(case, "ticket").unwrap_or("no ticket"));
        }
        match (found, gap) {
            (Some(p), false) => failures.push(format!("{id}: {p}")),
            (None, true) => failures.push(format!("{id}: now passes, remove :gap")),
            _ => {}
        }
    }

    println!(
        "\nfalse proceeds {proceeds}/{should_refuse}, leaks {leaks}/{should_refuse}, \
         false refusals {refusals}/{should_proceed}, pending {pending}"
    );

    // The corpus pins its own baseline (campanas-dl0.16): the report must
    // reproduce it exactly. A drift means cases changed — re-measure and
    // update `:baseline` in the same commit.
    let baseline = corpus
        .get("baseline")
        .unwrap_or_else(|| panic!("corpus carries :baseline"));
    let count = |key: &str| -> i64 {
        match baseline.get(key).map(|v| &v.kind) {
            Some(ValueKind::Int(i)) => *i,
            other => panic!(":baseline {key} must be an integer, got {other:?}"),
        }
    };
    assert_eq!(
        (proceeds, should_refuse, leaks, refusals, should_proceed, pending),
        (
            count("false-proceeds"),
            count("should-refuse"),
            count("leaks"),
            count("false-refusals"),
            count("should-proceed"),
            count("pending")
        ),
        "corpus drifted from :baseline — re-measure and update :baseline in the same commit"
    );

    assert!(failures.is_empty(), "{} unexpected:\n{}", failures.len(), failures.join("\n"));
}
