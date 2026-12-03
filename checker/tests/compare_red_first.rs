//! P1 comparison-spine red-first (campanas-823): inv-5/6/13 on the external
//! reader crate. Fixtures are EDN TEXT parsed through `checker::read::read`
//! (adopt_red_first.rs's header promises this swap; that file and
//! schema_red.rs stay untouched and green as constructor-tree witnesses).
//!
//! Machine table / declaration shapes are text mirrors of the bogart /
//! vandelay-style pipelines (see adopt_red_first.rs for the source shapes).
//!
//! False-refusal zero: every should-proceed fixture returns Ok; every
//! should-refuse fixture returns Err with the asserted predicate/detail
//! fragment. Default-safety: unknown/stale evidence and malformed bundle
//! entries refuse — a comparison the checker cannot evaluate is never a
//! pass.

use campanas_checker::compare::check_comparisons;
use campanas_checker::read::read;
use campanas_checker::schema::{validate_declaration, validate_table, PredicateClass, Refusal};
use campanas_checker::value::{k, map, set, vec, Value};

/// Two admission machines; the declaration below gates a flip through them.
fn table_text() -> String {
    "{:machines {
        :M-gate   {:kind :admission :outcomes #{:refused :green :red}}
        :M-config {:kind :admission :outcomes #{:refused :matched :mismatched}}}}"
    .into()
}

/// bogart-style declaration: gate-set membership + install-digest consistency.
/// `digest` and `gate-set` values are parameterized so refuse/pass pairs are
/// the same declaration modulo one value.
fn declaration_text(digest: &str, gate_set: &str) -> String {
    // Brace counting, format-string-escaped ({{ = literal {):
    // top map + :operation + :fields + two field maps + :barriers + :flip
    // + :preconditions vector + four precondition maps.
    format!(
        "{{:operation {{:kind :deploy :risk-class :high}}
          :fields {{
            :install-digest {{:epistemic-class :declarable :evidence-state :declared :value \"{digest}\"}}
            :gate-set {{:epistemic-class :declarable :evidence-state :declared :value {gate_set}}}
          }}
          :barriers {{:flip {{:kind :locked
            :preconditions [
              {{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}}
              {{:machine :M-config :predicate :consistency :declared :install-digest :extracted :live-install-table}}
              {{:machine :M-config :predicate :consistency :declared :gate-set :extracted :live-gate-table}}]}}}}}}",
        digest = digest,
        gate_set = gate_set,
    )
}

/// Extraction bundle text with the two consistency surfaces: the live
/// install digest and the live gate set. `None` value = malformed entry.
fn bundle_text(cfg_state: &str, cfg_value: Option<&str>, gate_state: &str, gate_value: Option<&str>) -> String {
    let surface = |name: &str, state: &str, value: Option<&str>| {
        let value_part = match value {
            Some(v) => format!(":value {}", v),
            None => String::new(),
        };
        format!(
            ":live-{n} {{:evidence-state {s} {v} :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}",
            n = name, s = state, v = value_part
        )
    };
    format!(
        "{{:extracted {{{} {}}}
          :machines {{:M-gate {{:state :green :evidence-state :known
                                :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}",
        surface("install-table", cfg_state, cfg_value),
        surface("gate-table", gate_state, gate_value)
    )
}

fn checked(decl: &str, bundle: &str) -> Result<(), Refusal> {
    let t = validate_table(&read(&table_text()).expect("table parses")).expect("table validates");
    let d = read(decl).expect("declaration parses");
    validate_declaration(&d, &t).expect("declaration validates");
    let b = read(bundle).expect("bundle parses");
    check_comparisons(&d, &t, &b)
}

/// Both consistency surfaces known and matching whatever declaration_text
/// declared — the baseline "everything agrees" bundle.
fn matching_bundle(digest: &str, gate_set: &str) -> String {
    bundle_text(":known", Some(&format!("\"{}\"", digest)), ":known", Some(gate_set))
}

// --- inv-5: digest/config consistency ----------------------------------------

#[test]
fn inv5_refuses_mismatched_digest() {
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &bundle_text(":known", Some("\"sha256:bbb\""), ":known", Some("#{ :test-suite}")),
    )
    .expect_err("mismatched digests must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-5"), "detail must name inv-5: {}", r.detail);
    assert!(r.detail.contains("M-config"), "detail must name the machine: {}", r.detail);
}

#[test]
fn inv5_passes_equal_digest() {
    checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &matching_bundle("sha256:aaa", "#{ :test-suite}"),
    )
    .expect("equal digests must pass");
}

// --- inv-6: declaration == extraction, set-valued -----------------------------

#[test]
fn inv6_refuses_gate_set_mismatch() {
    // B1 prose-gate shape: a gate keyword present in one side only.
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite :smoke}"),
        &bundle_text(":known", Some("\"sha256:aaa\""), ":known", Some("#{ :test-suite}")),
    )
    .expect_err("gate-set mismatch must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-6"), "detail must name inv-6: {}", r.detail);
    assert!(r.detail.contains("M-config"), "detail must name the machine: {}", r.detail);
    // Parsed inputs: the inv-6 origin names the DECLARED side's value —
    // line 4 of the declaration text (the :gate-set field value).
    let origin = r.origin.expect("parsed inputs carry an origin");
    assert_eq!(origin.line, 4, "origin names the declared value's line: {:?}", origin);
}

#[test]
fn inv6_passes_equal_gate_sets() {
    checked(
        &declaration_text("sha256:aaa", "#{:test-suite :smoke}"),
        &bundle_text(":known", Some("\"sha256:aaa\""), ":known", Some("#{ :test-suite :smoke}")),
    )
    .expect("equal gate sets must pass");
}

// --- inv-13: non-empty-set -----------------------------------------------------

#[test]
fn inv13_refuses_empty_gate_set() {
    let r = checked(
        &declaration_text("sha256:aaa", "#{}"),
        &bundle_text(":known", Some("\"sha256:aaa\""), ":known", Some("#{}")),
    )
    .expect_err("empty gate-set must refuse");
    assert_eq!(r.predicate, PredicateClass::NonEmptiness);
    assert!(r.detail.contains("inv-13"), "detail must name inv-13: {}", r.detail);
    assert!(r.detail.contains("M-gate"), "detail must name the machine: {}", r.detail);
    assert!(r.detail.contains("gate-set"), "detail must name the field: {}", r.detail);
}

#[test]
fn inv13_passes_non_empty_gate_set() {
    checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &matching_bundle("sha256:aaa", "#{ :test-suite}"),
    )
    .expect("non-empty gate-set must pass");
}

// --- false-refusal witnesses (B6 symmetry) -------------------------------------

#[test]
fn non_empty_set_ignores_extracted_surfaces() {
    // P2: the barrier's state precondition consults :machines, but the
    // :non-empty-set check itself resolves the DECLARED field — a bundle
    // with no :extracted surfaces at all is still fine for this barrier.
    let t = validate_table(&read(&table_text()).unwrap()).unwrap();
    let d = read(
        "{:operation {:kind :deploy :risk-class :high}
          :fields {:gate-set {:epistemic-class :declarable :evidence-state :declared
                              :value #{:test-suite}}}
          :barriers {:flip {:kind :locked
            :preconditions [{:machine :M-gate :state :green
                             :predicate :non-empty-set :field :gate-set}]}}}",
    )
    .unwrap();
    validate_declaration(&d, &t).unwrap();
    let b = read(
        "{:machines {:M-gate {:state :green :evidence-state :known
                              :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}
          :reference-time \"2026-12-03T12:00:00Z\"}",
    )
    .unwrap();
    check_comparisons(&d, &t, &b).expect("no :extracted surfaces needed");
}

#[test]
fn feasibility_missing_surface_refuses_in_p2() {
    // Was the P1 skip seam; P2 evaluates feasibility: a bounded wait whose
    // named surface carries no evidence refuses (fail-closed).
    let t = validate_table(&read(&table_text()).unwrap()).unwrap();
    let d = read(
        "{:operation {:kind :deploy :risk-class :high}
          :fields {:pinned {:epistemic-class :observable :evidence-state :observed
                            :value \"pt2m\"}}
          :barriers {:flip {:kind :locked
            :preconditions [{:machine :M-gate :state :green :predicate :feasibility
                             :wait :pinned-healthz-read
                             :bounds {:max-wait \"PT2M\" :on-expiry :refuse}}]}}}",
    )
    .unwrap();
    validate_declaration(&d, &t).unwrap();
    let b = read(
        "{:machines {:M-gate {:state :green :evidence-state :known
                              :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}
          :reference-time \"2026-12-03T12:00:00Z\"}",
    )
    .unwrap();
    let r = check_comparisons(&d, &t, &b)
        .expect_err("a bounded read with no evidence behind it must refuse");
    assert_eq!(r.predicate, PredicateClass::Feasibility, "{}", r.detail);
}

// --- default-safety --------------------------------------------------------------

#[test]
fn missing_bundle_surface_refuses_as_unknown() {
    // P2: the bundle carries the machine observation (the barrier's
    // lock-held :state clause), but no :extracted surfaces — the missing
    // consistency surface refuses as unknown evidence.
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        "{:extracted {}
          :machines {:M-gate {:state :green :evidence-state :known :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}
          :reference-time \"2026-12-03T12:00:00Z\"}",
    )
    .expect_err("missing surface must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("unknown"), "detail must name unknown: {}", r.detail);
    assert!(r.detail.contains("inv-5"), "digest comparison names inv-5: {}", r.detail);
}

#[test]
fn stale_evidence_refuses() {
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &bundle_text(":stale", Some("\"sha256:aaa\""), ":known", Some("#{ :test-suite}")),
    )
    .expect_err("stale evidence must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("stale"), "detail must name the evidence state: {}", r.detail);
}

#[test]
fn unknown_evidence_refuses() {
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &bundle_text(":unknown", None, ":known", Some("#{ :test-suite}")),
    )
    .expect_err("unknown evidence must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("unknown"), "detail must name the evidence state: {}", r.detail);
}

#[test]
fn malformed_bundle_entry_refuses_presence() {
    // Missing :value — a bundle-shape problem, so Presence.
    let r = checked(
        &declaration_text("sha256:aaa", "#{:test-suite}"),
        &bundle_text(":known", None, ":known", Some("#{ :test-suite}")),
    )
    .expect_err("malformed bundle entry must refuse");
    assert_eq!(r.predicate, PredicateClass::Presence);
    assert!(r.detail.contains(":value"), "detail must name the missing key: {}", r.detail);
}

// --- read.rs: text → Value round-trip against constructor trees ------------------

#[test]
fn read_round_trips_constructor_tree() {
    let text = "{:ns/name \"digest\" :gate-set #{:test-suite :smoke} :n 3 :flag true :f 1.5 :nothing nil
                :v [:a :b] :m {:inner 1} :when #inst \"2026-12-03T00:00:00Z\"}";
    let parsed = read(text).expect("must parse");
    let expected = map(vec![
        (k("ns/name"), Value::Str("digest".into())),
        (k("gate-set"), set(vec![k("test-suite"), k("smoke")])),
        (k("n"), Value::Int(3)),
        (k("flag"), Value::Bool(true)),
        (k("f"), Value::FloatBits(1.5f64.to_bits())),
        (k("nothing"), Value::Nil()),
        (k("v"), vec(vec![k("a"), k("b")])),
        (k("m"), map(vec![(k("inner"), Value::Int(1))])),
        (
            k("when"),
            Value::Tagged(k("inst").as_sym().unwrap().clone(), Box::new(Value::Str("2026-12-03T00:00:00Z".into()))),
        ),
    ]);
    assert_eq!(parsed, expected, "parsed text must equal the constructor tree");
}

// --- hostile inputs: the deny list survives the mapping --------------------------

#[test]
fn ratio_refuses_never_panics() {
    let err = read("1/2").expect_err("ratio must refuse");
    assert!(err.line >= 1 && err.column >= 1, "1-based position: {}", err);
}

#[test]
fn metadata_refuses_never_panics() {
    let err = read("^:foo {:a 1}").expect_err("metadata must refuse");
    assert!(err.line >= 1 && err.column >= 1, "1-based position: {}", err);
}
