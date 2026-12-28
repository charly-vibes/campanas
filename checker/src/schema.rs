//! Machine-table, declaration and barrier schema — structural, fail-closed
//! validation (P0). Checks:
//! - machine references must exist in the table (EDGE-001: unknown machine
//!   is itself a Presence refusal, never a silent ignore)
//! - barriers carry a non-empty, ordered precondition vector
//! - fields carry a closed epistemic class and evidence state
//! - predicates come from the closed eight-class vocabulary
//!
//! Invariant *checking* (comparing declaration vs extraction bundle) is
//! P1/P2 and lives elsewhere; this module only decides "is this a shape the
//! checker can reason about".

use crate::time::parse_duration;
use crate::value::{Span, Sym, Value, ValueKind};

/// The canonical machine table, embedded at compile time: the derivation
/// flags adopters may not drop (dl0.22 — resolved: inherit, never drop) and
/// the operation-keyed required-check seed (dl0.9) are CHECKER-owned rules
/// the input table cannot weaken.
const CANONICAL_TABLE: &str = include_str!("../table.edn");

/// One required check: a machine (optionally pinned to a passing state)
/// that must appear as a checked precondition for the operation to be
/// evaluable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequiredCheck {
    pub machine: Sym,
    pub state: Option<Sym>,
}

/// The eight refusal-predicate classes (declaration taxonomy, finding 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PredicateClass {
    Presence,
    NonEmptiness,
    Consistency,
    Feasibility,
    Authorization,
    Freshness,
    Enforcement,
    Verification,
}

impl PredicateClass {
    /// Closed vocabulary: unnamespaced only — a namespaced predicate
    /// (`:schema/consistency`) refuses as unknown, by design.
    pub fn from_sym(s: &Sym) -> Option<PredicateClass> {
        match (s.ns.as_deref(), s.name.as_str()) {
            (None, "presence") => Some(PredicateClass::Presence),
            (None, "non-empty-set") => Some(PredicateClass::NonEmptiness),
            (None, "consistency") => Some(PredicateClass::Consistency),
            (None, "feasibility") => Some(PredicateClass::Feasibility),
            (None, "authorization") => Some(PredicateClass::Authorization),
            (None, "freshness") => Some(PredicateClass::Freshness),
            (None, "enforcement") => Some(PredicateClass::Enforcement),
            (None, "verification") => Some(PredicateClass::Verification),
            _ => None,
        }
    }
}

/// A schema-level refusal: the declaration is not a shape the checker can
/// reason about. Predicate class is `Presence` for every schema refusal in
/// P0 (something required is missing/unknown); richer classes arrive with
/// the invariant checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub predicate: PredicateClass,
    pub detail: String,
    /// Reader span of the offending value (§campanas-7se): the declaration/
    /// table value that failed validation. `None` for fixture-built values
    /// — the stderr line degrades gracefully, naming no file:line.
    pub origin: Option<Span>,
}

impl Refusal {
    /// Presence refusal on `offender`: the value that failed validation.
    /// Fixture-built offenders carry no span, so the origin degrades to
    /// None and the CLI prints no file:line.
    fn presence(offender: &Value, detail: impl Into<String>) -> Refusal {
        Refusal {
            predicate: PredicateClass::Presence,
            detail: detail.into(),
            origin: offender.span,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MachineKind {
    Admission,
    Exposure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineDef {
    pub kind: MachineKind,
    /// Closed outcome taxonomy (inv-3): the outcome set declared per kind.
    pub outcomes: Vec<Sym>,
    /// v0.2 (C6, census campanas-ebq): machinery deliberately absent in this
    /// version; references refuse loudly instead of trapping bootstrap.
    pub declared_empty: bool,

    /// P3 (R6): gating this machine writes the attempt's record — the
    /// declaration must carry operator identity (:principal + :session-kind
    /// as identifier fields). The machine table owns the required-set
    /// derivation; the canonical table marks M-record.
    pub requires_operator: bool,

    /// P3 (R8): gating this machine is a mutating transition over a
    /// resource surface — the declaration must carry a non-empty,
    /// well-formed runtime-constraint block (inv-16). The canonical table
    /// marks M-install.
    pub requires_constraints: bool,

    /// State family (campanas-4y0): only a machine's PASSING states satisfy
    /// a `:state` clause — observing a failed state does not satisfy the
    /// gate. Table-declared per machine in the machine's own vocabulary
    /// (explicit inheritance: by-name defaulting breaks on adopter
    /// vocabulary drift); a subset of `:outcomes`.
    pub passing: Vec<Sym>,

    /// Failure states admissible ONLY as a documented reason: keyed by
    /// operation kind (`:rollback` may observe `M-verify :fail` as the
    /// documented reason it rolls back). Satisfiable only when the
    /// declaration carries a non-nil `:reason` field.
    pub reason_ok: std::collections::BTreeMap<String, Vec<Sym>>,

    // P1 (deferred, RO5U-002): `states` and transition guards land here when
    // barrier evaluation arrives; precondition `:state` membership is then
    // validated against `states`. Until then `:state` is unvalidated.
}

/// Short, 2am-readable rendering of a non-symbol value for refusal details.
fn short(v: &Value) -> String {
    match &v.kind {
        ValueKind::Str(s) => format!("string {:?}", s),
        ValueKind::Keyword(s) | ValueKind::Symbol(s) => format!("sym {:?}", s.name),
        ValueKind::Bool(b) => format!("bool {:?}", b),
        ValueKind::Int(i) => format!("int {:?}", i),
        ValueKind::FloatBits(_) => "float".into(),
        ValueKind::Map(_) => "map".into(),
        ValueKind::Set(_) => "set".into(),
        ValueKind::Vector(_) => "vector".into(),
        ValueKind::Nil => "nil".into(),
        ValueKind::Tagged { .. } => "tagged".into(),
    }
}

/// The four epistemic classes (declaration taxonomy, finding 1): every
/// declared field carries exactly one.
fn epistemic_class(s: &Sym) -> Option<()> {
    match (s.ns.as_deref(), s.name.as_str()) {
        (None, "declarable") | (None, "extractable") | (None, "observable")
        | (None, "decided") => Some(()),
        _ => None,
    }
}

/// The eight evidence states (declaration taxonomy, finding 2): an
/// assertion's evidence is a first-class fact the checker tracks.
fn evidence_state(s: &Sym) -> Option<()> {
    match (s.ns.as_deref(), s.name.as_str()) {
        (None, "declared") | (None, "extracted") | (None, "executed")
        | (None, "observed") | (None, "verified") | (None, "stale")
        | (None, "unknown") | (None, "contradicted") => Some(()),
        _ => None,
    }
}

/// The barrier/join kinds (design v0.1, join semantics).
fn barrier_kind(s: &Sym) -> Option<()> {
    match (s.ns.as_deref(), s.name.as_str()) {
        (None, "locked") | (None, "unlockable") => Some(()),
        _ => None,
    }
}

/// Closed-map validation (campanas-cse, shape family): every map the checker
/// reads is closed — a key the schema does not declare refuses with the
/// offending key and location. A typo (`:flip-tol` for `:flip-tool`, `:stat`
/// for `:state`, `:evidense-state` for `:evidence-state`) must refuse, never
/// silently skip the check the intended key would have triggered: failure-open
/// is the typo's direction.
fn closed_keys(v: &Value, allowed: &[&str], what: &str) -> Result<(), Refusal> {
    let Some(m) = v.as_map() else { return Ok(()) };
    for (k, _) in m {
        let ok = k
            .as_sym()
            .is_some_and(|s| s.ns.is_none() && allowed.contains(&s.name.as_str()));
        if !ok {
            let name = k
                .as_sym()
                .map(|s| format!(":{}", s.name))
                .unwrap_or_else(|| short(k));
            return Err(Refusal::presence(k, format!(
                "{what}: unknown key {name} — a misspelled key silently drops a check (closed shape at every level)"
            )));
        }
    }
    Ok(())
}

/// The machine table as data: what every machine reference must resolve to.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct MachineTable {
    pub machines: std::collections::BTreeMap<Sym, MachineDef>,
    /// Operation-keyed required checks: canonical seed + input-table
    /// additions (add-only — the canonical entries cannot be dropped).
    pub required_checks: std::collections::BTreeMap<String, Vec<RequiredCheck>>,
    /// dl0.1: the default bundle-age limit (raw ISO-8601 duration string).
    /// Where declared, a stale bundle refuses and every dated entry must
    /// carry its `:observed-at`. Adopter tables may declare it LARGER than
    /// the canonical limit, never smaller (same add-only shape as required
    /// checks). The canonical table does not declare one yet — adoption
    /// sequencing rides dl0.26/dl0.27.
    pub max_bundle_age: Option<String>,
}

/// Keys a machine-table entry may carry. `:passing`/`:reason-ok-by-op` are
/// the state-family data (inert until that rule lands); `:required-checks`
/// rides at the table's top level.
const MACHINE_ENTRY_KEYS: &[&str] = &[
    "kind",
    "outcomes",
    "declared-empty",
    "requires-operator",
    "requires-constraints",
    "passing",
    "reason-ok-by-op",
];

/// Parse an `:required-checks` map: operation kind → vector of
/// `{:machine … :state …?}` entries. Input-table entries must reference
/// machines the input declares; canonical entries are trusted (they may
/// name machines a minimal table does not carry — the required check is
/// then unsatisfiable and refuses at compare time, which is the honest
/// verdict for a declaration that cannot meet the canonical set).
fn parse_required_checks(
    v: &Value,
    machines: &std::collections::BTreeMap<Value, Value>,
    trusted: bool,
    source: &str,
) -> Result<std::collections::BTreeMap<String, Vec<RequiredCheck>>, Refusal> {
    let mut out = std::collections::BTreeMap::new();
    let Some(m) = v.as_map() else {
        return Err(Refusal::presence(v, format!(
            "{source}: :required-checks must be a map of operation kind to check vectors"
        )));
    };
    for (op, checks) in m {
        let op = op.as_sym().map(|s| s.name.clone()).ok_or_else(|| {
            Refusal::presence(op, format!("{source}: :required-checks keys must be operation kinds"))
        })?;
        let entries = checks.as_vector().ok_or_else(|| Refusal::presence(checks, format!(
            "{source}: :required-checks :{} must be a vector of check entries",
            op
        )))?;
        let mut list = Vec::new();
        for c in entries {
            closed_keys(c, &["machine", "state"], &format!("{source}: :required-checks :{} entry", op))?;
            let machine = c.get("machine").and_then(|m| m.as_sym()).cloned().ok_or_else(|| {
                Refusal::presence(c, format!("{source}: :required-checks :{} entry missing :machine", op))
            })?;
            if !trusted && !machines.keys().any(|k| k.as_sym().is_some_and(|s| *s == machine)) {
                return Err(Refusal::presence(c, format!(
                    "{source}: :required-checks :{} names machine {:?} which the table does not declare",
                    op, machine.name
                )));
            }
            let state = c.get("state").and_then(|s| s.as_sym()).cloned();
            list.push(RequiredCheck { machine, state });
        }
        out.insert(op, list);
    }
    Ok(out)
}

/// Validate the machine table's own shape.
pub fn validate_table(v: &Value) -> Result<MachineTable, Refusal> {
    closed_keys(v, &["machines", "invariants", "required-checks", "max-bundle-age"], "machine table")?;
    if let Some(invariants) = v.get("invariants").and_then(|i| i.as_vector()) {
        for entry in invariants {
            closed_keys(entry, &["id", "predicate", "name"], "table :invariants entry")?;
        }
    }
    let machines = v
        .get("machines")
        .and_then(|m| m.as_map())
        .ok_or_else(|| Refusal::presence(v, "machine table: missing or non-map :machines"))?;
    if machines.is_empty() {
        return Err(Refusal::presence(v, "machine table: empty :machines"));
    }
    let mut table = MachineTable::default();
    for (id, def) in machines {
        let id = id
            .as_sym()
            .ok_or_else(|| Refusal::presence(id, format!("machine table: machine id {:?} is not a symbol/keyword", id)))?;
        let kind = def
            .get("kind")
            .and_then(|k| k.as_sym())
            .ok_or_else(|| Refusal::presence(def, format!("machine {}: missing :kind", id.name)))?;
        closed_keys(def, MACHINE_ENTRY_KEYS, &format!("machine {}", id.name))?;
        let kind = match (kind.ns.as_deref(), kind.name.as_str()) {
            (None, "admission") => MachineKind::Admission,
            (None, "exposure") => MachineKind::Exposure,
            _ => return Err(Refusal::presence(def, format!("machine {}: unknown :kind {:?}", id.name, kind.name))),
        };
        let entries: Vec<&Value> = match def.get("outcomes") {
            Some(o) => match &o.kind {
                ValueKind::Set(s) => s.iter().collect(),
                ValueKind::Vector(s) => s.iter().collect(),
                _ => Vec::new(),
            },
            None => Vec::new(),
        };
        // C6: the flag, when present, must be exactly true — "declared-empty
        // \"yes\"" is a malformed declaration, not an empty machine. The same
        // exact-true discipline governs the P3 derivation flags (R6/R8): a
        // truthy non-boolean is a malformed table, not a derived requirement.
        let declared_empty = match def.get("declared-empty") {
            None => false,
            Some(flag) if matches!(flag.kind, ValueKind::Bool(true)) => true,
            Some(other) => {
                return Err(Refusal::presence(other, format!(
                    "machine {}: :declared-empty must be exactly true, got {}",
                    id.name,
                    short(other)
                )))
            }
        };
        let requires_operator = exact_true_flag(def, "requires-operator", &id.name)?;
        let requires_constraints = exact_true_flag(def, "requires-constraints", &id.name)?;
        let collected: Vec<Sym> = entries
            .into_iter()
            .map(|x| match x.as_sym() {
                Some(sym) => Ok(sym.clone()),
                None => Err(Refusal::presence(x, format!(
                    "machine {}: outcome entry {} is not a symbol/keyword (fail-closed: never silently dropped)",
                    id.name,
                    short(x)
                ))),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if collected.is_empty() {
            if declared_empty {
                // C6: declared-empty machines carry no outcome taxonomy —
                // nothing behind them can succeed or fail.
                table.machines.insert(
                    id.clone(),
                    MachineDef { kind, outcomes: collected, declared_empty: true, requires_operator, requires_constraints, passing: Vec::new(), reason_ok: Default::default() },
                );
                continue;
            }
            return Err(Refusal::presence(def, format!(
                "machine {}: missing, malformed or empty :outcomes (closed outcome taxonomy, inv-3)",
                id.name
            )));
        }
        // State family (campanas-4y0): the passing subset is REQUIRED — a
        // table without it leaves every state clause unevaluable, and the
        // failure-open default (all outcomes) is what allowed red gates to
        // satisfy gate clauses. Subset of :outcomes, non-empty.
        let passing = match def.get("passing") {
            None => {
                return Err(Refusal::presence(def, format!(
                    "machine {}: missing :passing — only a machine's passing states satisfy a :state clause; declare the passing subset of :outcomes (campanas-4y0)",
                    id.name
                )))
            }
            Some(pv) => {
                let entries: Vec<&Value> = match &pv.kind {
                    ValueKind::Set(s) => s.iter().collect(),
                    ValueKind::Vector(s) => s.iter().collect(),
                    _ => {
                        return Err(Refusal::presence(pv, format!(
                            "machine {}: :passing must be a vector or set of outcome states",
                            id.name
                        )))
                    }
                };
                let mut ps = Vec::new();
                for x in entries {
                    let sym = x.as_sym().ok_or_else(|| Refusal::presence(x, format!(
                        "machine {}: :passing entry {} is not a symbol/keyword",
                        id.name,
                        short(x)
                    )))?;
                    if !collected.iter().any(|o| o.name == sym.name) {
                        return Err(Refusal::presence(x, format!(
                            "machine {}: :passing state :{} is not in :outcomes (a passing state the machine cannot hold is a table defect)",
                            id.name, sym.name
                        )));
                    }
                    ps.push(sym.clone());
                }
                if ps.is_empty() {
                    return Err(Refusal::presence(pv, format!(
                        "machine {}: empty :passing — no :state clause could ever be satisfied (fail-closed)",
                        id.name
                    )));
                }
                ps
            }
        };
        let mut reason_ok: std::collections::BTreeMap<String, Vec<Sym>> = Default::default();
        if let Some(ro) = def.get("reason-ok-by-op") {
            let ops = ro.as_map().ok_or_else(|| Refusal::presence(ro, format!(
                "machine {}: :reason-ok-by-op must be a map of operation kind to failure states",
                id.name
            )))?;
            for (op, states) in ops {
                let op = op.as_sym().map(|s| s.name.clone()).ok_or_else(|| Refusal::presence(op, format!(
                    "machine {}: :reason-ok-by-op keys must be operation kinds",
                    id.name
                )))?;
                let entries: Vec<&Value> = match &states.kind {
                    ValueKind::Set(s) => s.iter().collect(),
                    ValueKind::Vector(s) => s.iter().collect(),
                    _ => return Err(Refusal::presence(states, format!(
                        "machine {}: :reason-ok-by-op :{} must be a vector or set of outcome states",
                        id.name, op
                    ))),
                };
                let mut list = Vec::new();
                for x in entries {
                    let sym = x.as_sym().ok_or_else(|| Refusal::presence(x, format!(
                        "machine {}: :reason-ok-by-op :{} entry {} is not a symbol/keyword",
                        id.name, op,
                        short(x)
                    )))?;
                    if !collected.iter().any(|o| o.name == sym.name) {
                        return Err(Refusal::presence(x, format!(
                            "machine {}: :reason-ok-by-op :{} state :{} is not in :outcomes",
                            id.name, op, sym.name
                        )));
                    }
                    list.push(sym.clone());
                }
                reason_ok.insert(op, list);
            }
        }
        table.machines.insert(
            id.clone(),
            MachineDef { kind, outcomes: collected, declared_empty, requires_operator, requires_constraints, passing, reason_ok },
        );
    }
    // dl0.22 resolved (required family): adopters inherit the canonical
    // derivation flags — they may add rules, never drop them. Only flags the
    // CANONICAL table marks are enforced; adopter outcome/passing
    // vocabularies legitimately differ and are not baseline-compared.
    let canonical = crate::read::read(CANONICAL_TABLE)
        .expect("embedded canonical table parses");
    let canon_machines = canonical
        .get("machines")
        .and_then(|m| m.as_map())
        .expect("canonical table carries :machines");
    for (id, cdef) in canon_machines {
        let Some(name) = id.as_sym().map(|s| s.name.clone()) else { continue };
        let Some(def) = machines.iter().find(|(k, _)| k.as_sym().is_some_and(|s| s.name == name)).map(|(_, d)| d) else {
            continue;
        };
        let canon_kind = cdef.get("kind").and_then(|k| k.as_sym()).map(|s| s.name.clone());
        let input_kind = def.get("kind").and_then(|k| k.as_sym()).map(|s| s.name.clone());
        if canon_kind != input_kind {
            return Err(Refusal::presence(def, format!(
                "machine {}: :kind {:?} != canonical {:?} — an adopter table may not re-kind a canonical machine (dl0.22)",
                name, input_kind, canon_kind
            )));
        }
        for flag in ["requires-operator", "requires-constraints", "declared-empty"] {
            let canon_true = cdef.get(flag).is_some_and(|f| matches!(f.kind, ValueKind::Bool(true)));
            let input_true = def.get(flag).is_some_and(|f| matches!(f.kind, ValueKind::Bool(true)));
            if canon_true && !input_true {
                return Err(Refusal::presence(def, format!(
                    "machine {}: canonical derivation flag :{} dropped — an adopter table may add rules, never drop them (dl0.22)",
                    name, flag
                )));
            }
        }
    }
    let nil = Value::Nil();
    let mut table = table;
    table.required_checks = parse_required_checks(
        canonical.get("required-checks").unwrap_or(&nil),
        machines,
        true,
        "canonical table",
    )?;
    if let Some(input_rc) = v.get("required-checks") {
        let input_parsed = parse_required_checks(input_rc, machines, false, "machine table")?;
        for (op, list) in input_parsed {
            table.required_checks.entry(op).or_default().extend(list);
        }
    }
    // dl0.1: the bundle-age limit. A duration string (ISO-8601, validated
    // here); the canonical limit cannot be relaxed downward by an input
    // table — an adopter may give itself MORE slack, never less (same
    // add-only shape as the required checks).
    table.max_bundle_age = match v.get("max-bundle-age") {
        Some(limit_v) => {
            let Some(limit_s) = limit_v.as_str() else {
                return Err(Refusal::presence(limit_v, format!(
                    "machine table: :max-bundle-age must be an ISO-8601 duration string (e.g. \"PT1H\")"
                )));
            };
            if parse_duration(limit_s).is_none() {
                return Err(Refusal::presence(limit_v, format!(
                    "machine table: :max-bundle-age {:?} is not an ISO-8601 duration",
                    limit_s
                )));
            }
            if let Some(canonical_limit) = canonical.get("max-bundle-age").and_then(|c| c.as_str()) {
                let (input_secs, canon_secs) = (parse_duration(limit_s), parse_duration(canonical_limit));
                if let (Some(i), Some(c)) = (input_secs, canon_secs) {
                    if i < c {
                        return Err(Refusal::presence(limit_v, format!(
                            "machine table: :max-bundle-age {:?} is below the canonical limit {:?} — an adopter table may relax the limit upward only (dl0.1)",
                            limit_s, canonical_limit
                        )));
                    }
                }
            }
            Some(limit_s.to_string())
        }
        None => canonical.get("max-bundle-age").and_then(|c| c.as_str()).map(|s| s.to_string()),
    };
    Ok(table)
}

/// P3 (R6/R8): a derivation flag must be exactly true when present — the
/// C6 exact-true discipline extended to the required-set derivation keys.
fn exact_true_flag(def: &Value, key: &str, machine: &str) -> Result<bool, Refusal> {
    match def.get(key) {
        None => Ok(false),
        Some(flag) if matches!(flag.kind, ValueKind::Bool(true)) => Ok(true),
        Some(other) => Err(Refusal::presence(other, format!(
            "machine {}: :{} must be exactly true, got {}",
            machine,
            key,
            short(other)
        ))),
    }
}

/// Validate a deployment declaration against a validated machine table.
/// Fail-closed: any unknown machine reference, empty barrier, malformed
/// field, or unknown predicate is a refusal.
pub fn validate_declaration(d: &Value, t: &MachineTable) -> Result<(), Refusal> {
    closed_keys(d, &["operation", "fields", "barriers"], "declaration")?;
    validate_operation(d)?;
    let op_kind = d
        .get("operation")
        .and_then(|o| o.get("kind"))
        .and_then(|k| k.as_sym())
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "?".into());
    // The documented-reason exception (state/rollback-because-live-fails): a
    // machine's failure state on an operation is admissible only when the
    // declaration carries a non-nil :reason field — a failing release is a
    // valid reason to roll back, never a valid thing to gate on silently.
    let has_reason = d
        .get("fields")
        .and_then(|f| f.get("reason"))
        .is_some_and(|r| !matches!(r.kind, ValueKind::Nil));
    validate_fields(d)?;
    validate_flip_tool_pin(d)?;
    validate_barriers(d, t, &op_kind, has_reason)?;
    validate_operator_identity(d, t)?;
    Ok(())
}

/// The operation's kind and risk class derive its required declaration set
/// (taxonomy: no universal mandatory schema) — both must be present.
/// v0.2 (C1, census F1): the kind vocabulary is closed — the kind selects
/// the applicable barrier set + required fields, so an unknown kind is not
/// a shape the checker can derive anything for.
fn validate_operation(d: &Value) -> Result<(), Refusal> {
    if let Some(op) = d.get("operation") {
        closed_keys(op, &["kind", "risk-class", "flip-tool"], ":operation")?;
    }
    let op = d.get("operation").unwrap_or(d);
    let kind = d
        .get("operation")
        .and_then(|o| o.get("kind").and_then(|k| k.as_sym()))
        .ok_or_else(|| Refusal::presence(op, "declaration: missing :operation :kind"))?;
    match (kind.ns.as_deref(), kind.name.as_str()) {
        (None, "deploy") | (None, "bootstrap") | (None, "rollback") | (None, "rehearsal") => {}
        _ => {
            return Err(Refusal::presence(op, format!(
                "declaration: unknown :operation :kind {:?} (closed vocabulary: deploy, bootstrap, rollback, rehearsal)",
                kind.name
            )))
        }
    }
    let risk = d
        .get("operation")
        .and_then(|o| o.get("risk-class").and_then(|k| k.as_sym()))
        .ok_or_else(|| Refusal::presence(op, "declaration: missing :operation :risk-class"))?;
    // Closed risk vocabulary (shape/risk-class): a misspelled class must not
    // pick a weaker rule set. Only :low exempts the required checks; every
    // other class derives them.
    match (risk.ns.as_deref(), risk.name.as_str()) {
        (None, "high") | (None, "medium") | (None, "low") => {}
        _ => {
            return Err(Refusal::presence(op, format!(
                "declaration: unknown :operation :risk-class {:?} (closed vocabulary: high, medium, low — a misspelled class must not pick a weaker rule set)",
                risk.name
            )))
        }
    }
    Ok(())
}

/// Every declared field carries a closed epistemic class + evidence state.
fn validate_fields(d: &Value) -> Result<(), Refusal> {
    let fields = d
        .get("fields")
        .and_then(|f| f.as_map())
        .ok_or_else(|| Refusal::presence(d, "declaration: missing or non-map :fields"))?;
    if fields.is_empty() {
        return Err(Refusal::presence(d, "declaration: empty :fields"));
    }
    for (name, spec) in fields {
        let name = name.as_sym().map(|s| s.name.as_str()).unwrap_or("?").to_string();
        closed_keys(spec, &["epistemic-class", "evidence-state", "value", "default"], &format!("field {}", name))?;
        let name = name.as_str();
        let ec = spec
            .get("epistemic-class")
            .and_then(|v| v.as_sym())
            .ok_or_else(|| Refusal::presence(spec, format!("field {}: missing :epistemic-class", name)))?;
        if epistemic_class(ec).is_none() {
            return Err(Refusal::presence(spec, format!("field {}: unknown :epistemic-class {:?}", name, ec.name)));
        }
        let ev = spec
            .get("evidence-state")
            .and_then(|v| v.as_sym())
            .ok_or_else(|| Refusal::presence(spec, format!("field {}: missing :evidence-state", name)))?;
        if evidence_state(ev).is_none() {
            return Err(Refusal::presence(spec, format!("field {}: unknown :evidence-state {:?}", name, ev.name)));
        }
        validate_default_record(name, spec)?;
    }
    Ok(())
}

/// v0.2 (C5, census F6): a field's default-safety record is validated for
/// COMPLETENESS (Presence) — all six justification flags, each boolean —
/// never for truth. Absent :default is fine; a partial record is not a
/// default the checker can reason about.
fn validate_default_record(name: &str, spec: &Value) -> Result<(), Refusal> {
    const FLAGS: [&str; 6] = [
        "deterministic",
        "documented",
        "reproducible",
        "non-destructive",
        "environment-independent",
        "risk-safe",
    ];
    let default = match spec.get("default") {
        None => return Ok(()),
        Some(d) if d.as_map().is_some() => d,
        Some(other) => {
            return Err(Refusal::presence(other, format!(
                "field {}: :default must be a map, got {}",
                name,
                short(other)
            )))
        }
    };
    default
        .get("value")
        .ok_or_else(|| Refusal::presence(default, format!("field {}: :default missing :value", name)))?;
    let justification_v = default.get("justification");
    let justification = justification_v
        .and_then(|j| j.as_map())
        .ok_or_else(|| Refusal::presence(default, format!("field {}: :default missing or non-map :justification", name)))?;
    closed_keys(default, &["value", "justification"], &format!("field {}: :default", name))?;
    closed_keys(
        justification_v.unwrap_or(default),
        &FLAGS,
        &format!("field {}: :default :justification", name),
    )?;
    for flag in FLAGS {
        match justification.get(&Value::k(flag)) {
            Some(b) if matches!(b.kind, ValueKind::Bool(_)) => {}
            Some(other) => {
                return Err(Refusal::presence(other, format!(
                    "field {}: :default :justification :{} must be a boolean, got {}",
                    name,
                    flag,
                    short(other)
                )))
            }
            None => {
                return Err(Refusal::presence(justification_v.unwrap_or(default), format!(
                    "field {}: :default :justification missing :{} (default-safety record must be complete)",
                    name, flag
                )))
            }
        }
    }
    Ok(())
}

/// Barriers: locked/unlockable kind, non-empty ordered preconditions, every
/// machine reference resolvable (EDGE-001), closed predicate enum.
/// P1 (deferred, RO5U-003): required-barrier derivation per operation
/// kind/risk class lands with the checker; an empty :barriers map passes
/// at schema level today by design.
fn validate_barriers(d: &Value, t: &MachineTable, op_kind: &str, has_reason: bool) -> Result<(), Refusal> {
    let barriers = d
        .get("barriers")
        .and_then(|b| b.as_map())
        .ok_or_else(|| Refusal::presence(d, "declaration: missing or non-map :barriers"))?;
    for (name, barrier) in barriers {
        let name = name.as_sym().map(|s| s.name.as_str()).unwrap_or("?");
        closed_keys(barrier, &["kind", "preconditions"], &format!("barrier {}", name))?;
        validate_barrier_kind(name, barrier)?;
        let pre = barrier_preconditions(name, barrier)?;
        for (i, p) in pre.iter().enumerate() {
            validate_precondition(name, i, p, t, op_kind, has_reason)?;
        }
    }
    Ok(())
}

fn validate_barrier_kind(name: &str, barrier: &Value) -> Result<(), Refusal> {
    let bk = barrier
        .get("kind")
        .and_then(|v| v.as_sym())
        .ok_or_else(|| Refusal::presence(barrier, format!("barrier {}: missing :kind", name)))?;
    if barrier_kind(bk).is_none() {
        return Err(Refusal::presence(barrier, format!("barrier {}: unknown :kind {:?}", name, bk.name)));
    }
    Ok(())
}

fn barrier_preconditions<'a>(name: &str, barrier: &'a Value) -> Result<&'a [Value], Refusal> {
    let pre = barrier
        .get("preconditions")
        .and_then(|p| p.as_vector())
        .ok_or_else(|| Refusal::presence(barrier, format!("barrier {}: missing or non-vector :preconditions", name)))?;
    if pre.is_empty() {
        return Err(Refusal::presence(barrier, format!("barrier {}: empty :preconditions (fail-closed: an empty barrier is malformed, not trivially satisfied)", name)));
    }
    Ok(pre)
}

fn validate_precondition(
    name: &str,
    i: usize,
    p: &Value,
    t: &MachineTable,
    op_kind: &str,
    has_reason: bool,
) -> Result<(), Refusal> {
    let machine = p
        .get("machine")
        .and_then(|m| m.as_sym())
        .ok_or_else(|| Refusal::presence(p, format!("barrier {} precondition {}: missing :machine", name, i)))?;
    let def = t.machines.get(machine);
    match def {
        None => {
            return Err(Refusal::presence(p, format!(
                "barrier {} precondition {}: machine {:?} not in machine table (fail-closed, EDGE-001)",
                name, i, machine.name
            )))
        }
        // v0.2 C6: a declared-empty machine has no machinery behind it —
        // referencing it refuses loudly and attributably instead of trapping
        // bootstrap (census qwen's empty-machine catch-22).
        Some(d) if d.declared_empty => {
            return Err(Refusal::presence(p, format!(
                "barrier {} precondition {}: machine {:?} is declared-empty (no machinery behind it in this version)",
                name, i, machine.name
            )))
        }
        Some(d) => {
            // RO5U-002 closed at P2: the asserted state must be in the
            // machine's own outcome vocabulary — a state the machine cannot
            // hold is a precondition that can never be met. Compared by
            // name, namespace-blind — exactly what compare.rs's evaluator
            // compares (sym_name), so membership and evaluation cannot
            // disagree.
            if let Some(st) = p.get("state").and_then(|v| v.as_sym()) {
                if !d.outcomes.iter().any(|o| o.name == st.name) {
                    let vocab: Vec<String> = d.outcomes.iter().map(|o| format!(":{}", o.name)).collect();
                    return Err(Refusal::presence(p, format!(
                        "barrier {} precondition {}: :state :{} is not in {}'s outcome vocabulary ({}) — the precondition can never be met (inv-3)",
                        name, i, st.name, machine.name, vocab.join(" ")
                    )));
                }
                // State family (campanas-4y0): vocabulary membership is not
                // enough — only a PASSING state satisfies a :state clause.
                // A failure state is admissible only when the operation kind
                // declares it reason-ok AND the declaration documents the
                // reason (:reason field).
                if !d.passing.iter().any(|o| o.name == st.name) {
                    let reason_ok = d
                        .reason_ok
                        .get(op_kind)
                        .is_some_and(|states| states.iter().any(|o| o.name == st.name));
                    let pass_list: Vec<String> =
                        d.passing.iter().map(|o| format!(":{}", o.name)).collect();
                    if reason_ok && !has_reason {
                        return Err(Refusal::presence(p, format!(
                            "inv-3 (machine {}): barrier {} precondition {} — :state :{} is {}'s failure state on :{} operations; it is admissible only as a documented reason (a non-nil :reason field) — the check after a restore must pass, not fail",
                            machine.name, name, i, st.name, machine.name, op_kind
                        )));
                    }
                    if !reason_ok {
                        return Err(Refusal::presence(p, format!(
                            "inv-3 (machine {}): barrier {} precondition {} — :state :{} is not a passing state of {} for :{} operations (passing: {}) — observing a failed state does not satisfy the gate",
                            machine.name, name, i, st.name, machine.name, op_kind, pass_list.join(" ")
                        )));
                    }
                }
            }
        }
    }
    let pred = p
        .get("predicate")
        .and_then(|v| v.as_sym())
        .ok_or_else(|| Refusal::presence(p, format!("barrier {} precondition {}: missing :predicate", name, i)))?;
    let class = PredicateClass::from_sym(pred).ok_or_else(|| {
        Refusal::presence(p, format!(
            "barrier {} precondition {}: unknown :predicate {:?} (closed vocabulary)",
            name, i, pred.name
        ))
    })?;
    // Per-class closed key set (shape/precondition-key): a misspelled
    // qualifier (`:stat` for `:state`) silently changes or drops a check.
    let mut allowed: Vec<&str> = vec!["machine", "state", "predicate", "ordered-by"];
    match class {
        PredicateClass::Presence | PredicateClass::NonEmptiness => allowed.extend(["field"]),
        PredicateClass::Verification => allowed.extend(["field", "not"]),
        PredicateClass::Consistency => allowed.extend(["declared", "extracted", "relation"]),
        PredicateClass::Feasibility => allowed.extend(["wait", "bounds", "expect"]),
        PredicateClass::Freshness => allowed.extend(["extracted", "stale-after"]),
        PredicateClass::Enforcement => allowed.extend(["propagation", "extracted"]),
        PredicateClass::Authorization => allowed.extend(["principal", "session-kind"]),
    }
    closed_keys(p, &allowed, &format!("barrier {} precondition {}", name, i))?;
    validate_bounds(name, i, p)?;
    validate_relation(name, i, p, class)?;
    validate_propagation(name, i, p, class)?;
    validate_authorization(name, i, p, class)?;
    validate_evidence_params(name, i, p, class)?;
    validate_state_shape(name, i, p)?;
    validate_companions(name, i, p, class)?;
    // reference keys, when present, must be field references (keywords)
    // P1 (deferred, 2nd RO5U pass): reference keys are not yet checked to
    // exist in :fields — a typo'd reference passes schema today and is
    // caught at comparison time by default-safety (unknown → refuse).
    for refkey in ["declared", "extracted", "field", "not"] {
        if let Some(rv) = p.get(refkey) {
            if rv.as_sym().is_none() {
                return Err(Refusal::presence(rv, format!(
                    "barrier {} precondition {}: :{} must be a field reference keyword",
                    name, i, refkey
                )));
            }
        }
    }
    Ok(())
}

/// Required companions per class (design §Normative data shape): a
/// :non-empty-set checks a named set (:field); a :verification names the
/// evidence (:field) and its failure condition (:not). Absent companions
/// are Presences — the precondition is not a shape the checker can reason
/// about, so it refuses before any P1 comparison could silently pass.
fn validate_companions(name: &str, i: usize, p: &Value, class: PredicateClass) -> Result<(), Refusal> {
    match class {
        PredicateClass::NonEmptiness => {
            if p.get("field").is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :non-empty-set requires :field (the set it checks)",
                    name, i
                )));
            }
        }
        PredicateClass::Verification => {
            if p.get("field").is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :verification requires :field (the evidence it judges)",
                    name, i
                )));
            }
            if p.get("not").is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :verification requires :not (its failure condition)",
                    name, i
                )));
            }
        }
        PredicateClass::Feasibility => {
            // Value family (dl0.12): a feasibility check without :expect is
            // a presence — the old rule called a failed read feasible
            // because the read happened at all.
            if p.get("expect").and_then(|e| e.as_str()).is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :feasibility requires :expect (a string the observed read must contain — a known read alone does not assert feasibility)",
                    name, i
                )));
            }
        }
        PredicateClass::Consistency => {
            if p.get("declared").is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :consistency requires :declared (the declared side of the comparison)",
                    name, i
                )));
            }
            if p.get("extracted").is_none() {
                return Err(Refusal::presence(p, format!(
                    "barrier {} precondition {}: :consistency requires :extracted (the extracted side of the comparison)",
                    name, i
                )));
            }
        }
        _ => {}
    }
    Ok(())
}

/// v0.2 (C2, census F2): a wait without declared bounds is a schema-level
/// Presence refusal — inv-4 (bounds on every wait) becomes mechanical
/// without any value comparison. A bounds record must be complete: a bound
/// whose expiry policy is undeclared is not a bound.
fn validate_bounds(name: &str, i: usize, p: &Value) -> Result<(), Refusal> {
    if p.get("wait").is_none() {
        return Ok(());
    }
    let bounds_v = p.get("bounds");
    let bounds = bounds_v
        .and_then(|b| b.as_map())
        .ok_or_else(|| {
            Refusal::presence(p, format!(
                "barrier {} precondition {}: :wait without :bounds (inv-4: an unbounded wait is a refusal, not an implementation detail)",
                name, i
            ))
        })?;
    let max_wait = bounds
        .get(&Value::k("max-wait"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            Refusal::presence(bounds_v.unwrap_or(p), format!(
                "barrier {} precondition {}: :bounds :max-wait must be a duration string (ISO-8601)",
                name, i
            ))
        })?;
    // A bound is a duration (shape/max-wait, dl0.11): "banana" is not a
    // well-formed bound, and a bound the checker cannot parse cannot bound
    // anything.
    if parse_duration(max_wait).is_none() {
        return Err(Refusal::presence(bounds_v.unwrap_or(p), format!(
            "barrier {} precondition {}: :bounds :max-wait {:?} is not an ISO-8601 duration (a bound is a duration — e.g. PT2M)",
            name, i, max_wait
        )));
    }
    let expiry = bounds
        .get(&Value::k("on-expiry"))
        .and_then(|v| v.as_sym())
        .ok_or_else(|| {
            Refusal::presence(bounds_v.unwrap_or(p), format!(
                "barrier {} precondition {}: :bounds missing :on-expiry (a bound whose expiry policy is undeclared is not a bound)",
                name, i
            ))
        })?;
    match (expiry.ns.as_deref(), expiry.name.as_str()) {
        (None, "refuse") | (None, "escalate") => Ok(()),
        _ => Err(Refusal::presence(bounds_v.unwrap_or(p), format!(
            "barrier {} precondition {}: unknown :on-expiry {:?} (closed vocabulary: refuse, escalate)",
            name, i, expiry.name
        ))),
    }
}

/// v0.2 (C3, census F4): :relation on a consistency precondition is a
/// closed qualifier (the eight-class enum is unchanged). Absent relation
/// defaults to :equal (documented, deterministic, non-destructive).
fn validate_relation(name: &str, i: usize, p: &Value, class: PredicateClass) -> Result<(), Refusal> {
    if class != PredicateClass::Consistency {
        return Ok(());
    }
    // absent relation → default :equal (documented, deterministic default)
    let Some(rel) = p.get("relation").and_then(|v| v.as_sym()) else {
        return Ok(());
    };
    match (rel.ns.as_deref(), rel.name.as_str()) {
        (None, "equal") | (None, "mutually-exclusive") | (None, "superset-of") | (None, "unique") => Ok(()),
        _ => Err(Refusal::presence(p, format!(
            "barrier {} precondition {}: unknown :relation {:?} (closed: equal, mutually-exclusive, superset-of, unique)",
            name, i, rel.name
        ))),
    }
}

/// v0.2 (C2): :stale-after belongs to freshness; :ordered-by is a keyword
/// ordering reference. RO5U finding: misplaced or malformed qualifiers
/// refuse — silently ignoring a meaningful key is the failure-open
/// direction.
fn validate_evidence_params(name: &str, i: usize, p: &Value, class: PredicateClass) -> Result<(), Refusal> {
    // Value family (dl0.12): :expect is the feasibility expectation — on
    // any other class it would be silently ignored, the failure-open
    // direction.
    if class != PredicateClass::Feasibility && p.get("expect").is_some() {
        return Err(Refusal::presence(p, format!(
            "barrier {} precondition {}: :expect only applies to :feasibility predicates",
            name, i
        )));
    }
    if let Some(sa) = p.get("stale-after") {
        if class != PredicateClass::Freshness {
            return Err(Refusal::presence(sa, format!(
                "barrier {} precondition {}: :stale-after only applies to :freshness predicates",
                name, i
            )));
        }
        let Some(window) = sa.as_str() else {
            return Err(Refusal::presence(sa, format!(
                "barrier {} precondition {}: :stale-after must be a duration string (ISO-8601)",
                name, i
            )));
        };
        if parse_duration(window).is_none() {
            return Err(Refusal::presence(sa, format!(
                "barrier {} precondition {}: :stale-after {:?} is not an ISO-8601 duration",
                name, i, window
            )));
        }
    }
    if let Some(ob) = p.get("ordered-by") {
        if ob.as_sym().is_none() {
            return Err(Refusal::presence(ob, format!(
                "barrier {} precondition {}: :ordered-by must be a field reference keyword",
                name, i
            )));
        }
    }
    if class != PredicateClass::Consistency && p.get("relation").is_some() {
        return Err(Refusal::presence(p, format!(
            "barrier {} precondition {}: :relation only applies to :consistency predicates",
            name, i
        )));
    }
    if class != PredicateClass::Enforcement && p.get("propagation").is_some() {
        return Err(Refusal::presence(p, format!(
            "barrier {} precondition {}: :propagation only applies to :enforcement predicates",
            name, i
        )));
    }
    // RO5U fix: principal identity is authorization-scoped (inv-10) — the
    // anti-pattern key :approved and the identifier refs :principal /
    // :session-kind refuse on any other class instead of being silently
    // ignored (the failure-open direction).
    if class != PredicateClass::Authorization {
        for key in ["approved", "principal", "session-kind"] {
            if let Some(kv) = p.get(key) {
                return Err(Refusal::presence(kv, format!(
                    "barrier {} precondition {}: :{} only applies to :authorization predicates (inv-10)",
                    name, i, key
                )));
            }
        }
    }
    Ok(())
}

/// The normative precondition shape carries :state (the machine state the
/// barrier evaluates against); a non-symbol :state silently changes what
/// membership would be checked against — fail-closed (membership vs machine
/// states is the P1 defer, RO5U-002; this is the shape check only).
fn validate_state_shape(name: &str, i: usize, p: &Value) -> Result<(), Refusal> {
    if let Some(st) = p.get("state") {
        if st.as_sym().is_none() {
            return Err(Refusal::presence(st, format!(
                "barrier {} precondition {}: :state must be a symbol/keyword (machine state)",
                name, i
            )));
        }
    }
    Ok(())
}

/// inv-10 (R6 pin): authorization is an identifier, never a checked flag.
/// A precondition must name principal identity — :principal and
/// :session-kind field references; a boolean-style :approved key is the
/// anti-pattern itself and refuses even alongside a principal.
fn validate_authorization(name: &str, i: usize, p: &Value, class: PredicateClass) -> Result<(), Refusal> {
    if class != PredicateClass::Authorization {
        return Ok(());
    }
    if let Some(approved) = p.get("approved") {
        return Err(Refusal::presence(approved, format!(
            "barrier {} precondition {}: :approved ({}) is not principal identity (inv-10: authorization is an identifier — :principal + :session-kind, never a checked flag)",
            name,
            i,
            short(approved)
        )));
    }
    for refkey in ["principal", "session-kind"] {
        p.get(refkey)
            .and_then(|v| v.as_sym())
            .ok_or_else(|| {
                Refusal::presence(p, format!(
                    "barrier {} precondition {}: :authorization requires :{} as a field reference keyword (inv-10: approval without principal identity refuses)",
                    name, i, refkey
                ))
            })?;
    }
    Ok(())
}

/// v0.2 (C4, census F3): an enforcement precondition must name the chain
/// that carries the gate's verdict to the transition guard — "a print is
/// not a gate" (census B2/B6), mechanical at schema level.
fn validate_propagation(name: &str, i: usize, p: &Value, class: PredicateClass) -> Result<(), Refusal> {
    if class != PredicateClass::Enforcement {
        return Ok(());
    }
    match p.get("propagation") {
        Some(v) if v.as_sym().is_some() => Ok(()),
        Some(other) => Err(Refusal::presence(other, format!(
            "barrier {} precondition {}: :propagation must be a field reference keyword, got {}",
            name, i,
            short(other)
        ))),
        None => Err(Refusal::presence(p, format!(
            "barrier {} precondition {}: :enforcement requires :propagation (the declared chain carrying the verdict to the transition guard)",
            name, i
        ))),
    }
}

/// The extraction bundle's shape is closed too (campanas-cse): unknown keys
/// on the bundle, its machine entries or its surface entries refuse — a
/// misspelled `:evidence-sate` must not silently uncheck a machine. Missing
/// keys stay lazy (the per-precondition bundle-shape checks own them).
pub fn validate_bundle(v: &Value) -> Result<(), Refusal> {
    closed_keys(v, &["extracted", "machines", "reference-time"], "bundle")?;
    if let Some(machines) = v.get("machines").and_then(|m| m.as_map()) {
        for (id, entry) in machines {
            let name = id.as_sym().map(|s| s.name.clone()).unwrap_or_else(|| "?".into());
            closed_keys(
                entry,
                &["state", "evidence-state", "source", "observed-at"],
                &format!("bundle machine entry {}", name),
            )?;
        }
    }
    if let Some(surfaces) = v.get("extracted").and_then(|e| e.as_map()) {
        for (id, entry) in surfaces {
            let name = id.as_sym().map(|s| s.name.clone()).unwrap_or_else(|| "?".into());
            closed_keys(
                entry,
                &["evidence-state", "value", "source", "observed-at"],
                &format!("bundle surface {}", name),
            )?;
        }
    }
    Ok(())
}

/// P3 (R6): operator identity is a required field set derived from the
/// machine table — gating a `:requires-operator` machine writes the
/// attempt's record, and the record carries who ran it. The declaration
/// must declare `:principal` and `:session-kind` identifier fields
/// (Presence); the identifiers' value shape stays with inv-10's
/// comparison-time checks.
fn validate_operator_identity(d: &Value, t: &MachineTable) -> Result<(), Refusal> {
    let barriers = d.get("barriers").and_then(|b| b.as_map());
    let Some(barriers) = barriers else { return Ok(()) };
    for (name, barrier) in barriers {
        let name = name.as_sym().map(|s| s.name.as_str()).unwrap_or("?");
        let Some(pre) = barrier.get("preconditions").and_then(|p| p.as_vector()) else {
            continue;
        };
        for (i, p) in pre.iter().enumerate() {
            let gates_record = p
                .get("machine")
                .and_then(|m| m.as_sym())
                .and_then(|m| t.machines.get(m))
                .is_some_and(|def| def.requires_operator);
            if !gates_record {
                continue;
            }
            for refkey in ["principal", "session-kind"] {
                if d.get("fields").and_then(|f| f.get(refkey)).is_none() {
                    return Err(Refusal::presence(p, format!(
                        "barrier {} precondition {}: machine gating the record write requires operator identity — no :{} field is declared (R6: the record carries who ran it — :principal + :session-kind as identifiers, never a checked flag; inv-10)",
                        name, i, refkey
                    )));
                }
            }
        }
    }
    Ok(())
}

/// P3 (R7): the flip-tool pin is a required field set triggered by the
/// operation naming its flip tool. An operation carrying `:flip-tool`
/// performs the flip with that operator-owned tool, so the declaration
/// must pin it — a `:flip-tool-pin` field whose value is a map carrying
/// `:tool`, `:version` and `:digest` (Presence). The pin's preflight diff
/// against the tool's self-report is the consistency precondition the
/// declaration itself carries (shape-based inv-5/inv-6 attribution, no
/// new machinery).
fn validate_flip_tool_pin(d: &Value) -> Result<(), Refusal> {
    let Some(flip_tool) = d.get("operation").and_then(|o| o.get("flip-tool")) else {
        return Ok(());
    };
    let pin = d
        .get("fields")
        .and_then(|f| f.get("flip-tool-pin"))
        .ok_or_else(|| {
            Refusal::presence(flip_tool, format!(
                "declaration: :flip-tool names the operator's flip tool ({}) but no :flip-tool-pin field is declared (R7: the tool that flips is pinned — declared tool + version + digest; a flip by a tool unbound to the artifact is a declared-vs-actual gap)",
                short(flip_tool)
            ))
        })?;
    let value = pin
        .get("value")
        .and_then(|v| v.as_map())
        .ok_or_else(|| {
            Refusal::presence(pin, format!(
                "field :flip-tool-pin: :value must be a map {{:tool … :version … :digest …}}, got {}",
                pin.get("value").map(short).unwrap_or_else(|| "absent".into())
            ))
        })?;
    for key in ["tool", "version", "digest"] {
        let present = value
            .get(&Value::k(key))
            .is_some_and(|v| !matches!(v.kind, ValueKind::Nil));
        if !present {
            return Err(Refusal::presence(pin, format!(
                "field :flip-tool-pin: pin missing :{} (R7: a pin without the {} is a wish, not a pin)",
                key, key
            )));
        }
    }
    Ok(())
}
