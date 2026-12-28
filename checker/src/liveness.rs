//! P4 liveness meta-property (campanas-51x, design §Implementation phases
//! P4 row): two properties measured over declared data. Pure — everything
//! derives from the arguments; the adoption fixtures are read by the
//! test, never by this module.
//!
//! 1. Barrier-order acyclicity ([`barrier_order_cycles`]): nodes =
//!    machines; edges = declared barrier order (edge A→B when a barrier
//!    orders B's state precondition after A's). A cycle is a barrier
//!    ordering that gates on its own machine-state downstream (A→…→A): no
//!    evidence can satisfy a circular wait, so any cycle is a declared
//!    deadlock, independent of bundle content. Barriers iterate in EDN map
//!    key order — the same order the evaluator uses — so edges reflect
//!    evaluation reality.
//!
//! 2. False-refusal measurement ([`run_case`] + [`FalseRefusalReport`]):
//!    refusing a declaration that should proceed is a defect symmetric to
//!    B6 (gate ran-but-didn't-enforce). The design row demands the rate be
//!    measured over an independent corpus — the mirrored 53f adoption trees plus
//!    separately authored adversarial declarations (the author-labeled
//!    fixture corpus alone is circular) — and REPORTED as data, not
//!    asserted. The report carries the self-extraction diff: which
//!    adoption evidence the bundle's own sources could re-derive offline
//!    vs what genuinely needs the live host.

use crate::compare::check_comparisons;
use crate::schema::{validate_declaration, validate_table};
use crate::value::{Sym, Value};
use std::collections::{BTreeMap, BTreeSet};

/// One declared-order edge inside a reported cycle: the barrier that
/// declared it, the precondition position ordered first (`after`), and the
/// later position naming the downstream machine's state (`gates`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderEdge {
    pub barrier: Sym,
    pub after: usize,
    pub gates: usize,
}

/// A cycle in the barrier-order graph: `machines` runs around the cycle
/// with the first element repeated last; `edges[i]` is the declared edge
/// machines[i] → machines[i+1].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarrierCycle {
    pub machines: Vec<Sym>,
    pub edges: Vec<OrderEdge>,
}

/// The barrier-order graph over machines for one table/declaration: an
/// edge A→B per pair of preconditions where the barrier orders B's state
/// precondition after A's.
pub fn barrier_order_cycles(table: &Value) -> Vec<BarrierCycle> {
    let mut edges: BTreeMap<(Sym, Sym), Vec<OrderEdge>> = BTreeMap::new();
    let Some(barriers) = table.get("barriers").and_then(|b| b.as_map()) else {
        return Vec::new();
    };
    for (name, barrier) in barriers {
        let Some(bname) = name.as_sym() else { continue };
        let Some(pre) = barrier.get("preconditions").and_then(|p| p.as_vector()) else {
            continue;
        };
        let named: Vec<Option<Sym>> = pre
            .iter()
            .map(|p| p.get("machine").and_then(|m| m.as_sym()).cloned())
            .collect();
        for i in 0..named.len() {
            for j in (i + 1)..named.len() {
                if let (Some(a), Some(b)) = (&named[i], &named[j]) {
                    edges.entry((a.clone(), b.clone())).or_default().push(OrderEdge {
                        barrier: bname.clone(),
                        after: i,
                        gates: j,
                    });
                }
            }
        }
    }
    find_cycles(&edges)
}

/// Depth-first cycle extraction over the declared-order graph.
///
/// Starts and successors iterate in sorted order and each distinct cycle is
/// reported once, rotated to its lexicographically smallest machine —
/// deterministic output for the same table.
fn find_cycles(edges: &BTreeMap<(Sym, Sym), Vec<OrderEdge>>) -> Vec<BarrierCycle> {
    let mut graph: BTreeMap<Sym, BTreeSet<Sym>> = BTreeMap::new();
    for (from, to) in edges.keys() {
        graph.entry(from.clone()).or_default().insert(to.clone());
    }
    let mut state: BTreeMap<Sym, Visit> = BTreeMap::new();
    let mut path: Vec<Sym> = Vec::new();
    let mut seen: BTreeSet<Vec<Sym>> = BTreeSet::new();
    let mut cycles = Vec::new();
    for node in graph.keys().cloned().collect::<Vec<_>>() {
        if !state.contains_key(&node) {
            dfs(&node, &graph, &mut state, &mut path, &mut seen, edges, &mut cycles);
        }
    }
    cycles
}

fn dfs(
    node: &Sym,
    graph: &BTreeMap<Sym, BTreeSet<Sym>>,
    state: &mut BTreeMap<Sym, Visit>,
    path: &mut Vec<Sym>,
    seen: &mut BTreeSet<Vec<Sym>>,
    edges: &BTreeMap<(Sym, Sym), Vec<OrderEdge>>,
    cycles: &mut Vec<BarrierCycle>,
) {
    state.insert(node.clone(), Visit::OnPath);
    path.push(node.clone());
    if let Some(successors) = graph.get(node) {
        for succ in successors {
            match state.get(succ) {
                Some(Visit::OnPath) => record_cycle(succ, path, seen, edges, cycles),
                None => dfs(succ, graph, state, path, seen, edges, cycles),
                Some(Visit::Done) => {}
            }
        }
    }
    path.pop();
    state.insert(node.clone(), Visit::Done);
}

fn record_cycle(
    back_to: &Sym,
    path: &mut [Sym],
    seen: &mut BTreeSet<Vec<Sym>>,
    edges: &BTreeMap<(Sym, Sym), Vec<OrderEdge>>,
    cycles: &mut Vec<BarrierCycle>,
) {
    let start = match path.iter().position(|m| m == back_to) {
        Some(i) => i,
        None => return,
    };
    let nodes = &path[start..];
    let rotate = nodes
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.cmp(b.1))
        .map(|(i, _)| i)
        .unwrap_or(0);
    let key: Vec<Sym> = nodes.iter().cycle().skip(rotate).take(nodes.len()).cloned().collect();
    if !seen.insert(key) {
        return;
    }
    let mut machines: Vec<Sym> = nodes.iter().cycle().skip(rotate).take(nodes.len()).cloned().collect();
    machines.push(machines[0].clone());
    let mut cycle_edges = Vec::new();
    for k in 0..machines.len() - 1 {
        let hop = (machines[k].clone(), machines[k + 1].clone());
        match edges.get(&hop).and_then(|es| es.first()) {
            Some(e) => cycle_edges.push(e.clone()),
            None => return,
        }
    }
    cycles.push(BarrierCycle { machines, edges: cycle_edges });
}

enum Visit {
    OnPath,
    Done,
}

/// Where a corpus case came from — the report's composition data, and the
/// home of the design row's circularity caveat: authored cases share this
/// project's author with the checker, adoption cases do not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaseOrigin {
    /// A synthetic mirror of a 53f adoption tree.
    Adoption(&'static str),
    /// A separately authored adversarial declaration (construct family tag).
    Authored(&'static str),
}

/// What the corpus says the case should do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expectation {
    Proceed,
    Refuse,
}

/// What the checker actually did, with the pipeline stage that decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Proceed,
    Refused {
        stage: &'static str,
        detail: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseResult {
    pub name: String,
    pub origin: CaseOrigin,
    pub expectation: Expectation,
    pub outcome: Outcome,
}

/// One self-extraction finding: a piece of required evidence the
/// declaration pulls from the bundle, classified by whether its source
/// could re-derive it offline (self-extraction) or reads the live host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfExtractionFinding {
    pub case: String,
    pub surface: String,
    pub self_extractable: bool,
    pub note: String,
}

/// The P4 report: the measured rate lives in the data, printed by the test,
/// asserted (if at all) only as a bound.
#[derive(Clone, Debug, Default)]
pub struct FalseRefusalReport {
    pub cases: Vec<CaseResult>,
    pub self_extraction: Vec<SelfExtractionFinding>,
}

impl FalseRefusalReport {
    pub fn should_proceed_total(&self) -> usize {
        self.cases.iter().filter(|c| c.expectation == Expectation::Proceed).count()
    }

    /// SHOULD-PROCEED cases the checker refused — the false refusals the
    /// rate measures.
    pub fn false_refusals(&self) -> Vec<&CaseResult> {
        self.cases
            .iter()
            .filter(|c| c.expectation == Expectation::Proceed && matches!(c.outcome, Outcome::Refused { .. }))
            .collect()
    }

    /// refused-should-proceed / total-should-proceed. Data, not a gate.
    pub fn false_refusal_rate(&self) -> f64 {
        let total = self.should_proceed_total();
        if total == 0 {
            return 0.0;
        }
        self.false_refusals().len() as f64 / total as f64
    }

    pub fn should_refuse_total(&self) -> usize {
        self.cases.iter().filter(|c| c.expectation == Expectation::Refuse).count()
    }

    /// Should-refuse cases that refused (the B6-symmetric defect is a
    /// should-refuse that proceeds).
    pub fn refusals_honored(&self) -> usize {
        self.cases
            .iter()
            .filter(|c| c.expectation == Expectation::Refuse && matches!(c.outcome, Outcome::Refused { .. }))
            .count()
    }

    pub fn summary(&self) -> String {
        let adoption = self
            .cases
            .iter()
            .filter(|c| c.expectation == Expectation::Proceed && matches!(c.origin, CaseOrigin::Adoption(_)))
            .count();
        let authored = self
            .cases
            .iter()
            .filter(|c| c.expectation == Expectation::Proceed && matches!(c.origin, CaseOrigin::Authored(_)))
            .count();
        format!(
            "false-refusal report: {}/{} SHOULD-PROCEED refused (rate {:.3}); corpus: {} should-proceed ({} adoption + {} authored), {} should-refuse ({} honored); self-extraction findings: {}",
            self.false_refusals().len(),
            self.should_proceed_total(),
            self.false_refusal_rate(),
            self.should_proceed_total(),
            adoption,
            authored,
            self.should_refuse_total(),
            self.refusals_honored(),
            self.self_extraction.len(),
        )
    }
}

/// Run one corpus case end to end: table → declaration → bundle through
/// the full pipeline. The deciding stage is recorded because a schema
/// refusal and a comparison refusal are different defects; both are
/// refusals and both count against a SHOULD-PROCEED expectation.
pub fn run_case(
    name: &str,
    origin: CaseOrigin,
    expectation: Expectation,
    table: &Value,
    declaration: &Value,
    bundle: &Value,
) -> CaseResult {
    // The suite's caller time is the fixture's declared reference moment —
    // fixtures predate the invocation input; production passes it via
    // `--reference-time` (dl0.1). The checker itself never reads the
    // bundle's :reference-time.
    let caller_time = bundle.get("reference-time").and_then(|v| v.as_str());
    let outcome = match validate_table(table) {
        Err(e) => Outcome::Refused { stage: "table-schema", detail: e.detail },
        Ok(t) => match validate_declaration(declaration, &t) {
            Err(e) => Outcome::Refused { stage: "declaration-schema", detail: e.detail },
            Ok(()) => match check_comparisons(declaration, &t, bundle, caller_time) {
                Ok(()) => Outcome::Proceed,
                Err(e) => Outcome::Refused { stage: "comparison", detail: e.detail },
            },
        },
    };
    CaseResult { name: name.to_string(), origin, expectation, outcome }
}

/// Source strings that name a live-host read (ssh, curl, readlink, sudo,
/// system paths). A source without any of these is repo-local: both sides
/// of its declared-vs-extracted comparison re-derive without the host.
const HOST_MARKERS: [&str; 6] = ["ssh ", "curl", "readlink", "sudo ", "/etc/", "/var/lib/"];

/// The self-extraction diff for one adoption case: for every bundle
/// surface or machine-state observation a declaration precondition
/// consumes, classify whether the evidence could be re-derived from the
/// bundle's own (repo-local) source vs needs the live host. Mechanical
/// classification over the bundle's source strings; the interpretation is
/// the design doc's job.
pub fn self_extraction_diff(case: &str, declaration: &Value, bundle: &Value) -> Vec<SelfExtractionFinding> {
    let mut findings: Vec<SelfExtractionFinding> = Vec::new();
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let Some(barriers) = declaration.get("barriers").and_then(|b| b.as_map()) else {
        return findings;
    };
    for (bname, barrier) in barriers {
        let Some(bname) = bname.as_sym() else { continue };
        let Some(pre) = barrier.get("preconditions").and_then(|p| p.as_vector()) else {
            continue;
        };
        for (i, p) in pre.iter().enumerate() {
            if let Some(surface) = p.get("extracted").and_then(|s| s.as_sym()) {
                push_finding(case, bundle, &mut findings, &mut covered, &format!("extracted surface :{}", surface.name), &surface.name, &bname.name, i);
            }
            if let Some(surface) = p.get("wait").and_then(|s| s.as_sym()) {
                push_finding(case, bundle, &mut findings, &mut covered, &format!("bounded read :{}", surface.name), &surface.name, &bname.name, i);
            }
            let is_record_slot = p.get("machine").and_then(|m| m.as_sym()).map(|m| m.name.as_str()) == Some("M-record")
                && p.get("predicate").and_then(|s| s.as_sym()).map(|s| s.name.as_str()) == Some("presence");
            if is_record_slot {
                push_finding(case, bundle, &mut findings, &mut covered, "record registry :record-registry", "record-registry", &bname.name, i);
            }
            if let (Some(machine), Some(_)) = (
                p.get("machine").and_then(|m| m.as_sym()),
                p.get("state").and_then(|s| s.as_sym()),
            ) {
                push_finding(case, bundle, &mut findings, &mut covered, &format!("machine-state {}", machine.name), &machine.name, &bname.name, i);
            }
        }
    }
    findings
}

#[allow(clippy::too_many_arguments)]
fn push_finding(
    case: &str,
    bundle: &Value,
    findings: &mut Vec<SelfExtractionFinding>,
    covered: &mut BTreeSet<String>,
    surface: &str,
    lookup_name: &str,
    barrier: &str,
    i: usize,
) {
    if !covered.insert(surface.to_string()) {
        return;
    }
    let extracted = bundle.get("extracted").and_then(|e| lookup(e, lookup_name));
    let machines = bundle.get("machines").and_then(|m| lookup(m, lookup_name));
    let entry = extracted.or(machines);
    let source = entry.and_then(|e| e.get("source")).and_then(|s| s.as_str());
    let self_extractable = match source {
        Some(s) => !HOST_MARKERS.iter().any(|m| s.contains(m)),
        None => false,
    };
    let where_read = match source {
        Some(s) if self_extractable => format!("source {s:?} is repo-local — both sides re-derive without the host"),
        Some(s) => format!("source {s:?} reads the live host — evidence needs extraction at run time"),
        None => "entry absent from the bundle (fail-closed evidence, not self-extractable)".to_string(),
    };
    findings.push(SelfExtractionFinding {
        case: case.to_string(),
        surface: surface.to_string(),
        self_extractable,
        note: format!("consumed by barrier {} precondition {} — {}", barrier, i, where_read),
    });
}

/// Namespace-blind keyword lookup, mirroring compare.rs's private helper.
fn lookup<'a>(v: &'a Value, name: &str) -> Option<&'a Value> {
    v.as_map()?
        .iter()
        .find(|(k, _)| k.as_sym().map(|s| s.name.as_str()) == Some(name))
        .map(|(_, v)| v)
}
