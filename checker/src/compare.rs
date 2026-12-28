//! P2 barrier evaluation (campanas-51x): evaluate a validated declaration's
//! ordered barrier preconditions against a validated machine table and an
//! extraction bundle. PURE — no host access, no clock, no environment;
//! everything it needs is in its arguments. Comparison runs only after
//! `schema::validate_table` + `schema::validate_declaration` pass, so
//! precondition shapes are already schema-checked (including RO5U-002
//! state membership against the machine's outcome vocabulary).
//!
//! # Extraction bundle shape (PIN — tested by `tests/compare_red_first.rs`
//! and `tests/barrier_red_first.rs`)
//!
//! ```edn
//! {:extracted      {<surface-keyword> {:evidence-state :known|:unknown|:stale
//!                                       :value <any Value>
//!                                       :source "…"
//!                                       :observed-at "…"}}
//!  :machines       {<machine-keyword> {:state <state-keyword>
//!                                      :evidence-state :known|:unknown|:stale
//!                                      :source "…" :observed-at "…"}}
//!  :reference-time "RFC3339"}             ;; the attempt's reference moment —
//!                                         ;; time-as-data: the checker never
//!                                         ;; reads a clock; staleness is
//!                                         ;; derived (inv-14)
//! ```
//!
//! # Invariant dispatch (the eight predicate classes)
//!
//! - `:non-empty-set` + `:field` → inv-13 (NonEmptiness): the named
//!   declaration field must resolve to a non-empty collection.
//! - `:consistency` + `:declared` + `:extracted` (+ optional `:relation`)
//!   → inv-5 (str-valued) / inv-6 (collection-valued). Relations (C3):
//!   `:equal` (default, exact equality), `:mutually-exclusive`,
//!   `:superset-of` (extracted covers declared), `:unique` (no duplicate
//!   extracted entries). The declaration itself cannot distinguish inv-5
//!   from inv-6, so the invariant label is picked from the declared value's
//!   shape: Str-valued comparisons report inv-5, collection-valued
//!   (Set/Vector/Map — a config-digests map vs the installed set is
//!   extraction coverage, P2/E1) report inv-6, everything else defaults
//!   to inv-5.
//! - `:feasibility` + `:wait` (+ `:bounds`, schema-enforced → inv-4 is
//!   mechanical) → the bounded read must be evidenced: the `:wait`-named
//!   bundle surface must be known.
//! - `:freshness` + `:extracted` + `:stale-after` → inv-14: staleness is
//!   DERIVED from data — `:reference-time − :observed-at > :stale-after`
//!   refuses; a freshness-checked field whose extraction lacks
//!   `observed-at` refuses (Presence, fail-closed).
//! - `:enforcement` + `:propagation` + `:extracted` → inv-11: the declared
//!   propagation chain must be what the bundle shows actually enforcing
//!   (a print is not a gate).
//! - `:verification` + `:field` + `:not` → inv-7 (locked) / inv-12
//!   (unlockable): the field's evidence state must not be `:not`;
//!   `:unknown` with a complete default-safety record proceeds on the
//!   declared default (default-safety contract), without one it refuses.
//! - `:authorization` + `:principal` + `:session-kind` → inv-10: both must
//!   resolve to non-empty identifier values.
//! - `:consistency` + `:relation :mutually-exclusive` → inv-15 (R2): the
//!   relation IS the secret-free shape — secret material and the published
//!   artifact/record never co-occur — so its violations carry inv-15, not
//!   the shape-derived inv-5/inv-6. `:equal`/`:superset-of`/`:unique` keep
//!   the shape-based inv-5/inv-6 labels.
//! - `:presence` + `:field` → resolves the field; on `:M-record` it is
//!   inv-8: the attempt id must not already sit in the `:record-registry`
//!   bundle surface (one record per ATTEMPT; slot arbitration across
//!   concurrent attempts stays host/harness responsibility).
//! - machines the table marks `:requires-constraints` (R8, P3) → inv-16:
//!   the transition mutates a resource surface, so its precondition first
//!   requires the declared runtime-constraint block (`:runtime-constraints`
//!   field: non-empty collection of entries, each carrying {surface,
//!   declared-bound, extraction-source, enforcement-mechanism,
//!   feasibility-check} — enforcement mandatory, empty set ≠ unbounded,
//!   Presence) and then diffs each entry's declared mechanism against the
//!   bundle surface named by `:extraction-source` (declared-but-unenforced
//!   is a finding, inv-11 semantics, Enforcement).
//!
//! # inv-15 payload scan (R2, P3)
//!
//! After the declared barriers hold, every declared field value and every
//! extracted surface value (artifact and record capture alike) is scanned
//! for secret-shaped material (gitleaks-class: credential-assignment and
//! embedded-token string shapes, secret-naming keyword/symbol vocabulary).
//! A hit refuses inv-15 even though every barrier would let the attempt
//! through — refusal before mutation dominates the barrier order. The
//! refusal names the matched PATTERN, never the payload value: a refusal
//! line that printed the secret would leak it into the record stream
//! inv-15 exists to guard.
//!
//! # Barrier evaluation (§Barrier evaluation)
//!
//! Preconditions are evaluated in their declared order — the order is
//! load-bearing because it decides which machine a refusal names. The
//! first unmet precondition names its machine; within one precondition the
//! `:state` clause is evaluated before the predicate. Barriers are visited
//! in key order (EDN maps are unordered; key order is the deterministic
//! choice and the fixture corpus gates one transition per declaration).
//! Machine-state attribution: a lock-held state miss under a `:locked`
//! barrier is inv-2; a co-participant state miss under an `:unlockable`
//! barrier is inv-1.
//!
//! # Kind-keyed barrier derivation (C1, provisional mapping)
//!
//! `:deploy`/`:bootstrap` require a `:flip` barrier; `:rollback` requires
//! `:restore` + `:verify`, and the restore barrier must carry a
//! `:verification` precondition (inv-7 drill evidence); `:rehearsal`
//! requires a `:rehearsal` barrier and must not carry `:flip`. A
//! `:bootstrap` must not gate `:M-flip` on a post-live state — inv-9
//! (first deploy first-class). The mapping is the design's provisional
//! kind→barrier table; machine-home `:requires` absorption stays with the
//! design-v0.3 fold (campanas-lpl).
//!
//! # Fail-closed defaults
//!
//! Missing bundle surface, `:unknown` and `:stale` evidence all refuse —
//! a comparison the checker cannot evaluate is a refusal, never a pass.
//! A structurally malformed bundle entry (missing `:evidence-state` or
//! `:value`) refuses with predicate Presence: that is a bundle-shape
//! problem, not a comparison verdict. Companion-key absence on a
//! precondition refuses Presence at this dispatch point (schema-level
//! presence rules are campanas-jla's separate landing).
//!
//! Refusal details are one human-readable line naming machine, invariant,
//! and what was compared; verdict shapes, record events, and the CLI live
//! in `verdict.rs` + `bin/campanas.rs`.

use crate::schema::{MachineTable, PredicateClass, Refusal};
use crate::time::{parse_duration, parse_timestamp};
use crate::value::{Sym, Value, ValueKind};
use crate::verdict::{
    name_shaped, payload_shaped, record_event, redact, EvidenceState, Input, Origin,
    RefusalVerdict, Verdict,
};

/// Origin rule (campanas-7se): a compare refusal's origin names the
/// DECLARED side's value — a contradiction is the world diverging from the
/// declaration, so the declaration's line is where an operator looks —
/// except when the offender lives only in the bundle (absent or malformed
/// surface entry, unknown/stale evidence, `:unique` duplicates, registry
/// contents), where the extracted side's span names the file. Values built
/// by fixtures carry no span; the origin degrades to `None` and the stderr
/// line keeps its shape without a file:line.
/// Full check: structural barrier rules, then every precondition in
/// declared order. `Proceed` carries the attempt's record event (inv-8
/// records green attempts too); `Refuse` names the first unmet machine.
pub fn evaluate(
    declaration: &Value,
    table: &MachineTable,
    bundle: &Value,
    reference_time: Option<&str>,
) -> Verdict {
    let record = record_event(declaration);
    match check_all(declaration, table, bundle, reference_time, &record) {
        Ok(()) => Verdict::Proceed { record_event: record },
        Err(r) => Verdict::Refuse(*r),
    }
}

/// P1-compatible view over [`evaluate`]: `Ok(())` means every precondition
/// held; `Err` carries the refusal's predicate class and human line.
pub fn check_comparisons(
    declaration: &Value,
    table: &MachineTable,
    bundle: &Value,
    reference_time: Option<&str>,
) -> Result<(), Refusal> {
    match evaluate(declaration, table, bundle, reference_time) {
        Verdict::Proceed { .. } => Ok(()),
        Verdict::Refuse(r) => Err(Refusal {
            predicate: r.predicate_class,
            detail: r.detail,
            origin: r.origin.map(|o| o.span),
        }),
    }
}

fn check_all(
    declaration: &Value,
    table: &MachineTable,
    bundle: &Value,
    reference_time: Option<&str>,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    // Closed bundle shape (campanas-cse): unknown keys on the bundle or its
    // entries refuse before any comparison — a typo'd key must never uncheck
    // a surface. Origin is the bundle side: the offender lives there.
    if let Err(r) = crate::schema::validate_bundle(bundle) {
        return Err(Box::new(RefusalVerdict {
            first_unmet_machine: None,
            invariant_id: "schema".into(),
            predicate_class: r.predicate,
            evidence_state: EvidenceState::Unknown,
            detail: r.detail,
            origin: r.origin.map(|o| Origin { input: Input::Extraction, span: o }),
            record_event: record.clone(),
        }));
    }
    let barriers = declaration
        .get("barriers")
        .and_then(|b| b.as_map())
        .ok_or_else(|| refuse_none(PredicateClass::Presence, "compare: declaration missing or non-map :barriers", origin_declared(declaration), record))?;
    let kind = declaration
        .get("operation")
        .and_then(|o| o.get("kind"))
        .map(sym_name)
        .unwrap_or_else(|| "?".into());
    let risk = declaration
        .get("operation")
        .and_then(|o| o.get("risk-class"))
        .map(sym_name)
        .unwrap_or_else(|| "?".into());

    // C1: kind-keyed required/forbidden barriers (structural, before any
    // precondition evaluation).
    check_kind_barriers(kind.as_str(), barriers, origin_declared(declaration), record)?;

    // Required checks (dl0.9/dl0.22): the operation kind decides which
    // machines must appear as checked preconditions — canonical seed plus
    // any input-table additions. Only :low exempts; the exemption is visible
    // here: a :low declaration skips the set entirely.
    check_required_checks(declaration, table, kind.as_str(), risk.as_str(), origin_declared(declaration), record)?;

    // Time rules (dl0.1/dl0.10): future-dated evidence refuses
    // unconditionally; bundle age and undated surfaces refuse where the
    // table declares :max-bundle-age. Runs before barrier evaluation —
    // an old bundle must not get as far as looking green.
    check_time_inputs(reference_time, table, bundle, record)?;

    for (barrier_name, barrier) in barriers {
        let barrier_name = sym_name(barrier_name);
        let barrier_kind = barrier.get("kind").map(sym_name).unwrap_or_else(|| "?".into());
        let pre = barrier
            .get("preconditions")
            .and_then(|p| p.as_vector())
            .ok_or_else(|| refuse_none(PredicateClass::Presence, format!("barrier {}: missing or non-vector :preconditions", barrier_name).as_str(), origin_declared(barrier), record))?;

        // Join shapes (§Barrier evaluation): locked joins assert the
        // lock-held state; unlockable joins carry post-join re-verification
        // AND a pre-declared rollback path.
        check_join_shapes(barrier_kind.as_str(), &barrier_name, pre, origin_declared(barrier), record)?;

        for (i, p) in pre.iter().enumerate() {
            eval_precondition(declaration, bundle, table, barrier_kind.as_str(), kind.as_str(), risk.as_str(), reference_time, &barrier_name, i, p, record)?;
        }
    }

    // inv-15 (R2, P3): the payload scan runs after the declared barriers
    // hold — the ordered barriers decide which machine a refusal names, and
    // a payload that is secret-shaped then still refuses the attempt.
    check_secret_free(declaration, bundle, record)?;
    Ok(())
}

/// C1 provisional kind→barrier mapping; the transition home machines name
/// the structural refusals (inv-1: nothing gates the transition).
fn check_kind_barriers(kind: &str, barriers: &std::collections::BTreeMap<Value, Value>, origin: Option<Origin>, record: &Value) -> Result<(), Box<RefusalVerdict>> {
    let has = |name: &str| barriers.keys().any(|k| sym_name(k) == name);
    let m_flip = Sym::parse("M-flip");
    let m_restore = Sym::parse("M-restore");
    match kind {
        "deploy" | "bootstrap" => {
            if !has("flip") {
                return Err(refuse(
                    Some(m_flip),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    format!("inv-1 (machine M-flip): {} requires a :flip barrier — nothing gates the transition before mutation (refusal before mutation)", kind),
                    origin,
                    record,
                ));
            }
        }
        "rollback" => {
            if !has("restore") {
                return Err(refuse(
                    Some(m_restore),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    ":rollback requires a :restore barrier — the undo path must be gated, not assumed".into(),
                    origin,
                    record,
                ));
            }
            if !has("verify") {
                return Err(refuse(
                    Some(m_restore),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    ":rollback requires a :verify barrier — a restore nobody re-checks is a wish".into(),
                    origin,
                    record,
                ));
            }
            // inv-7: the restore barrier must carry drill-evidence verification.
            let restore_barriers = barriers.iter().find(|(k, _)| sym_name(k) == "restore");
            if let Some((_, barrier)) = restore_barriers {
                let pre = barrier.get("preconditions").and_then(|p| p.as_vector()).unwrap_or(&[]);
                let verified = pre.iter().any(|p| {
                    p.get("predicate").map(sym_name).as_deref() == Some("verification")
                });
                if !verified {
                    let machine = pre.first().and_then(|p| p.get("machine")).and_then(|m| m.as_sym()).cloned();
                    return Err(refuse(
                        machine,
                        "inv-7",
                        PredicateClass::Verification,
                        EvidenceState::Declared,
                        "inv-7: the :restore barrier must carry a :verification precondition — restore is verified, not declared (drill evidence required)".to_string(),
                        origin_declared(barrier),
                        record,
                    ));
                }
            }
        }
        "rehearsal" => {
            if !has("rehearsal") {
                return Err(refuse(
                    Some(m_flip),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    ":rehearsal requires a :rehearsal barrier against a non-live target (record event required, no flip)".into(),
                    origin,
                    record,
                ));
            }
            if has("flip") {
                let flip = barriers.iter().find(|(k, _)| sym_name(k) == "flip").map(|(_, b)| b);
                return Err(refuse(
                    Some(m_flip),
                    "inv-1",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    "rehearsal must not carry a :flip barrier — a rehearsal is no-flip (D2)".into(),
                    flip.and_then(origin_declared),
                    record,
                ));
            }
        }
        _ => {} // schema closed-vocabulary check already refused unknown kinds
    }
    Ok(())
}

/// Required checks: each entry must be satisfied by SOME precondition in
/// ANY barrier — a machine pinned to a state must be named WITH that state
/// (naming M-gate without requiring :green checks nothing).
fn check_required_checks(
    declaration: &Value,
    table: &MachineTable,
    kind: &str,
    risk: &str,
    origin: Option<Origin>,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    if risk == "low" {
        return Ok(());
    }
    let Some(entries) = table.required_checks.get(kind) else {
        return Ok(());
    };
    let preconditions: Vec<&Value> = declaration
        .get("barriers")
        .and_then(|b| b.as_map())
        .map(|barriers| {
            barriers
                .values()
                .filter_map(|b| b.get("preconditions").and_then(|p| p.as_vector()))
                .flatten()
                .collect()
        })
        .unwrap_or_default();
    for entry in entries {
        let satisfied = preconditions.iter().any(|p| {
            let machine_ok = p.get("machine").and_then(|m| m.as_sym()) == Some(&entry.machine);
            let state_ok = match &entry.state {
                None => true,
                Some(s) => p.get("state").and_then(|v| v.as_sym()) == Some(s),
            };
            machine_ok && state_ok
        });
        if !satisfied {
            let what = match &entry.state {
                Some(s) => format!(
                    " — a precondition naming {} must require :{} (naming the machine without its passing state checks nothing)",
                    entry.machine.name, s.name
                ),
                None => " — no barrier names it".to_string(),
            };
            return Err(refuse(
                Some(entry.machine.clone()),
                "inv-1",
                PredicateClass::Presence,
                EvidenceState::Declared,
                format!(
                    "inv-1 (machine {}): operation :{} at risk-class :{} requires a check on {} (required-checks){}",
                    entry.machine.name, kind, risk, entry.machine.name, what
                ),
                origin,
                record,
            ));
        }
    }
    Ok(())
}

/// Locked joins need the lock-held `:state` assertion (inv-2); unlockable
/// joins need post-join re-verification AND the pre-declared rollback path
/// (inv-12).
fn check_join_shapes(barrier_kind: &str, barrier_name: &str, pre: &[Value], origin: Option<Origin>, record: &Value) -> Result<(), Box<RefusalVerdict>> {
    let first_machine = || {
        pre.first()
            .and_then(|p| p.get("machine"))
            .and_then(|m| m.as_sym())
            .cloned()
    };
    match barrier_kind {
        "locked" => {
            if !pre.iter().any(|p| p.get("state").is_some()) {
                return Err(refuse(
                    first_machine(),
                    "inv-2",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    format!(
                        "inv-2 (machine {:?}): barrier {} is locked but asserts no lock-held :state — a lock nobody checks is not a lock",
                        first_machine().map(|s| s.name),
                        barrier_name
                    ),
                    origin,
                    record,
                ));
            }
        }
        "unlockable" => {
            let has_verification = pre
                .iter()
                .any(|p| p.get("predicate").map(sym_name).as_deref() == Some("verification"));
            let has_rollback_path = pre.iter().any(|p| {
                p.get("predicate").map(sym_name).as_deref() == Some("presence") && p.get("field").is_some()
            });
            if !has_verification || !has_rollback_path {
                return Err(refuse(
                    first_machine(),
                    "inv-12",
                    PredicateClass::Verification,
                    EvidenceState::Declared,
                    format!(
                        "inv-12 (machine {:?}): unlockable barrier {} requires post-join re-verification (a :verification precondition) and a pre-declared rollback path (a :presence precondition with :field)",
                        first_machine().map(|s| s.name),
                        barrier_name
                    ),
                    origin,
                    record,
                ));
            }
        }
        _ => {} // schema closed-vocabulary check already refused unknown kinds
    }
    Ok(())
}

/// One precondition: the `:state` clause first (it decides which machine a
/// refusal names), then the predicate. `:bootstrap` post-live gating is
/// checked before the state clause so inv-9 attributes to the kind rule,
/// not to a state observation. For machines the table marks
/// `:requires-constraints`, the inv-16 constraint block runs before the
/// state clause: without its declared bounds the transition is not
/// admissible for evaluation at all (fail-closed, empty set ≠ unbounded).
#[allow(clippy::too_many_arguments)] // internal dispatch; every arg is load-bearing
fn eval_precondition(
    declaration: &Value,
    bundle: &Value,
    table: &MachineTable,
    barrier_kind: &str,
    op_kind: &str,
    risk_class: &str,
    reference_time: Option<&str>,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine = p
        .get("machine")
        .and_then(|m| m.as_sym())
        .cloned();
    let machine_name = machine.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| "?".into());

    // inv-9: a bootstrap must not gate M-flip on a post-live state.
    if op_kind == "bootstrap" && machine_name == "M-flip" {
        if let Some(state) = p.get("state").and_then(|s| s.as_sym()) {
            if state.name == "flipped" || state.name == "noop" {
                return Err(refuse(
                    machine.clone(),
                    "inv-9",
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    format!(
                        "inv-9 (machine M-flip): barrier {} precondition {} — bootstrap gates M-flip on post-live state :{}; there is no previous live release (first deploy is first-class)",
                        barrier, i, state.name
                    ),
                    origin_declared(p),
                    record,
                ));
            }
        }
    }

    // inv-16 (R8, P3): a mutating transition over a resource surface — a
    // machine the table marks :requires-constraints — carries its declared
    // constraint block; missing/empty/malformed is Presence, a declared
    // mechanism the bundle does not show enforcing is the Enforcement
    // finding (inv-11 semantics).
    if machine
        .as_ref()
        .and_then(|m| table.machines.get(m))
        .is_some_and(|def| def.requires_constraints)
    {
        eval_constraints(declaration, bundle, &machine_name, barrier, i, p, record)?;
    }

    // The :state clause (lock-held / co-participant readiness).
    check_state_clause(bundle, barrier_kind, &machine, &machine_name, barrier, i, p, record)?;

    // The predicate.
    let predicate = p.get("predicate").map(sym_name).unwrap_or_else(|| "?".into());
    match predicate.as_str() {
        "non-empty-set" => eval_non_empty_set(declaration, &machine_name, barrier, i, p, record),
        "consistency" => eval_consistency(declaration, bundle, &machine_name, barrier, i, p, record),
        "feasibility" => eval_feasibility(bundle, &machine_name, barrier, i, p, record),
        "freshness" => eval_freshness(bundle, &machine_name, barrier, i, p, reference_time, record),
        "enforcement" => eval_enforcement(declaration, bundle, &machine_name, barrier, i, p, record),
        "verification" => eval_verification(declaration, bundle, barrier_kind, &machine_name, barrier, i, p, op_kind, risk_class, record),
        "authorization" => eval_authorization(declaration, &machine_name, barrier, i, p, record),
        "presence" => eval_presence(declaration, bundle, &machine, &machine_name, barrier, i, p, record),
        other => Err(refuse(
            machine,
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!("barrier {} precondition {}: unknown predicate :{} (closed vocabulary)", barrier, i, other),
            origin_declared(p),
            record,
        )),
    }
}

/// The lock-held / co-participant state gate. The bundle must observe the
/// machine in the asserted state; attribution is inv-2 under a locked
/// barrier, inv-1 under an unlockable one. `:unknown`/missing observation
/// evidence is Presence (cannot evaluate), a differing observed state is a
/// contradiction.
#[allow(clippy::too_many_arguments)] // internal dispatch; every arg is load-bearing
fn check_state_clause(
    bundle: &Value,
    barrier_kind: &str,
    machine: &Option<Sym>,
    machine_name: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let Some(state_v) = p.get("state") else { return Ok(()) };
    let required = sym_name(state_v);
    let (inv, miss_class, hit_class) = if barrier_kind == "locked" {
        ("inv-2", PredicateClass::Presence, PredicateClass::Consistency)
    } else {
        ("inv-1", PredicateClass::Presence, PredicateClass::Enforcement)
    };
    let machines_v = bundle.get("machines").unwrap_or(bundle);
    let entry = bundle.get("machines").and_then(|m| lookup(m, machine_name));
    let Some(entry) = entry else {
        return Err(refuse(
            machine.clone(),
            inv,
            miss_class,
            EvidenceState::Unknown,
            format!(
                "{} (machine {}): barrier {} precondition {} — no observed state for the machine in the bundle; the required state :{} cannot be confirmed (fail-closed)",
                inv, machine_name, barrier, i, required
            ),
            origin_extracted(machines_v),
            record,
        ));
    };
    let evidence = entry.get("evidence-state").map(sym_name);
    match evidence.as_deref() {
        None => {
            return Err(refuse(
                machine.clone(),
                inv,
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: machine-state entry for {} is malformed — missing :evidence-state (bundle shape)",
                    barrier, i, machine_name
                ),
                origin_extracted(entry),
                record,
            ))
        }
        Some("known") => {}
        Some(other) => {
            return Err(refuse(
                machine.clone(),
                inv,
                miss_class,
                if other == "unknown" { EvidenceState::Unknown } else { EvidenceState::Stale },
                format!(
                    "{} (machine {}): barrier {} precondition {} — machine state evidence is :{}, cannot confirm state :{} (fail-closed)",
                    inv, machine_name, barrier, i, other, required
                ),
                origin_extracted(entry),
                record,
            ));
        }
    }
    let observed = entry
        .get("state")
        .map(sym_name)
        .ok_or_else(|| {
            refuse(
                machine.clone(),
                inv,
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: machine-state entry for {} is malformed — missing :state (bundle shape)",
                    barrier, i, machine_name
                ),
                origin_extracted(entry),
                record,
            )
        })?;
    if observed != required {
        return Err(refuse(
            machine.clone(),
            inv,
            hit_class,
            EvidenceState::Contradicted,
            format!(
                "{} (machine {}): barrier {} precondition {} — observed state :{} != required :{}{}",
                inv,
                machine_name,
                barrier,
                i,
                observed,
                required,
                if barrier_kind == "locked" { " (the lock-held assertion)" } else { "" }
            ),
            origin_declared(state_v),
            record,
        ));
    }
    Ok(())
}

/// Evidence-family rule (campanas-8ri, dl0.6): each predicate accepts only
/// the declared-side evidence states that carry a usable value —
/// `:contradicted` and `:stale` refuse for every value-consuming predicate
/// (disputed or expired evidence is not a usable value); `:unknown` refuses
/// without a default-safety record, and WITH one the six justification
/// flags must all be exactly true — one false flag makes the default unsafe
/// (dl0.7). Unknown-without-default keeps each eval's own fail-closed
/// refusal (their texts are assertion surfaces).
fn check_declared_evidence(
    spec: &Value,
    field: &str,
    class: PredicateClass,
    machine_sym: &Option<Sym>,
    machine: &str,
    barrier: &str,
    i: usize,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let evidence = spec
        .get("evidence-state")
        .map(sym_name)
        .unwrap_or_else(|| "unknown".into());
    match evidence.as_str() {
        "contradicted" | "stale" => {
            let ev = if evidence == "contradicted" {
                EvidenceState::Contradicted
            } else {
                EvidenceState::Stale
            };
            Err(refuse(
                machine_sym.clone(),
                "inv-3",
                class,
                ev,
                format!(
                    "inv-3 (machine {}): barrier {} precondition {} — field :{} evidence is :{} — the predicate cannot use it (disputed or expired evidence is not a usable value)",
                    machine, barrier, i, field, evidence
                ),
                origin_declared(spec),
                record,
            ))
        }
        "unknown" => {
            let Some(default) = spec.get("default") else {
                return Ok(()); // unknown without a default: the caller's fail-closed refusal
            };
            const FLAGS: [&str; 6] = [
                "deterministic",
                "documented",
                "reproducible",
                "non-destructive",
                "environment-independent",
                "risk-safe",
            ];
            let justification = default.get("justification");
            for flag in FLAGS {
                if justification.and_then(|j| j.get(flag)) != Some(&Value::Bool(true)) {
                    return Err(refuse(
                        machine_sym.clone(),
                        "inv-3",
                        class,
                        EvidenceState::Unknown,
                        format!(
                            "inv-3 (machine {}): barrier {} precondition {} — field :{} carries an unsafe default-safety record: :{} is not exactly true — a default must carry all six justifications (dl0.7)",
                            machine, barrier, i, field, flag
                        ),
                        origin_declared(default),
                        record,
                    ));
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The declared field spec for a predicate + its usable-value checks
/// (evidence allowlist + unknown-without-default fail-closed), shared by
/// every predicate that consumes a declared field's value.
fn usable_declared_field<'a>(
    declaration: &'a Value,
    field: &str,
    class: PredicateClass,
    machine_sym: &Option<Sym>,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<&'a Value, Box<RefusalVerdict>> {
    let spec = field_spec(declaration, field).ok_or_else(|| {
        refuse(
            machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: :field {:?} does not resolve to a declared field",
                barrier, i, field
            ),
            origin_declared(p),
            record,
        )
    })?;
    check_declared_evidence(spec, field, class, machine_sym, machine, barrier, i, record)?;
    if spec.get("evidence-state").map(sym_name).as_deref() == Some("unknown") && spec.get("default").is_none() {
        return Err(refuse(
            machine_sym.clone(),
            "inv-3",
            class,
            EvidenceState::Unknown,
            format!(
                "inv-3 (machine {}): barrier {} precondition {} — field :{} evidence is :unknown with no default-safety record (fail-closed)",
                machine, barrier, i, field
            ),
            origin_declared(spec),
            record,
        ));
    }
    Ok(spec)
}

/// inv-13 (NonEmptiness): `:field` must resolve to a non-empty collection.
fn eval_non_empty_set(
    declaration: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let field = p
        .get("field")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :non-empty-set missing :field", barrier, i), origin_declared(p), record))?;
    // Evidence family (campanas-8ri): the declared side must be usable —
    // contradicted/stale refuse, unknown refuses without a default.
    let spec = usable_declared_field(declaration, &field, PredicateClass::NonEmptiness, &machine_sym, machine, barrier, i, p, record)?;
    let nil = Value::Nil();
    let value = spec.get("value").or_else(|| spec.get("default").and_then(|d| d.get("value"))).unwrap_or(&nil);
    let empty = match &value.kind {
        ValueKind::Set(s) => s.is_empty(),
        ValueKind::Vector(v) => v.is_empty(),
        // Fail-closed: a non-collection cannot witness non-emptiness.
        _ => true,
    };
    if empty {
        Err(refuse(machine_sym.clone(),
            "inv-13",
            PredicateClass::NonEmptiness,
            EvidenceState::Declared,
            format!(
                "inv-13 (machine {}): barrier {} precondition {} field {:?} is empty ({}) — non-empty-set violated",
                machine, barrier, i, field, short(value)
            ),
            origin_declared(value),
            record,
        ))
    } else {
        Ok(())
    }
}

/// inv-16 (R8, P3): the declared runtime-constraint block for a mutating
/// transition over a resource surface (a machine the table marks
/// `:requires-constraints`). Presence half: the `:runtime-constraints`
/// field must exist and be a non-empty collection of well-formed entries —
/// the empty set is the unbounded claim, not a free pass — and every entry
/// carries the five-field probe group with the enforcement mechanism
/// mandatory (a bound without one is a promise). Enforcement half (inv-11
/// semantics): each entry's declared mechanism must be what the bundle
/// shows actually enforcing on the entry's `:extraction-source` surface —
/// declared-but-unenforced is a finding.
#[allow(clippy::too_many_arguments)] // internal dispatch; every arg is load-bearing
fn eval_constraints(
    declaration: &Value,
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    const INV: &str = "inv-16";
    const PROBE_FIELDS: [&str; 5] = [
        "surface",
        "declared-bound",
        "extraction-source",
        "enforcement-mechanism",
        "feasibility-check",
    ];
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let block = resolve_declared(declaration, "runtime-constraints").ok_or_else(|| {
        refuse(machine_sym.clone(),
            INV,
            PredicateClass::Presence,
            EvidenceState::Declared,
            format!(
                "{} (machine {}): barrier {} precondition {} — no declared runtime-constraint block (no :runtime-constraints field): a mutating transition over a resource surface without declared bounds refuses — empty set ≠ unbounded (R8)",
                INV, machine, barrier, i
            ),
            origin_declared(p),
            record,
        )
    })?;
    let entries = collection_items(block).ok_or_else(|| {
        refuse(machine_sym.clone(),
            INV,
            PredicateClass::Presence,
            EvidenceState::Declared,
            format!(
                "{} (machine {}): barrier {} precondition {} — :runtime-constraints must be a collection of constraint entries, got {} (fail-closed)",
                INV, machine, barrier, i, short(block)
            ),
            origin_declared(block),
            record,
        )
    })?;
    if entries.is_empty() {
        return Err(refuse(machine_sym.clone(),
            INV,
            PredicateClass::Presence,
            EvidenceState::Declared,
            format!(
                "{} (machine {}): barrier {} precondition {} — the declared runtime-constraint set is EMPTY: the empty set is the unbounded claim, not a free pass (fail-closed, R8)",
                INV, machine, barrier, i
            ),
            origin_declared(block),
            record,
        ));
    }
    for (n, entry) in entries.iter().enumerate() {
        let entry_map = entry.as_map();
        let Some(_) = entry_map else {
            return Err(refuse(machine_sym.clone(),
                INV,
                PredicateClass::Presence,
                EvidenceState::Declared,
                format!(
                    "{} (machine {}): barrier {} precondition {} — constraint entry {} is not a map, got {} (fail-closed)",
                    INV, machine, barrier, i, n, short(entry)
                ),
                origin_declared(entry),
                record,
            ));
        };
        let surface_name = entry.get("surface").map(sym_name).unwrap_or_else(|| "?".into());
        for key in PROBE_FIELDS {
            let present = entry
                .get(key)
                .is_some_and(|v| !matches!(v.kind, ValueKind::Nil));
            if !present {
                return Err(refuse(machine_sym.clone(),
                    INV,
                    PredicateClass::Presence,
                    EvidenceState::Declared,
                    format!(
                        "{} (machine {}): barrier {} precondition {} — constraint entry {} (surface {}) is missing :{} — the probe field group is {{surface, declared-bound, extraction-source, enforcement-mechanism, feasibility-check}}; enforcement is mandatory: a bound without a mechanism is a promise (R8)",
                        INV, machine, barrier, i, n, surface_name, key
                    ),
                    origin_declared(entry),
                    record,
                ));
            }
        }
        // Enforcement half (inv-11 semantics): the declared mechanism must
        // be what actually enforces on the extraction-source surface.
        let mechanism = entry.get("enforcement-mechanism").cloned().unwrap_or_else(Value::Nil);
        let surface = entry.get("extraction-source").map(sym_name).unwrap_or_default();
        let extracted_v = bundle.get("extracted").unwrap_or(bundle);
        let surface_entry = bundle.get("extracted").and_then(|e| lookup(e, &surface)).ok_or_else(|| {
            refuse(machine_sym.clone(),
                INV,
                PredicateClass::Enforcement,
                EvidenceState::Unknown,
                format!(
                    "{} (machine {}): barrier {} precondition {} — constraint enforcement surface {:?} absent from bundle; cannot confirm the declared mechanism enforces (fail-closed)",
                    INV, machine, barrier, i, surface
                ),
                origin_extracted(extracted_v),
                record,
            )
        })?;
        match surface_entry.get("evidence-state").map(sym_name).as_deref() {
            Some("known") => {}
            Some(other) => {
                return Err(refuse(machine_sym.clone(),
                    INV,
                    PredicateClass::Enforcement,
                    if other == "stale" { EvidenceState::Stale } else { EvidenceState::Unknown },
                    format!(
                        "{} (machine {}): barrier {} precondition {} — constraint enforcement surface {:?} evidence is :{} (fail-closed)",
                        INV, machine, barrier, i, surface, other
                    ),
                    origin_extracted(surface_entry),
                    record,
                ))
            }
            None => {
                return Err(refuse(machine_sym.clone(),
                    "schema",
                    PredicateClass::Presence,
                    EvidenceState::Unknown,
                    format!(
                        "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                        barrier, i, surface
                    ),
                    origin_extracted(surface_entry),
                    record,
                ))
            }
        }
        let extracted_value = surface_entry.get("value").cloned().unwrap_or_else(Value::Nil);
        if mechanism != extracted_value {
            return Err(refuse(machine_sym.clone(),
                INV,
                PredicateClass::Enforcement,
                EvidenceState::Contradicted,
                format!(
                    "{} (machine {}): barrier {} precondition {} — declared-but-unenforced constraint on surface {:?}: declared {} != extracted {} (a bound nobody enforces is a promise — inv-11 semantics)",
                    INV, machine, barrier, i, surface, short(&mechanism), short(&extracted_value)
                ),
                origin_declared(&mechanism),
                record,
            ));
        }
    }
    Ok(())
}

/// The first secret-shape hit anywhere in a VALUE: string payloads use the
/// payload patterns, keyword/symbol names and STRING MAP KEYS (dl0.18: a
/// key naming a secret is a secret) use the name patterns. Collections
/// recurse.
fn secret_shaped(v: &Value) -> Option<String> {
    match &v.kind {
        ValueKind::Str(s) => payload_shaped(s),
        ValueKind::Keyword(s) | ValueKind::Symbol(s) => name_shaped(&s.name),
        ValueKind::Map(m) => m
            .iter()
            .find_map(|(k, val)| match &k.kind {
                // A string key is a NAME surface; keyword keys hit the
                // Keyword arm via secret_shaped(k) below.
                ValueKind::Str(ks) => name_shaped(ks).or_else(|| secret_shaped(val)),
                _ => secret_shaped(k).or_else(|| secret_shaped(val)),
            }),
        ValueKind::Set(s) => s.iter().find_map(secret_shaped),
        ValueKind::Vector(items) => items.iter().find_map(secret_shaped),
        ValueKind::Tagged { value, .. } => secret_shaped(value),
        _ => None,
    }
}

/// One scan surface: where the material was found (for the refusal's
/// location) plus the value to check.
fn scan_hit(
    where_: &str,
    value: &Value,
    origin: Option<Origin>,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    if let Some(pattern) = secret_shaped(value) {
        return Err(refuse(None,
            "inv-15",
            PredicateClass::Consistency,
            EvidenceState::Declared,
            format!(
                "inv-15: secret-shaped material (matches {:?}) in {} — artifact and record payload is secret-free at the preflight barrier (R2)",
                pattern, where_
            ),
            origin,
            record,
        ));
    }
    Ok(())
}

/// inv-15 (R2, P3): the payload scan — dl0.18 widened it to every value
/// surface the checker sees: declared field values AND default records (a
/// default is a value), operation values (the operation is copied into the
/// record event), string map keys, and extracted surface values plus their
/// `:source` commands (extraction commands often carry credentials). The
/// refusal names the matched PATTERN and the surface, never the payload.
fn check_secret_free(
    declaration: &Value,
    bundle: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    // The operation: values and keys (it is copied into the record event).
    if let Some(operation) = declaration.get("operation") {
        scan_hit("the operation", operation, origin_declared(operation), record)?;
    }
    if let Some(fields) = declaration.get("fields").and_then(|f| f.as_map()) {
        for (name, spec) in fields {
            if let Some(value) = spec.get("value") {
                scan_hit(&format!("declared field :{}", sym_name(name)), value, origin_declared(value), record)?;
            }
            if let Some(default) = spec.get("default") {
                scan_hit(&format!("the default record of declared field :{}", sym_name(name)), default, origin_declared(default), record)?;
            }
        }
    }
    let nil = Value::Nil();
    let extracted = bundle.get("extracted").unwrap_or(&nil);
    if let Some(surfaces) = extracted.as_map() {
        for (name, entry) in surfaces {
            if let Some(value) = entry.get("value") {
                scan_hit(&format!("extracted surface :{}", sym_name(name)), value, origin_extracted(value), record)?;
            }
            if let Some(source) = entry.get("source") {
                scan_hit(&format!("the :source of extracted surface :{}", sym_name(name)), source, origin_extracted(source), record)?;
            }
        }
    }
    Ok(())
}

/// inv-5/inv-6 (Consistency): the declared field's value must relate to the
/// extracted bundle surface's `:value` per the declared relation (default
/// `:equal`), with the surface's evidence `:known`.
fn eval_consistency(
    declaration: &Value,
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let nil = Value::Nil();
    let extracted = bundle.get("extracted").unwrap_or(&nil);
    let declared_key = p
        .get("declared")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :consistency missing :declared", barrier, i), origin_declared(p), record))?;
    let surface = p
        .get("extracted")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :consistency missing :extracted", barrier, i), origin_declared(p), record))?;
    // Evidence family (campanas-8ri): :consistency needs a usable declared
    // side — contradicted evidence refuses before any comparison.
    let declared_spec = usable_declared_field(declaration, &declared_key, PredicateClass::Consistency, &machine_sym, machine, barrier, i, p, record)?;
    let nil = Value::Nil();
    let declared = declared_spec.get("value").or_else(|| declared_spec.get("default").and_then(|d| d.get("value"))).unwrap_or(&nil);

    let entry = lookup(extracted, &surface).ok_or_else(|| {
        // Fail-closed: a missing surface is unknown evidence, not a pass.
        refuse(machine_sym.clone(),
            invariant(declared),
            PredicateClass::Consistency,
            EvidenceState::Unknown,
            format!(
                "{} (machine {}): barrier {} precondition {} — extraction surface {:?} absent from bundle — evidence unknown (fail-closed)",
                invariant(declared), machine, barrier, i, surface
            ),
            origin_extracted(extracted),
            record,
        )
    })?;
    let state = entry.get("evidence-state").ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                barrier, i, surface
            ),
            origin_extracted(entry),
            record,
        )
    })?;
    let state = sym_name(state);
    match state.as_str() {
        "known" => {}
        "unknown" => {
            return Err(refuse(machine_sym.clone(),
                invariant(declared),
                PredicateClass::Consistency,
                EvidenceState::Unknown,
                format!(
                    "{} (machine {}): barrier {} precondition {} — extraction surface {:?} evidence-state :unknown — cannot compare non-known evidence (fail-closed)",
                    invariant(declared), machine, barrier, i, surface
                ),
                origin_extracted(entry),
                record,
            ))
        }
        other => {
            return Err(refuse(machine_sym.clone(),
                invariant(declared),
                PredicateClass::Consistency,
                EvidenceState::Stale,
                format!(
                    "{} (machine {}): barrier {} precondition {} — extraction surface {:?} evidence-state :{} — cannot compare non-known evidence (fail-closed)",
                    invariant(declared), machine, barrier, i, surface, other
                ),
                origin_extracted(entry),
                record,
            ))
        }
    }
    let extracted_value = entry.get("value").ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: bundle surface {:?} malformed — missing :value (bundle shape)",
                barrier, i, surface
            ),
            origin_extracted(entry),
            record,
        )
    })?;

    let relation = p.get("relation").map(sym_name).unwrap_or_else(|| "equal".into());
    match relation.as_str() {
        "equal" => {
            if declared == extracted_value {
                Ok(())
            } else {
                Err(refuse(machine_sym.clone(),
                    invariant(declared),
                    PredicateClass::Consistency,
                    EvidenceState::Contradicted,
                    format!(
                        "{} (machine {}): barrier {} precondition {} — declared {} != extracted {}",
                        invariant(declared), machine, barrier, i, short(declared), short(extracted_value)
                    ),
                    origin_declared(declared),
                    record,
                ))
            }
        }
        "mutually-exclusive" => match (collection_items(declared), collection_items(extracted_value)) {
            (Some(a), Some(b)) => {
                let overlap: Vec<String> = a
                    .iter()
                    .filter(|x| b.contains(x))
                    .map(|x| short(x))
                    .collect();
                if overlap.is_empty() {
                    Ok(())
                } else {
                    Err(refuse(machine_sym.clone(),
                        "inv-15",
                        PredicateClass::Consistency,
                        EvidenceState::Contradicted,
                        format!(
                            "inv-15 (machine {}): barrier {} precondition {} — :mutually-exclusive violated, shared entries {} (R2: secret material and the published payload never co-occur)",
                            machine, barrier, i, overlap.join(", ")
                        ),
                        origin_declared(declared),
                        record,
                    ))
                }
            }
            // inv-15 is shape-general: collections overlap on shared entries,
            // a SCALAR cannot overlap a collection unless it is one of the
            // entries (value/mutually-exclusive-scalar-vs-collection).
            (Some(items), None) | (None, Some(items)) => {
                let scalar = if collection_items(declared).is_some() { extracted_value } else { declared };
                if items.iter().any(|x| *x == scalar) {
                    Err(refuse(machine_sym.clone(),
                        "inv-15",
                        PredicateClass::Consistency,
                        EvidenceState::Contradicted,
                        format!(
                            "inv-15 (machine {}): barrier {} precondition {} — :mutually-exclusive violated, scalar {} is among the collection entries (R2: secret material and the published payload never co-occur)",
                            machine, barrier, i, short(scalar)
                        ),
                        origin_declared(declared),
                        record,
                    ))
                } else {
                    Ok(())
                }
            }
            _ => {
                if declared == extracted_value {
                    Err(refuse(machine_sym.clone(),
                        "inv-15",
                        PredicateClass::Consistency,
                        EvidenceState::Contradicted,
                        format!(
                            "inv-15 (machine {}): barrier {} precondition {} — :mutually-exclusive violated: both sides are {} (R2: secret material and the published payload never co-occur)",
                            machine, barrier, i, short(declared)
                        ),
                        origin_declared(declared),
                        record,
                    ))
                } else {
                    Ok(())
                }
            }
        },
        "superset-of" => {
            match (collection_items(declared), collection_items(extracted_value)) {
                (Some(a), Some(b)) => {
                    let missing: Vec<String> =
                        a.iter().filter(|x| !b.contains(x)).map(|x| short(x)).collect();
                    if missing.is_empty() {
                        Ok(())
                    } else {
                        Err(refuse(machine_sym.clone(),
                            invariant(declared),
                            PredicateClass::Consistency,
                            EvidenceState::Contradicted,
                            format!(
                                "{} (machine {}): barrier {} precondition {} — :superset-of violated, extracted is missing {}",
                                invariant(declared), machine, barrier, i, missing.join(", ")
                            ),
                            origin_declared(declared),
                            record,
                        ))
                    }
                }
                _ => Err(refuse(machine_sym.clone(),
                    invariant(declared),
                    PredicateClass::Consistency,
                    EvidenceState::Contradicted,
                    format!(
                        "{} (machine {}): barrier {} precondition {} — :superset-of compares collections, got declared {} vs extracted {}",
                        invariant(declared), machine, barrier, i, short(declared), short(extracted_value)
                    ),
                    origin_declared(p),
                    record,
                )),
            }
        }
        "unique" => match collection_items(extracted_value) {
            Some(items) => {
                // Structural equality, not the short() rendering: two
                // distinct maps both render as "map", a keyword and a string
                // can render alike — the distinctness contract is about the
                // VALUES (value/unique-distinct-maps, value/unique-namespaces).
                let mut seen: Vec<&Value> = Vec::new();
                let mut dup: Option<String> = None;
                for item in items {
                    if seen.iter().any(|s| *s == item) {
                        dup = Some(short(item));
                        break;
                    }
                    seen.push(item);
                }
                match dup {
                    Some(d) => Err(refuse(machine_sym.clone(),
                        invariant(declared),
                        PredicateClass::Consistency,
                        EvidenceState::Contradicted,
                        format!(
                            "{} (machine {}): barrier {} precondition {} — :unique violated, duplicate extracted entry {}",
                            invariant(declared), machine, barrier, i, d
                        ),
                        origin_extracted(extracted_value),
                        record,
                    )),
                    None => Ok(()),
                }
            }
            None => Err(refuse(machine_sym.clone(),
                invariant(declared),
                PredicateClass::Consistency,
                EvidenceState::Unknown,
                format!(
                    "{} (machine {}): barrier {} precondition {} — :unique compares collections, got extracted {}",
                    invariant(declared), machine, barrier, i, short(extracted_value)
                ),
                origin_extracted(extracted_value),
                record,
            )),
        },
        other => Err(refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: unknown :relation :{} (closed: equal, mutually-exclusive, superset-of, unique)",
                barrier, i, other
            ),
            origin_declared(p),
            record,
        )),
    }
}

/// Feasibility: the bounded read (`:wait`, bounds schema-enforced → inv-4
/// mechanical) must be evidenced in the bundle.
fn eval_feasibility(
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let wait = p
        .get("wait")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :feasibility missing :wait (a feasibility check names the bounded read it requires evidence of)", barrier, i), origin_declared(p), record))?;
    let extracted_v = bundle.get("extracted").unwrap_or(bundle);
    let entry = bundle.get("extracted").and_then(|e| lookup(e, &wait));
    let Some(entry) = entry else {
        return Err(refuse(machine_sym.clone(),
            "inv-4",
            PredicateClass::Feasibility,
            EvidenceState::Unknown,
            format!(
                "inv-4 (machine {}): barrier {} precondition {} — bounded read {:?} has no known evidence in the bundle (fail-closed)",
                machine, barrier, i, wait
            ),
            origin_extracted(extracted_v),
            record,
        ));
    };
    match entry.get("evidence-state").map(sym_name).as_deref() {
        Some("known") => {
            // Value family (inv-4 feasibility, dl0.12): the read is known —
            // now the DECLARED expectation decides. :expect is a substring
            // assertion over the observed value: "healthz 200 ok" passes an
            // expect of "healthz 200"; "healthz 503" fails it — the read
            // happened and it failed, which is exactly what the old rule
            // called feasible.
            let nil = Value::Nil();
            let observed = entry.get("value").unwrap_or(&nil);
            if let Some(expect) = p.get("expect").and_then(|e| e.as_str()) {
                let observed_inner = observed
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| short(observed));
                if !observed_inner.contains(expect) {
                    return Err(refuse(machine_sym.clone(),
                        "inv-4",
                        PredicateClass::Feasibility,
                        EvidenceState::Contradicted,
                        format!(
                            "inv-4 (machine {}): barrier {} precondition {} — bounded read {:?} observed {} which does not contain the declared expectation {:?} — the read happened and it failed",
                            machine, barrier, i, wait, observed_inner, expect
                        ),
                        origin_extracted(entry),
                        record,
                    ));
                }
            }
            Ok(())
        }
        Some("unknown") => Err(refuse(machine_sym.clone(),
            "inv-4",
            PredicateClass::Feasibility,
            EvidenceState::Unknown,
            format!(
                "inv-4 (machine {}): barrier {} precondition {} — bounded read {:?} evidence is :unknown (fail-closed)",
                machine, barrier, i, wait
            ),
            origin_extracted(entry),
            record,
        )),
        Some(other) => Err(refuse(machine_sym.clone(),
            "inv-4",
            PredicateClass::Feasibility,
            EvidenceState::Stale,
            format!(
                "inv-4 (machine {}): barrier {} precondition {} — bounded read {:?} evidence is :{} (fail-closed)",
                machine, barrier, i, wait, other
            ),
            origin_extracted(entry),
            record,
        )),
        None => Err(refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                barrier, i, wait
            ),
            origin_extracted(entry),
            record,
        )),
    }
}

/// inv-14: staleness is derived — `:reference-time − :observed-at` vs the
/// declared `:stale-after` window. Missing timestamps refuse (Presence —
/// fail-closed, time-as-data).
fn eval_freshness(
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    reference_time: Option<&str>,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let surface = p
        .get("extracted")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :freshness missing :extracted (the surface whose observed-at is checked)", barrier, i), origin_declared(p), record))?;
    let window_s = p
        .get("stale-after")
        .and_then(|v| v.as_str())
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :freshness missing :stale-after (the declared freshness window)", barrier, i), origin_declared(p), record))?;
    let window = parse_duration(window_s).ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: :stale-after {:?} is not an ISO-8601 duration",
                barrier, i, window_s
            ),
            origin_declared(p),
            record,
        )
    })?;
    let extracted_v = bundle.get("extracted").unwrap_or(bundle);
    let entry = bundle
        .get("extracted")
        .and_then(|e| lookup(e, &surface))
        .ok_or_else(|| {
            refuse(machine_sym.clone(),
                "inv-14",
                PredicateClass::Freshness,
                EvidenceState::Unknown,
                format!(
                    "inv-14 (machine {}): barrier {} precondition {} — freshness surface {:?} absent from bundle (fail-closed)",
                    machine, barrier, i, surface
                ),
                origin_extracted(extracted_v),
                record,
            )
        })?;
    match entry.get("evidence-state").map(sym_name).as_deref() {
        Some("known") => {}
        Some(other) => {
            return Err(refuse(machine_sym.clone(),
                "inv-14",
                PredicateClass::Freshness,
                if other == "stale" { EvidenceState::Stale } else { EvidenceState::Unknown },
                format!(
                    "inv-14 (machine {}): barrier {} precondition {} — freshness surface {:?} evidence is :{} (fail-closed)",
                    machine, barrier, i, surface, other
                ),
                origin_extracted(entry),
                record,
            ))
        }
        None => {
            return Err(refuse(machine_sym.clone(),
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                    barrier, i, surface
                ),
                origin_extracted(entry),
                record,
            ))
        }
    }
    let observed_s = entry
        .get("observed-at")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            refuse(machine_sym.clone(),
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: freshness surface {:?} lacks :observed-at — a freshness-checked field without a timestamp refuses (fail-closed, time-as-data)",
                    barrier, i, surface
                ),
                origin_extracted(entry),
                record,
            )
        })?;
    let observed = parse_timestamp(observed_s).ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: :observed-at {:?} is not an RFC3339 timestamp",
                barrier, i, observed_s
            ),
            origin_extracted(entry),
            record,
        )
    })?;
    // dl0.1 migration: the reference moment is the CALLER's declared input,
    // never the bundle's own :reference-time — a bundle must not vouch for
    // its own age. Missing input refuses (fail-closed); the checker never
    // reads a clock.
    let ref_s = reference_time.ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: the invocation carries no :reference-time — freshness is computed from declared inputs and there is no reference moment (fail-closed); a bundle's own :reference-time is not authoritative",
                barrier, i
            ),
            origin_extracted(bundle),
            record,
        )
    })?;
    let reference = parse_timestamp(ref_s).ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: the invocation's :reference-time {:?} is not an RFC3339 timestamp",
                barrier, i, ref_s
            ),
            origin_declared(p),
            record,
        )
    })?;
    let age = reference - observed;
    if age > window {
        Err(refuse(machine_sym.clone(),
            "inv-14",
            PredicateClass::Freshness,
            EvidenceState::Stale,
            format!(
                "inv-14 (machine {}): barrier {} precondition {} — evidence observed {} is {}s old at reference {}: the declared window {:?} ({}s) is exceeded; the evidence is stale",
                machine, barrier, i, observed_s, age, ref_s, window_s, window
            ),
            origin_extracted(entry),
            record,
        ))
    } else {
        Ok(())
    }
}

/// Time rules over declared inputs only (dl0.1/dl0.10, no clock):
///
/// - future-dated evidence refuses UNCONDITIONALLY — `:observed-at` after
///   the invocation's `:reference-time` is a contradiction in the inputs,
///   not a negative age (separate from the limit so a too-young limit can
///   never mask time travel);
/// - where the table declares `:max-bundle-age`, EVERY dated entry
///   (extracted surfaces and machine states alike — one fresh read must
///   not hide an old gate) must be within the limit, an undated entry
///   refuses, and a missing `:reference-time` refuses (fail-closed).
fn check_time_inputs(
    reference_time: Option<&str>,
    table: &MachineTable,
    bundle: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let reference = match reference_time {
        Some(s) => Some(parse_timestamp(s).ok_or_else(|| {
            refuse(None,
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "the invocation's :reference-time {:?} is not an RFC3339 timestamp (pass --reference-time with an RFC3339 UTC moment)",
                    s
                ),
                None,
                record,
            )
        })?),
        None => None,
    };
    if table.max_bundle_age.is_some() && reference.is_none() {
        return Err(refuse(None,
            "inv-14",
            PredicateClass::Freshness,
            EvidenceState::Unknown,
            "the table declares :max-bundle-age but the invocation carries no :reference-time — age is computed from declared inputs and there is no reference moment (fail-closed; the checker never reads a clock)".to_string(),
            None,
            record,
        ));
    }
    let Some(reference) = reference else { return Ok(()) };
    let limit = table.max_bundle_age.clone();
    let limit_secs = limit.as_ref().and_then(|s| parse_duration(s));
    let check_entry = |kind: &str, name: &str, entry: &Value| -> Result<(), Box<RefusalVerdict>> {
        let observed_s = entry.get("observed-at").and_then(|v| v.as_str());
        let Some(observed_s) = observed_s else {
            return if let Some(window_s) = &limit {
                Err(refuse(None,
                    "inv-14",
                    PredicateClass::Freshness,
                    EvidenceState::Unknown,
                    format!(
                        "inv-14: {} :{} carries no :observed-at — the table declares :max-bundle-age {}, so every dated entry must carry its observation time (a green gate with no date could be from any release)",
                        kind, name, window_s
                    ),
                    None,
                    record,
                ))
            } else {
                Ok(())
            };
        };
        let observed = parse_timestamp(observed_s).ok_or_else(|| {
            refuse(None,
                "inv-14",
                PredicateClass::Freshness,
                EvidenceState::Unknown,
                format!(
                    "inv-14: {} :{} :observed-at {:?} is not an RFC3339 timestamp — a timestamp is the whole string",
                    kind, name, observed_s
                ),
                None,
                record,
            )
        })?;
        if observed > reference {
            return Err(refuse(None,
                "inv-14",
                PredicateClass::Freshness,
                EvidenceState::Contradicted,
                format!(
                    "inv-14: {} :{} was observed at {} — after the invocation's :reference-time {} — evidence cannot come from after the reference time",
                    kind, name, observed_s, reference_time.unwrap_or("?")
                ),
                None,
                record,
            ));
        }
        if let Some(window) = limit_secs {
            let age = reference - observed;
            if age > window {
                return Err(refuse(None,
                    "inv-14",
                    PredicateClass::Freshness,
                    EvidenceState::Stale,
                    format!(
                        "inv-14: {} :{} was observed at {}, {}s before the invocation's :reference-time — the table's :max-bundle-age ({:?}, {}s) is exceeded; a bundle this old cannot vouch for the attempt (dl0.1)",
                        kind, name, observed_s, age, limit.as_ref().unwrap(), window
                    ),
                    None,
                    record,
                ));
            }
        }
        Ok(())
    };
    if let Some(surfaces) = bundle.get("extracted").and_then(|e| e.as_map()) {
        for (name, entry) in surfaces {
            check_entry("extracted surface", &sym_name(name), entry)?;
        }
    }
    if let Some(states) = bundle.get("machines").and_then(|m| m.as_map()) {
        for (name, entry) in states {
            check_entry("machine state", &sym_name(name), entry)?;
        }
    }
    Ok(())
}

/// inv-11: the declared propagation chain must be what the bundle shows
/// actually enforcing — a print is not a gate.
fn eval_enforcement(
    declaration: &Value,
    bundle: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let prop_ref = p
        .get("propagation")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :enforcement missing :propagation (the declared chain carrying the gate's verdict to the transition guard)", barrier, i), origin_declared(p), record))?;
    let surface = p
        .get("extracted")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :enforcement missing :extracted — a propagation without a diff target is a promise, not a gate (inv-11)", barrier, i), origin_declared(p), record))?;
    // Evidence family (campanas-8ri): :enforcement needs a usable declared
    // side — contradicted evidence refuses before the chain diff.
    let declared_spec = usable_declared_field(declaration, &prop_ref, PredicateClass::Enforcement, &machine_sym, machine, barrier, i, p, record)?;
    let nil = Value::Nil();
    let declared = declared_spec.get("value").or_else(|| declared_spec.get("default").and_then(|d| d.get("value"))).unwrap_or(&nil);
    let extracted_v = bundle.get("extracted").unwrap_or(bundle);
    let entry = bundle.get("extracted").and_then(|e| lookup(e, &surface)).ok_or_else(|| {
        refuse(machine_sym.clone(),
            "inv-11",
            PredicateClass::Enforcement,
            EvidenceState::Unknown,
            format!(
                "inv-11 (machine {}): barrier {} precondition {} — enforcement surface {:?} absent from bundle; cannot confirm the declared chain enforces (fail-closed)",
                machine, barrier, i, surface
            ),
            origin_extracted(extracted_v),
            record,
        )
    })?;
    match entry.get("evidence-state").map(sym_name).as_deref() {
        Some("known") => {}
        Some(other) => {
            return Err(refuse(machine_sym.clone(),
                "inv-11",
                PredicateClass::Enforcement,
                if other == "stale" { EvidenceState::Stale } else { EvidenceState::Unknown },
                format!(
                    "inv-11 (machine {}): barrier {} precondition {} — enforcement surface {:?} evidence is :{} (fail-closed)",
                    machine, barrier, i, surface, other
                ),
                origin_extracted(entry),
                record,
            ))
        }
        None => {
            return Err(refuse(machine_sym.clone(),
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                    barrier, i, surface
                ),
                origin_extracted(entry),
                record,
            ))
        }
    }
    let extracted_value = entry.get("value").ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: bundle surface {:?} malformed — missing :value (bundle shape)",
                barrier, i, surface
            ),
            origin_extracted(entry),
            record,
        )
    })?;
    if declared == extracted_value {
        Ok(())
    } else {
        Err(refuse(machine_sym.clone(),
            "inv-11",
            PredicateClass::Enforcement,
            EvidenceState::Contradicted,
            format!(
                "inv-11 (machine {}): barrier {} precondition {} — the gate ran but the declared propagation is not what enforces: declared {} != extracted {} (a print is not a gate)",
                machine, barrier, i, short(declared), short(extracted_value)
            ),
            origin_declared(declared),
            record,
        ))
    }
}

/// inv-7 (locked) / inv-12 (unlockable): the field's evidence must be
/// VERIFIED — a declared claim is not drill evidence (dl0.6) — and the
/// bundle must show the same evidence value (dl0.8: a declaration cannot
/// verify itself). `:unknown` proceeds only on a complete AND all-true
/// default-safety record, and never on non-low-risk work — a default
/// cannot stand in for a restore drill (dl0.7 wins the dl0.7/dl0.8
/// disagreement; c5's rehearsal shape keeps the low-risk default).
#[allow(clippy::too_many_arguments)] // internal dispatch; every arg is load-bearing
fn eval_verification(
    declaration: &Value,
    bundle: &Value,
    barrier_kind: &str,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    op_kind: &str,
    risk_class: &str,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    let field = p
        .get("field")
        .map(sym_name)
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :verification missing :field", barrier, i), origin_declared(p), record))?;
    let not = p
        .get("not")
        .and_then(|v| v.as_sym())
        .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :verification missing :not (the evidence state that must refuse)", barrier, i), origin_declared(p), record))?;
    let not_state = EvidenceState::from_sym(not).ok_or_else(|| {
        refuse(machine_sym.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: :not :{} is not one of the eight evidence states",
                barrier, i, not.name
            ),
            origin_declared(p),
            record,
        )
    })?;
    let (inv, why) = if barrier_kind == "unlockable" {
        ("inv-12", "unlockable joins re-verify the post-join state")
    } else {
        ("inv-7", "the undo path is verified, not declared")
    };
    let spec = field_spec(declaration, &field).ok_or_else(|| {
        refuse(machine_sym.clone(),
            inv,
            PredicateClass::Verification,
            EvidenceState::Unknown,
            format!(
                "{} (machine {}): barrier {} precondition {} — field {:?} does not resolve to a declared field",
                inv, machine, barrier, i, field
            ),
            origin_declared(p),
            record,
        )
    })?;
    let evidence = spec.get("evidence-state").map(sym_name).unwrap_or_else(|| "unknown".into());
    if evidence == not.name {
        return Err(refuse(machine_sym.clone(),
            inv,
            PredicateClass::Verification,
            not_state,
            format!(
                "{} (machine {}): barrier {} precondition {} — field {:?} evidence is :{}, must not be :{} ({})",
                inv, machine, barrier, i, field, evidence, not.name, why
            ),
            origin_declared(spec),
            record,
        ));
    }
    if evidence == "unknown" {
        // Default-safety: the record must be complete (schema) AND all-true
        // (dl0.7) — and even then it stands in for the drill only on
        // :low-risk work (c5's rehearsal shape).
        check_declared_evidence(spec, &field, PredicateClass::Verification, &machine_sym, machine, barrier, i, record)?;
        if spec.get("default").is_none() {
            return Err(refuse(machine_sym.clone(),
                inv,
                PredicateClass::Verification,
                EvidenceState::Unknown,
                format!(
                    "{} (machine {}): barrier {} precondition {} — field {:?} evidence is :unknown with no default-safety record; unknown evidence on a required field refuses (fail-closed)",
                    inv, machine, barrier, i, field
                ),
                origin_declared(spec),
                record,
            ));
        }
        if risk_class != "low" {
            return Err(refuse(machine_sym.clone(),
                inv,
                PredicateClass::Verification,
                EvidenceState::Unknown,
                format!(
                    "{} (machine {}): barrier {} precondition {} — field {:?} evidence is :unknown with only a default-safety record on a :{} :{} — a default cannot stand in for a restore drill; the bundle must show it (dl0.7)",
                    inv, machine, barrier, i, field, op_kind, risk_class
                ),
                origin_declared(spec),
                record,
            ));
        }
        return Ok(());
    }
    if evidence != "verified" {
        return Err(refuse(machine_sym.clone(),
            inv,
            PredicateClass::Verification,
            EvidenceState::Declared,
            format!(
                "{} (machine {}): barrier {} precondition {} — field {:?} evidence is :{} — restore is verified, not declared (a declared claim is not drill evidence)",
                inv, machine, barrier, i, field, evidence
            ),
            origin_declared(spec),
            record,
        ));
    }
    // dl0.8: the bundle must show the field's surface — known evidence, and
    // the SAME value the declaration claims (the drill that was observed is
    // the drill that was declared).
    let nil = Value::Nil();
    let extracted_v = bundle.get("extracted").unwrap_or(&nil);
    let surface = bundle.get("extracted").and_then(|e| lookup(e, &field)).ok_or_else(|| {
        refuse(machine_sym.clone(),
            inv,
            PredicateClass::Verification,
            EvidenceState::Unknown,
            format!(
                "{} (machine {}): barrier {} precondition {} — the bundle shows no :{} surface: a declaration cannot verify itself — the bundle must show the drill (dl0.8)",
                inv, machine, barrier, i, field
            ),
            origin_extracted(extracted_v),
            record,
        )
    })?;
    match surface.get("evidence-state").map(sym_name).as_deref() {
        Some("known") => {}
        Some(other) => {
            return Err(refuse(machine_sym.clone(),
                inv,
                PredicateClass::Verification,
                if other == "unknown" { EvidenceState::Unknown } else { EvidenceState::Stale },
                format!(
                    "{} (machine {}): barrier {} precondition {} — bundle surface :{} evidence is :{} — a drill nobody could observe is not verified (fail-closed)",
                    inv, machine, barrier, i, field, other
                ),
                origin_extracted(surface),
                record,
            ))
        }
        None => {
            return Err(refuse(machine_sym.clone(),
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                    barrier, i, field
                ),
                origin_extracted(surface),
                record,
            ))
        }
    }
    let observed_value = surface.get("value").unwrap_or(&nil);
    let declared_value = spec.get("value").unwrap_or(&nil);
    if observed_value != declared_value {
        return Err(refuse(machine_sym.clone(),
            inv,
            PredicateClass::Verification,
            EvidenceState::Contradicted,
            format!(
                "{} (machine {}): barrier {} precondition {} — the drill that was observed ({}) is not the one that was declared ({}) — verification compares values",
                inv, machine, barrier, i, short(observed_value), short(declared_value)
            ),
            origin_extracted(surface),
            record,
        ));
    }
    Ok(())
}

/// inv-10: `:principal` + `:session-kind` must resolve to non-empty
/// identifier values — authorization is an identifier, never a flag.
fn eval_authorization(
    declaration: &Value,
    machine: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let machine_sym = p.get("machine").and_then(|m| m.as_sym()).cloned();
    for refkey in ["principal", "session-kind"] {
        let field = p
            .get(refkey)
            .map(sym_name)
            .ok_or_else(|| refuse(machine_sym.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :{} must be a field reference keyword (inv-10)", barrier, i, refkey), origin_declared(p), record))?;
        let spec = field_spec(declaration, &field).ok_or_else(|| {
            refuse(
                machine_sym.clone(),
                "inv-10",
                PredicateClass::Authorization,
                EvidenceState::Unknown,
                format!(
                    "inv-10 (machine {}): barrier {} precondition {} — :{} {:?} does not resolve to a declared field",
                    machine, barrier, i, refkey, field
                ),
                origin_declared(p),
                record,
            )
        })?;
        // Evidence family (campanas-8ri): identifiers carry the same
        // allowlist — contradicted/stale identity evidence refuses before
        // the identifier comparison (principal-contradicted,
        // principal-stale, attempt-id-contradicted).
        check_declared_evidence(spec, &field, PredicateClass::Authorization, &machine_sym, machine, barrier, i, record)?;
        let unknown = spec.get("evidence-state").map(sym_name).as_deref() == Some("unknown");
        if unknown && spec.get("default").is_none() {
            return Err(refuse(
                machine_sym.clone(),
                "inv-10",
                PredicateClass::Authorization,
                EvidenceState::Unknown,
                format!(
                    "inv-10 (machine {}): barrier {} precondition {} — :{} evidence is :unknown with no default-safety record (fail-closed)",
                    machine, barrier, i, refkey
                ),
                origin_declared(spec),
                record,
            ));
        }
        let value = match spec.get("value").or_else(|| spec.get("default").and_then(|d| d.get("value"))) {
            Some(v) => v,
            None => {
                return Err(refuse(
                    machine_sym.clone(),
                    "inv-10",
                    PredicateClass::Authorization,
                    EvidenceState::Unknown,
                    format!(
                        "inv-10 (machine {}): barrier {} precondition {} — :{} field carries no identifier value (nil is not an identifier)",
                        machine, barrier, i, refkey
                    ),
                    origin_declared(spec),
                    record,
                ))
            }
        };
        let identifier = match &value.kind {
            ValueKind::Str(s) => !s.is_empty(),
            ValueKind::Keyword(_) | ValueKind::Symbol(_) => true,
            _ => false,
        };
        if !identifier {
            return Err(refuse(
                machine_sym.clone(),
                "inv-10",
                PredicateClass::Authorization,
                EvidenceState::Declared,
                format!(
                    "inv-10 (machine {}): barrier {} precondition {} — :{} must be a non-empty identifier, got {} (authorization is an identifier, never a checked flag)",
                    machine, barrier, i, refkey, short(value)
                ),
                origin_declared(value),
                record,
            ));
        }
    }
    Ok(())
}

/// Presence: the field resolves (with default-safety); on `:M-record` it is
/// inv-8 — the attempt id must not already sit in the record registry.
#[allow(clippy::too_many_arguments)] // internal dispatch; every arg is load-bearing
fn eval_presence(
    declaration: &Value,
    bundle: &Value,
    machine: &Option<Sym>,
    machine_name: &str,
    barrier: &str,
    i: usize,
    p: &Value,
    record: &Value,
) -> Result<(), Box<RefusalVerdict>> {
    let field = p
        .get("field")
        .map(sym_name)
        .ok_or_else(|| refuse(machine.clone(), "schema", PredicateClass::Presence, EvidenceState::Unknown, format!("barrier {} precondition {}: :presence missing :field", barrier, i), origin_declared(p), record))?;
    // Evidence family (campanas-8ri): a presence check consumes the field's
    // identity — contradicted/stale evidence refuses, unknown refuses
    // without a default (the machine-specific checks below still fire).
    let spec = usable_declared_field(declaration, &field, PredicateClass::Presence, machine, machine_name, barrier, i, p, record)?;
    // The identity itself must carry a value — nil evidence is not an
    // attempt id (evidence/attempt-id-nil).
    let nil = Value::Nil();
    let identity = spec.get("value").or_else(|| spec.get("default").and_then(|d| d.get("value"))).unwrap_or(&nil);
    if matches!(identity.kind, ValueKind::Nil) {
        return Err(refuse(machine.clone(),
            "schema",
            PredicateClass::Presence,
            EvidenceState::Unknown,
            format!(
                "barrier {} precondition {}: field {:?} carries no identity value (nil) — presence cannot confirm what is not there (fail-closed)",
                barrier, i, field
            ),
            origin_declared(spec),
            record,
        ));
    }
    if machine_name != "M-record" {
        return Ok(());
    }
    // inv-8: the slot must be open — the attempt id must be new.
    let extracted_v = bundle.get("extracted").unwrap_or(bundle);
    let registry = bundle
        .get("extracted")
        .and_then(|e| lookup(e, "record-registry"))
        .ok_or_else(|| {
            refuse(
                machine.clone(),
                "inv-8",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "inv-8 (machine M-record): barrier {} precondition {} — record registry absent from bundle; cannot confirm the attempt slot is open (fail-closed)",
                    barrier, i
                ),
                origin_extracted(extracted_v),
                record,
            )
        })?;
    match registry.get("evidence-state").map(sym_name).as_deref() {
        Some("known") => {}
        Some(other) => {
            return Err(refuse(
                machine.clone(),
                "inv-8",
                PredicateClass::Presence,
                if other == "stale" { EvidenceState::Stale } else { EvidenceState::Unknown },
                format!(
                    "inv-8 (machine M-record): barrier {} precondition {} — record registry evidence is :{} (fail-closed)",
                    barrier, i, other
                ),
                origin_extracted(registry),
                record,
            ))
        }
        None => {
            return Err(refuse(machine.clone(),
                "schema",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "barrier {} precondition {}: bundle surface {:?} malformed — missing :evidence-state (bundle shape)",
                    barrier, i, "record-registry"
                ),
                origin_extracted(registry),
                record,
            ))
        }
    }
    let value = spec
        .get("value")
        .or_else(|| spec.get("default").and_then(|d| d.get("value")))
        .ok_or_else(|| {
            refuse(
                machine.clone(),
                "inv-8",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "inv-8 (machine M-record): barrier {} precondition {} — :field {:?} has no attempt id",
                    barrier, i, field
                ),
                origin_declared(spec),
                record,
            )
        })?;
    let nil = Value::Nil();
    let registry_value = registry.get("value").unwrap_or(&nil);
    let items = collection_items(registry_value)
        .ok_or_else(|| {
            refuse(
                machine.clone(),
                "inv-8",
                PredicateClass::Presence,
                EvidenceState::Unknown,
                format!(
                    "inv-8 (machine M-record): barrier {} precondition {} — record registry is not a collection ({})",
                    barrier, i, short(registry_value)
                ),
                origin_extracted(registry),
                record,
            )
        })?;
    if items.iter().any(|x| x == &value) {
        return Err(refuse(
            machine.clone(),
            "inv-8",
            PredicateClass::Presence,
            EvidenceState::Contradicted,
            format!(
                "inv-8 (machine M-record): barrier {} precondition {} — attempt id {} is already recorded: one record per ATTEMPT (inv-8)",
                barrier, i, short(value)
            ),
            origin_extracted(registry),
            record,
        ));
    }
    Ok(())
}

// --- lookup helpers ----------------------------------------------------------

/// Namespace-blind Sym-keyed map lookup (value.rs `Value::get` conventions,
/// generalized to arbitrary key values, not just unnamespaced keywords).
fn lookup<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_map()?.iter().find(|(k, _)| sym_name(k) == name).map(|(_, v)| v)
}

/// The declared side's origin: which input the value came from plus its
/// reader span (None for fixture-built declarations).
fn origin_declared(v: &Value) -> Option<Origin> {
    origin(Input::Declaration, v)
}

/// The extracted side's origin — used when the offending value lives in
/// the bundle (see the origin rule in the module doc).
fn origin_extracted(v: &Value) -> Option<Origin> {
    origin(Input::Extraction, v)
}

fn origin(input: Input, v: &Value) -> Option<Origin> {
    v.span.map(|span| Origin { input, span })
}

/// Resolve a field name against a declaration: the full `:fields` map entry
/// (fields live at declaration top level per schema.rs shape).
fn field_spec<'a>(declaration: &'a Value, field: &str) -> Option<&'a Value> {
    lookup(declaration.get("fields")?, field)
}

/// Resolve a field name to its declared `:value`.
fn resolve_declared<'a>(declaration: &'a Value, field: &str) -> Option<&'a Value> {
    field_spec(declaration, field)?.get("value")
}

/// Collection items for set-relation checks (C3): vectors and sets.
fn collection_items(v: &Value) -> Option<Vec<&Value>> {
    match &v.kind {
        ValueKind::Vector(items) => Some(items.iter().collect()),
        ValueKind::Set(items) => Some(items.iter().collect()),
        _ => None,
    }
}

/// Reference-name rendering: the Sym's name, namespace-blind.
fn sym_name(v: &Value) -> String {
    v.as_sym().map(|s| s.name.clone()).unwrap_or_else(|| format!("{:?}", v.kind))
}

/// inv-5 for str/digest-valued comparisons, inv-6 for collection-valued
/// (Set/Vector, and Map — a config-digests map vs the installed set is
/// declaration==extraction coverage, P2/E1) — see module doc.
/// `:mutually-exclusive` never routes through here: the relation IS the R2
/// secret-free shape, so its violations carry inv-15 directly.
fn invariant(declared: &Value) -> &'static str {
    match &declared.kind {
        ValueKind::Set(_) | ValueKind::Vector(_) | ValueKind::Map(_) => "inv-6",
        _ => "inv-5",
    }
}

/// Short, 2am-readable rendering of a non-symbol value for refusal details
/// (mirrors schema.rs's private renderer; kept local so the refusal text
/// contract of this module stays self-contained).
fn short(v: &Value) -> String {
    match &v.kind {
        ValueKind::Str(s) => format!("string {:?}", s),
        ValueKind::Keyword(s) | ValueKind::Symbol(s) => format!("sym {:?}", s.name),
        ValueKind::Bool(b) => format!("bool {:?}", b),
        ValueKind::Int(i) => format!("int {:?}", i),
        ValueKind::FloatBits(_) => "float".into(),
        ValueKind::Map(_) => "map".into(),
        ValueKind::Set(s) => format!("set of {}", s.len()),
        ValueKind::Vector(v) => format!("vector of {}", v.len()),
        ValueKind::Nil => "nil".into(),
        ValueKind::Tagged { .. } => "tagged".into(),
    }
}

/// Refusal verdict builder: barrier-level refusals name their machine.
///
/// dl0.17: the detail is REDACTED here — this is the single construction
/// chokepoint for evaluation refusals (schema/read refusals redact in
/// verdict.rs), so a value that reached a diagnostic can never reach an
/// emission with its secret shape intact.
fn refuse(
    machine: Option<Sym>,
    invariant_id: &str,
    predicate_class: PredicateClass,
    evidence_state: EvidenceState,
    detail: String,
    origin: Option<Origin>,
    record: &Value,
) -> Box<RefusalVerdict> {
    Box::new(RefusalVerdict {
        first_unmet_machine: machine,
        invariant_id: invariant_id.into(),
        predicate_class,
        evidence_state,
        detail: redact(&detail),
        origin,
        record_event: record.clone(),
    })
}

/// Refusal with no machine (declaration-shape problems at this layer).
fn refuse_none(predicate_class: PredicateClass, detail: &str, origin: Option<Origin>, record: &Value) -> Box<RefusalVerdict> {
    refuse(None, "schema", predicate_class, EvidenceState::Unknown, detail.to_string(), origin, record)
}
