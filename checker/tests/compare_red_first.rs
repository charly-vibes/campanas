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
        :M-gate   {:kind :admission :outcomes #{:refused :green :red} :passing [:green]}
        :M-config {:kind :admission :outcomes #{:refused :matched :mismatched} :passing [:matched]}}}"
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
        "{{:operation {{:kind :deploy :risk-class :low}}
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

/// dl0.1: where the table declares :max-bundle-age, a missing invocation
/// :reference-time refuses fail-closed — the checker never reads a clock.
#[test]
fn missing_reference_time_refuses_fail_closed() {
    let table_text = format!("{{:max-bundle-age \"PT1H\" {}", &table_text()[1..]);
    let t = validate_table(&read(&table_text).unwrap()).unwrap();
    let d = read(&declaration_text("sha256:decl", "#{:test-suite}")).unwrap();
    let b = read(&bundle_text(":matched", Some("sha256:decl"), ":green", None)).unwrap();
    let r = check_comparisons(&d, &t, &b, None)
        .expect_err("a declared age limit without a caller time refuses");
    assert!(r.detail.contains("no :reference-time"), "{}", r.detail);
    assert!(r.detail.contains("never reads a clock"), "{}", r.detail);
}

fn checked(decl: &str, bundle: &str) -> Result<(), Refusal> {
    // Suite caller time = the fixture bundle's declared reference moment
    // (dl0.1 migration: production passes --reference-time).
    let t = validate_table(&read(&table_text()).expect("table parses")).expect("table validates");
    let d = read(decl).expect("declaration parses");
    validate_declaration(&d, &t).expect("declaration validates");
    let b = read(bundle).expect("bundle parses");
    check_comparisons(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str()))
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
        "{:operation {:kind :deploy :risk-class :low}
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
    check_comparisons(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str())).expect("no :extracted surfaces needed");
}

#[test]
fn feasibility_missing_surface_refuses_in_p2() {
    // Was the P1 skip seam; P2 evaluates feasibility: a bounded wait whose
    // named surface carries no evidence refuses (fail-closed).
    let t = validate_table(&read(&table_text()).unwrap()).unwrap();
    let d = read(
        "{:operation {:kind :deploy :risk-class :low}
          :fields {:pinned {:epistemic-class :observable :evidence-state :observed
                            :value \"pt2m\"}}
          :barriers {:flip {:kind :locked
            :preconditions [{:machine :M-gate :state :green :predicate :feasibility
                             :wait :pinned-healthz-read
                             :expect \"healthz 200\"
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
    let r = check_comparisons(&d, &t, &b, b.get("reference-time").and_then(|v| v.as_str()))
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

// --- P3: inv-15 payload scan (R2, absorbed 2026-12-03) ---------------------------
//
// After the declared barriers hold, every declared field value and every
// extracted surface value is scanned for secret-shaped material
// (gitleaks-class). A hit refuses inv-15 with its own invariant id; the
// refusal names the matched PATTERN, never the payload value — a refusal
// line that printed the secret would leak it into the record stream
// inv-15 exists to guard.

/// A minimal locked-flip declaration plus one extra declared field.
fn scan_decl(notepad_value: &str) -> String {
    format!(
        "{{:operation {{:kind :deploy :risk-class :low}}
          :fields {{
            :gate-set {{:epistemic-class :declarable :evidence-state :declared :value #{{:test-suite}}}}
            :notepad  {{:epistemic-class :declarable :evidence-state :declared :value \"{notepad_value}\"}}
          }}
          :barriers {{:flip {{:kind :locked
            :preconditions [{{:machine :M-gate :state :green :predicate :non-empty-set :field :gate-set}}]}}}}}}",
        notepad_value = notepad_value,
    )
}

fn scan_bundle(extra_surface: Option<&str>) -> String {
    let extra = extra_surface.unwrap_or("");
    format!(
        "{{:extracted {{{}}}
          :machines {{:M-gate {{:state :green :evidence-state :known
                                :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}",
        extra,
    )
}

#[test]
fn inv15_secret_shaped_declared_field_refuses() {
    let r = checked(&scan_decl("password=hunter2"), &scan_bundle(None))
        .expect_err("a secret-shaped declared payload must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-15"), "detail must name inv-15: {}", r.detail);
    assert!(r.detail.contains("notepad"), "detail must name the field: {}", r.detail);
    assert!(r.detail.contains("password="), "detail names the matched pattern: {}", r.detail);
    // The refusal names the pattern, never the payload: the secret value
    // itself must not ride the refusal line into the record stream.
    assert!(!r.detail.contains("hunter2"), "no payload value in the refusal: {}", r.detail);
}

#[test]
fn inv15_secret_shaped_extracted_surface_refuses() {
    let b = scan_bundle(Some(
        ":artifact-tree {:evidence-state :known :value \"AKIAIOSFODNN7EXAMPLE\" :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}",
    ));
    let r = checked(&scan_decl("preflight notes for the operator"), &b)
        .expect_err("a secret-shaped extracted surface must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-15"), "detail must name inv-15: {}", r.detail);
    assert!(r.detail.contains("artifact-tree"), "detail must name the surface: {}", r.detail);
    assert!(r.detail.contains("extracted"), "detail names the side: {}", r.detail);
    assert!(!r.detail.contains("AKIAIOSFODNN7EXAMPLE"), "no payload value in the refusal: {}", r.detail);
}

/// False-refusal witness: the same declaration with benign payload
/// proceeds — the scan is shape-shaped, not paranoid.
#[test]
fn inv15_benign_payload_proceeds() {
    checked(&scan_decl("preflight notes for the operator"), &scan_bundle(None))
        .expect("benign payload proceeds");
}

/// inv-15 attribution: :mutually-exclusive IS the R2 shape (secret material
/// and the payload never co-occur), so its violations carry inv-15 — not
/// the shape-derived inv-6 — even with no secret-shaped names anywhere.
#[test]
fn inv15_mutually_exclusive_overlap_refuses_as_inv15() {
    let d_text = "{:operation {:kind :deploy :risk-class :low}
      :fields {:vault-path {:epistemic-class :declarable :evidence-state :declared :value #{:creds-file}}}
      :barriers {:flip {:kind :locked
        :preconditions [{:machine :M-config :state :matched :predicate :consistency
                         :relation :mutually-exclusive :declared :vault-path :extracted :live-vault}]}}}";
    let b_text = "{:extracted {:live-vault {:evidence-state :known :value #{:creds-file :audit-log} :source \"p\" :observed-at \"2026-12-03T11:00:00Z\"}}
      :machines {:M-config {:state :matched :evidence-state :known :source \"p\" :observed-at \"2026-12-03T00:00:00Z\"}}
      :reference-time \"2026-12-03T12:00:00Z\"}";
    let r = checked(d_text, b_text).expect_err("mutual-exclusivity overlap must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-15"), "detail must name inv-15: {}", r.detail);
    assert!(!r.detail.contains("inv-6"), "not the shape-derived label: {}", r.detail);
}

// --- P3: R7 preflight check — the pin vs the tool's self-report ----------------
//
// R7's schema half (the pin field's presence/shape) is schema_red.rs; the
// preflight half rides the existing consistency machinery: the declaration
// carries a plain :consistency precondition pin-vs-self-report, and a
// stale tool self-report refuses. The pin is map-valued, so the
// shape-based label is inv-6 (declaration == extraction — the tool must
// self-report exactly what the declaration pinned); a digest-string pin
// half would label inv-5.

fn pin_decl(digest: &str) -> String {
    format!(
        "{{:operation {{:kind :deploy :risk-class :low :flip-tool :release-flip}}
          :fields {{
            :flip-tool-pin {{:epistemic-class :declarable :evidence-state :declared
                             :value {{:tool \"release_flip.sh\" :version \"3.1.4\" :digest \"{digest}\"}}}}
            :gate-set {{:epistemic-class :declarable :evidence-state :declared :value #{{:test-suite}}}}
          }}
          :barriers {{:flip {{:kind :locked
            :preconditions [{{:machine :M-config :state :matched :predicate :consistency
                              :declared :flip-tool-pin :extracted :flip-tool-self-report}}]}}}}}}",
        digest = digest,
    )
}

fn pin_bundle(digest: &str) -> String {
    format!(
        "{{:extracted {{:flip-tool-self-report {{:evidence-state :known
                                :value {{:tool \"release_flip.sh\" :version \"3.1.4\" :digest \"{digest}\"}}
                                :source \"flip-tool --report-digest\" :observed-at \"2026-12-03T11:00:00Z\"}}}}
          :machines {{:M-config {{:state :matched :evidence-state :known
                                  :source \"probe\" :observed-at \"2026-12-03T00:00:00Z\"}}}}
          :reference-time \"2026-12-03T12:00:00Z\"}}",
        digest = digest,
    )
}

#[test]
fn r7_stale_flip_tool_self_report_refuses() {
    let r = checked(&pin_decl("sha256:flip"), &pin_bundle("sha256:stale"))
        .expect_err("a flip tool whose self-report diverges from the pin must refuse");
    assert_eq!(r.predicate, PredicateClass::Consistency);
    assert!(r.detail.contains("inv-6"), "pin is map-valued: {}", r.detail);
    assert!(r.detail.contains("M-config"), "detail must name the machine: {}", r.detail);
}

#[test]
fn r7_matching_flip_tool_self_report_proceeds() {
    checked(&pin_decl("sha256:flip"), &pin_bundle("sha256:flip"))
        .expect("pinned tool matching its self-report proceeds");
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
