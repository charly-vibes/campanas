//! `campanas check [--table <path>] --declaration <path> [--extraction <path>]`
//!
//! The one binary call (design §CLI contract). Inputs are EDN files; the
//! checker reads nothing else — purity by construction (no env, no clock,
//! no host access). The lib is pure; this binary is the only place files
//! are opened.
//!
//! - Exit 0 = proceed; 1 = refuse (parse errors included — a parse error
//!   yields a refusal verdict, not a panic); 2 = usage error (bad flags,
//!   missing file — not a verdict).
//! - stdout: the verdict as EDN data, exactly the §Core verdict shapes.
//! - stderr: one human-readable line naming machine, invariant, and what
//!   was compared (plus the reader's line:column for read refusals);
//!   nothing on proceed. On refusal the line carries the reader origin as
//!   `<file>:<line>` — the binary owns the filenames (the reader sees text
//!   only): it maps each verdict origin's Input to the path it opened.
//!   Origins with no file (fixture-built values, the synthetic bundle when
//!   `--extraction` is absent) degrade gracefully: no suffix, no bogus span.
//! - `--table` defaults to the canonical artifact `checker/table.edn`.
//!   An absent `--extraction` means every extracted surface is unknown,
//!   which refuses via default-safety (fail-closed, not a crash).
//! - Touchpoints (justfile, lefthook, hqy harness) must propagate the exit
//!   code — an invocation that swallows a nonzero exit is the B6
//!   anti-pattern in the plumbing and is itself an inv-11 finding at
//!   adoption.

use campanas_checker::compare::evaluate;
use campanas_checker::liveness::{barrier_order_cycles, BarrierCycle};
use campanas_checker::read::{read, ReadError};
use campanas_checker::schema::{validate_declaration, validate_table, PredicateClass};
use campanas_checker::value::Span;
use campanas_checker::verdict::{read_refusal, schema_refusal, Input, Origin, RefusalVerdict, Verdict};

const USAGE: &str = "usage: campanas check [--table <path>] --declaration <path> [--extraction <path>] [--reference-time <RFC3339>]";

const HELP: &str = "\
campanas — admission-safety checker for deployment declarations

usage:
  campanas check [--table <path>] --declaration <path> [--extraction <path>]
                 [--reference-time <RFC3339>]
  campanas --help | --version

inputs:
  --table            machine table (default: the embedded canonical table,
                     checker/table.edn at build time)
  --declaration      the operation, its risk class and its barriers (required)
  --extraction       evidence bundle observed on the host (optional: absent
                     means every surface is unknown, which refuses fail-closed)
  --reference-time   the caller's declared \"now\" (RFC3339); the only time
                     input — the checker never reads a clock. Required where
                     the table declares :max-bundle-age or a freshness
                     precondition runs.

exit codes: 0 proceed, 1 refuse (verdict on stdout as EDN, one human-readable
line on stderr), 2 usage error. Refusing before any mutation is the point.";

/// dl0.24: the canonical table embedded at build time (the same file the
/// repo ships); the default `--table` works from any directory.
const CANONICAL_TABLE: &str = include_str!("../../table.edn");

/// The three input paths the CLI opened — the filename half of every
/// `<file>:<line>` origin on stderr.
struct Paths {
    table: String,
    declaration: String,
    extraction: Option<String>,
}

impl Paths {
    fn file(&self, input: Input) -> Option<&str> {
        match input {
            Input::Table => Some(&self.table),
            Input::Declaration => Some(&self.declaration),
            Input::Extraction => self.extraction.as_deref(),
        }
    }

    /// The stderr origin suffix: ` <file>:<line>` for origins the CLI can
    /// name; empty when the offending value carries no span (fixture-built)
    /// or came from an input with no file (the absent-bundle default).
    fn suffix(&self, origin: Option<Origin>) -> String {
        let Some(o) = origin else { return String::new() };
        let Some(f) = self.file(o.input) else { return String::new() };
        let line = o.span.line.to_string();
        format!(" {}:{}", f, line)
    }
}

/// A read refusal's origin: the input being read plus the reader's own
/// error position.
fn read_origin(input: Input, e: &ReadError) -> Option<Origin> {
    Some(Origin { input, span: Span { line: e.line, column: e.column } })
}

/// A schema refusal's origin: the input being validated plus the offending
/// value's reader span (None for fixture-built values).
fn schema_origin(input: Input, origin: Option<Span>) -> Option<Origin> {
    origin.map(|span| Origin { input, span })
}

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let argv: Vec<String> = std::env::args().collect();
    // dl0.23: --help and --version are contract, not usage errors.
    if argv.len() >= 2 && (argv[1] == "--help" || argv[1] == "-h") {
        println!("{}", HELP);
        return 0;
    }
    if argv.len() >= 2 && (argv[1] == "--version" || argv[1] == "-V") {
        println!("campanas {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    if argv.len() < 2 || argv[1] != "check" {
        return usage(None);
    }

    let mut table_path: Option<String> = None;
    // dl0.24: the canonical table ships in the binary — the default works
    // from any working directory, not only from the repo root.
    let mut default_table_used = false;
    let mut declaration_path: Option<String> = None;
    let mut extraction_path: Option<String> = None;
    // dl0.1: the caller's reference moment — the ONLY time input the
    // checker uses. Pure: the checker never reads a clock; age derives
    // from this declared input minus the bundle's :observed-at values.
    let mut reference_time: Option<String> = None;
    let mut i = 2;
    while i < argv.len() {
        let flag = argv[i].as_str();
        let Some(value) = argv.get(i + 1) else {
            return usage(Some(format!("flag {} requires a value", flag)));
        };
        match flag {
            "--table" => table_path = Some(value.clone()),
            "--declaration" => declaration_path = Some(value.clone()),
            "--extraction" => extraction_path = Some(value.clone()),
            "--reference-time" => reference_time = Some(value.clone()),
            other => return usage(Some(format!("unknown flag {}", other))),
        }
        i += 2;
    }
    let Some(declaration_path) = declaration_path else {
        return usage(Some("--declaration is required".into()));
    };

    // File reads are the boundary. A missing file is a usage error (exit 2,
    // not a verdict); malformed content is a refusal verdict (exit 1).
    if table_path.is_none() {
        default_table_used = true;
    }
    let table_path = table_path.unwrap_or_else(|| "checker/table.edn (embedded canonical)".into());
    let (table_text, decl_text, bundle_text) = or_usage(|| -> Result<_, String> {
        let table_text = if default_table_used {
            // dl0.24: the binary carries the canonical table — same bytes the
            // repo's checker/table.edn holds.
            CANONICAL_TABLE.to_string()
        } else {
            std::fs::read_to_string(&table_path)
                .map_err(|e| format!("cannot read --table {}: {}", table_path, e))?
        };
        let decl_text = std::fs::read_to_string(&declaration_path)
            .map_err(|e| format!("cannot read --declaration {}: {}", declaration_path, e))?;
        let bundle_text = match &extraction_path {
            Some(p) => std::fs::read_to_string(p).map_err(|e| format!("cannot read --extraction {}: {}", p, e))?,
            // Absent bundle: every extracted surface is unknown — the
            // fail-closed default, not a crash.
            None => "{:extracted {}}".to_string(),
        };
        Ok((table_text, decl_text, bundle_text))
    });
    let paths = Paths { table: table_path, declaration: declaration_path, extraction: extraction_path };

    // From here on everything is a verdict: refuse (exit 1), never a panic.
    let table_value = match read(&table_text) {
        Ok(v) => v,
        Err(e) => return emit_refuse(&read_refusal(e.to_string(), read_origin(Input::Table, &e)), &paths),
    };
    let table = match validate_table(&table_value) {
        Ok(t) => t,
        Err(r) => return emit_refuse(&schema_refusal(r.detail, r.predicate, schema_origin(Input::Table, r.origin)), &paths),
    };
    let declaration = match read(&decl_text) {
        Ok(v) => v,
        Err(e) => return emit_refuse(&read_refusal(e.to_string(), read_origin(Input::Declaration, &e)), &paths),
    };
    if let Err(r) = validate_declaration(&declaration, &table) {
        return emit_refuse(&schema_refusal(r.detail, r.predicate, schema_origin(Input::Declaration, r.origin)), &paths);
    }
    // Barrier-order acyclicity (campanas-l3s): the declared-order graph
    // lives in the declaration's :barriers (tables are closed-shape since
    // the acceptance-rules apply — they cannot carry :barriers). A cycle is
    // a circular wait — the barrier can never observe every precondition in
    // the order it demands — so it refuses BEFORE any evidence is touched.
    let cycles = barrier_order_cycles(&declaration);
    if !cycles.is_empty() {
        return emit_refuse(&liveness_refusal(&cycles), &paths);
    }
    let bundle = match read(&bundle_text) {
        Ok(v) => v,
        Err(e) => return emit_refuse(&read_refusal(e.to_string(), read_origin(Input::Extraction, &e)), &paths),
    };

    emit(&evaluate(&declaration, &table, &bundle, reference_time.as_deref()), &paths)
}

/// The liveness refusal: invariant "liveness", no single machine (the
/// circular wait spans them), the cycle path named machine by machine with
/// the barriers that declared its edges (campanas-l3s).
fn liveness_refusal(cycles: &[BarrierCycle]) -> RefusalVerdict {
    let path: Vec<String> = cycles[0]
        .machines
        .iter()
        .map(|m| format!(":{}", m.name))
        .collect();
    let barriers: Vec<String> = cycles[0]
        .edges
        .iter()
        .map(|e| format!(":{}", e.barrier.name))
        .collect();
    campanas_checker::verdict::RefusalVerdict {
        first_unmet_machine: None,
        invariant_id: "liveness".into(),
        predicate_class: PredicateClass::Presence,
        evidence_state: campanas_checker::verdict::EvidenceState::Unknown,
        detail: format!(
            "declaration declares a barrier-order cycle: {} (edges declared by {}) — the circular wait can never observe every precondition in the order it demands (inv: liveness)",
            path.join(" -> "),
            barriers.join(", ")
        ),
        origin: None,
        record_event: campanas_checker::value::map(vec![
            (campanas_checker::value::Value::k("attempt"), campanas_checker::value::Value::Nil()),
            (campanas_checker::value::Value::k("operation"), campanas_checker::value::Value::Nil()),
        ]),
    }
}

fn or_usage<T>(f: impl FnOnce() -> Result<T, String>) -> T {
    match f() {
        Ok(v) => v,
        Err(reason) => {
            eprintln!("{}", reason);
            eprintln!("{}", USAGE);
            std::process::exit(2);
        }
    }
}

fn usage(reason: Option<String>) -> i32 {
    if let Some(reason) = reason {
        eprintln!("{}", reason);
    }
    eprintln!("{}", USAGE);
    2
}

fn emit_refuse(v: &campanas_checker::verdict::RefusalVerdict, paths: &Paths) -> i32 {
    emit(&Verdict::Refuse(v.clone()), paths)
}

fn emit(v: &Verdict, paths: &Paths) -> i32 {
    println!("{}", v.to_edn());
    match v {
        Verdict::Proceed { .. } => 0,
        Verdict::Refuse(r) => {
            eprintln!("{}{}", r.detail, paths.suffix(r.origin));
            1
        }
    }
}
