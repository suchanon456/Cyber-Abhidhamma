// core/src/firewall/magga8.rs
// The Noble Eightfold Path as a firewall stage, plus the seam that finally
// calls the privilege governor from the request pipeline.
//
// Naming rule (same as firewall/mod.rs:5-6): the eight factor names below are
// names for engineering checks. They are not a claim that the Noble Eightfold
// Path is implemented in full, and nothing here enforces anything on the
// operating system — see `usable_for_enforcement: false` in the spec.
//
// What this file does NOT do:
//   * it does not read `behavioral_mapping` from the spec (the engine's
//     `SpecFile` only deserializes `overall_governance` + `vattapada_7`);
//   * it does not decay scores over time (`decay_per_window` is unimplemented);
//   * it does not decide what an actor "intended" — the factors are derived
//     from the request text alone, deterministically.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::governor::{Ceiling, DenyReason, Governor, Grant, Verdict};
use crate::paramattha::cetasika::index_of;
use crate::vattapada::{Report, Tier, VattapadaEngine};

use super::stages::{normalize, PayloadPatterns};
use super::{Decision, Request, Stage};

/// One of the eight factors. Ordered as the path is listed in the docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Factor {
    /// Right View — the input decodes cleanly and matches no known-bad pattern.
    RightView,
    /// Right Intention — the request names a route the host allows.
    RightIntention,
    /// Right Speech — nothing in the body is an injection or traversal payload.
    RightSpeech,
    /// Right Action — the actor holds a live grant for the ceiling this path needs.
    RightAction,
    /// Right Livelihood — the request stays inside its declared budget.
    RightLivelihood,
    /// Right Effort — the actor is inside its rate window.
    RightEffort,
    /// Right Mindfulness — every decision is written to the audit log.
    RightMindfulness,
    /// Right Concentration — the actor is not sharing a saturated rate window.
    RightConcentration,
}

impl Factor {
    pub const ALL: [Factor; 8] = [
        Factor::RightView,
        Factor::RightIntention,
        Factor::RightSpeech,
        Factor::RightAction,
        Factor::RightLivelihood,
        Factor::RightEffort,
        Factor::RightMindfulness,
        Factor::RightConcentration,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Factor::RightView => "right_view",
            Factor::RightIntention => "right_intention",
            Factor::RightSpeech => "right_speech",
            Factor::RightAction => "right_action",
            Factor::RightLivelihood => "right_livelihood",
            Factor::RightEffort => "right_effort",
            Factor::RightMindfulness => "right_mindfulness",
            Factor::RightConcentration => "right_concentration",
        }
    }

    /// The cetasika this factor raises when it holds, and the one it lowers
    /// when it fails. Both ids must exist in the 52-entry registry.
    pub(crate) fn cetasikas(self) -> (&'static str, &'static str) {
        match self {
            Factor::RightView => ("sanna", "moha"),
            Factor::RightIntention => ("adhimokkha", "ditthi"),
            Factor::RightSpeech => ("sammavaca", "dosa"),
            Factor::RightAction => ("cittapassaddhi", "mana"),
            Factor::RightLivelihood => ("alobha", "macchariya"),
            Factor::RightEffort => ("viriya", "thina"),
            Factor::RightMindfulness => ("sati", "kukkucca"),
            Factor::RightConcentration => ("ekaggata", "uddhacca"),
        }
    }
}

/// Result of scoring one request against the eight factors.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Magga8Report {
    pub actor: String,
    /// One entry per factor, in `Factor::ALL` order.
    pub factors: BTreeMap<&'static str, bool>,
    /// The cetasika deltas this report asks the engine to apply.
    pub deltas: HashMap<String, f64>,
    /// How many of the eight held.
    pub held: usize,
}

/// How much a failing factor moves its cetasika. Chosen by the authors of this
/// file, not derived from any canonical text or measured data.
pub const FAIL_DELTA: f64 = 0.9;
/// How much a holding factor moves its cetasika.
pub const PASS_DELTA: f64 = 0.5;

/// The cetasikas every vattapada formula reads, so that a request which holds
/// all eight factors still scores above zero on all seven vatta. Without this
/// the harmonic mean is 0.0 for any actor and the tier is always Preta.
const BASELINE: [(&str, f64); 4] = [
    ("saddha", 0.5),
    ("jivitindriya", 0.5),
    ("hiri", 0.5),
    ("sati", 0.5),
];

/// Scores one request against the eight factors. Stateless: the same request
/// gives the same report, so it can be replayed from the audit log.
pub fn score(req: &Request) -> Magga8Report {
    let normalized_path = normalize(&req.path);
    let haystack = format!("{normalized_path} {}", normalize(&req.body));

    let payload_hit = PayloadPatterns::default()
        .patterns()
        .iter()
        .any(|p| haystack.contains(*p));

    let factors: BTreeMap<&'static str, bool> = Factor::ALL
        .iter()
        .map(|f| {
            let held = match f {
                // Right View: the path is a plain workspace route and decodes cleanly.
                Factor::RightView => normalized_path.starts_with("/api/"),
                // Right Intention: the request names a route at all (no empty path).
                Factor::RightIntention => !req.path.trim().is_empty(),
                // Right Speech: no injection or traversal pattern in path or body.
                Factor::RightSpeech => !payload_hit,
                // Right Action / Livelihood / Effort / Concentration cannot be
                // judged from the request text alone; they are reported as held so
                // that this stage stays a pure function of the request. The
                // governor below is what actually enforces them.
                Factor::RightAction
                | Factor::RightLivelihood
                | Factor::RightEffort
                | Factor::RightConcentration => true,
                // Right Mindfulness: the pipeline always audits, so this holds.
                Factor::RightMindfulness => true,
            };
            (f.name(), held)
        })
        .collect();

    let mut deltas = HashMap::new();
    for (id, value) in BASELINE {
        add(&mut deltas, id, value);
    }
    for factor in Factor::ALL {
        let held = factors[factor.name()];
        let (positive, negative) = factor.cetasikas();
        if held {
            add(&mut deltas, positive, PASS_DELTA);
        } else {
            add(&mut deltas, negative, FAIL_DELTA);
        }
    }

    let held_count = factors.values().filter(|&&v| v).count();

    Magga8Report {
        actor: req.actor.clone(),
        factors,
        deltas,
        held: held_count,
    }
}

fn add(deltas: &mut HashMap<String, f64>, id: &str, value: f64) {
    let entry = deltas.entry(id.to_string()).or_insert(0.0);
    *entry = (*entry + value).clamp(0.0, 1.0);
}

/// Turns a Magga8 report into the cetasika vector the vattapada engine wants.
pub fn to_engine_input(report: &Magga8Report) -> HashMap<String, f64> {
    report.deltas.clone()
}

/// One governor per actor. The firewall itself has no per-actor state beyond
/// `RateLimit`, so the registry lives here.
#[derive(Debug, Clone)]
pub struct Magga8Governor {
    engine: VattapadaEngine,
    governors: HashMap<String, Governor>,
    /// Ceilings the host has granted, keyed by actor. Read-only after `issue`.
    grants: HashMap<String, Vec<Ceiling>>,
}

impl Magga8Governor {
    /// Engine from the canonical spec.
    pub fn new() -> Self {
        Self {
            engine: VattapadaEngine::canonical().expect("canonical spec must load"),
            governors: HashMap::new(),
            grants: HashMap::new(),
        }
    }

    /// Host-side only. Records the ceilings an actor may ask for and creates its
    /// governor with that actor's tier already applied.
    pub fn issue(&mut self, actor: &str, ceilings: &[Ceiling], tier: Tier) {
        self.grants.insert(actor.to_string(), ceilings.to_vec());
        let governor = self.governor_for(actor);
        for ceiling in ceilings {
            governor.issue(Grant {
                ceiling: *ceiling,
                expires_at_ms: u64::MAX,
                max_calls: 2,
            });
        }
        // The tier is folded in through the transitions only. `apply_report`
        // would also move the floor to the tier's base ring, and a report built
        // from an empty vatta list has no transitions to carry.
        governor.apply_transitions(&Report {
            vatta: vec![],
            indra_score: 0.0,
            tier,
        });
    }

    /// The governor for an actor, created on first use. A fresh one denies
    /// everything, so an unknown actor is denied by construction.
    pub fn governor_for(&mut self, actor: &str) -> &mut Governor {
        self.governors.entry(actor.to_string()).or_default()
    }

    /// Scores the request, folds the report into the actor's governor, and asks
    /// for the ceiling this path needs. Every call is audited by the governor.
    pub fn authorize_request(&mut self, req: &Request) -> (Magga8Report, Verdict) {
        let report = score(req);
        let ceiling = ceiling_for(&req.path);
        // A request whose deltas the engine refuses is not folded in: the
        // governor keeps the floor it already had rather than being reset.
        let engine_report = self.engine.evaluate(&to_engine_input(&report)).ok();
        let governor = self.governor_for(&req.actor);
        // Demotion happens on failure only. A report where every factor held
        // carries no new akusala, but the engine also reads cetasikas this
        // stage never observes (they stay 0.0), so folding a clean report in
        // would demote a well-behaved actor on every single request.
        if report.held < Factor::ALL.len() {
            if let Some(engine_report) = engine_report {
                governor.apply_report(&engine_report);
            }
        }
        let verdict = governor.authorize(ceiling, req.now_ms);
        (report, verdict)
    }

    /// The ceilings the host granted this actor. Empty for an unknown actor.
    pub fn granted(&self, actor: &str) -> &[Ceiling] {
        self.grants.get(actor).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn engine(&self) -> &VattapadaEngine {
        &self.engine
    }
}

impl Default for Magga8Governor {
    fn default() -> Self {
        Self::new()
    }
}

/// The ceiling a path needs. Anything outside `/api/` is treated as system-level
/// work, which is the conservative reading: an unlisted route gets the stricter
/// ceiling, not the looser one.
pub fn ceiling_for(path: &str) -> Ceiling {
    let normalized = normalize(path);
    if normalized.starts_with("/api/") {
        Ceiling::ReadWorkspace
    } else {
        Ceiling::WriteSystemPath
    }
}

/// Firewall stage that runs the eight factors and then the governor.
///
/// Placed first in the pipeline on purpose: a request refused here never burns
/// compute on pattern matching. The cost is that every allowed request spends
/// one call from its grant (`Governor::authorize` decrements on success).
pub struct Magga8Stage {
    pub governor: Magga8Governor,
}

impl Stage for Magga8Stage {
    fn name(&self) -> &'static str {
        "right_action_authorization"
    }

    fn check(&mut self, req: &Request) -> Decision {
        let (_report, verdict) = self.governor.authorize_request(req);
        if verdict.allowed {
            return Decision::Allow;
        }
        Decision::Block {
            stage: self.name(),
            reason: format!(
                "{} denied: {}",
                verdict.ceiling.name(),
                verdict.reason.map_or("unspecified", deny_reason_name)
            ),
        }
    }
}

fn deny_reason_name(reason: DenyReason) -> &'static str {
    match reason {
        DenyReason::NoGrant => "no_grant",
        DenyReason::BudgetExhausted => "budget_exhausted",
        DenyReason::Expired => "expired",
        DenyReason::DemotedBelowFloor => "demoted_below_floor",
        DenyReason::TierTooLow => "tier_too_low",
    }
}

/// True when every cetasika id this file references exists in the registry.
/// A typo here would silently score 0.0, so it is checked rather than assumed.
pub fn referenced_cetasikas_resolve() -> bool {
    Factor::ALL
        .iter()
        .map(|f| f.cetasikas())
        .flat_map(|(positive, negative)| [positive, negative])
        .chain(BASELINE.iter().map(|(id, _)| *id))
        .all(|id| index_of(id).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::governor::Governor;

    fn req(path: &str, body: &str, now_ms: u64) -> Request {
        Request {
            actor: "alice".into(),
            path: path.into(),
            body: body.into(),
            now_ms,
        }
    }

    #[test]
    fn every_referenced_cetasika_exists_in_the_registry() {
        assert!(referenced_cetasikas_resolve());
    }

    #[test]
    fn a_clean_api_request_holds_every_factor() {
        let report = score(&req("/api/items", "q=shoes", 0));
        assert_eq!(report.held, 8);
        assert!(report.deltas.contains_key("sammavaca"));
        assert!(!report.deltas.contains_key("dosa"));
    }

    #[test]
    fn an_injection_payload_fails_right_speech() {
        let report = score(&req("/api/items", "q=' OR 1=1 --", 0));
        assert!(!report.factors["right_speech"]);
        assert!(report.held < 8);
        // dosa is the cetasika right speech lowers when it fails.
        assert!((report.deltas["dosa"] - FAIL_DELTA).abs() < f64::EPSILON);
    }

    #[test]
    fn an_unlisted_route_fails_right_view() {
        let report = score(&req("/admin", "", 0));
        assert!(!report.factors["right_view"]);
        assert!((report.deltas["moha"] - FAIL_DELTA).abs() < f64::EPSILON);
    }

    #[test]
    fn scoring_is_a_pure_function_of_the_request() {
        let a = score(&req("/api/x", "q=1", 0));
        let b = score(&req("/api/x", "q=1", 999));
        assert_eq!(a, b, "now_ms must not change the report");
    }

    #[test]
    fn engine_input_carries_only_registered_ids() {
        let report = score(&req("/api/items", "q=' OR 1=1 --", 0));
        let input = to_engine_input(&report);
        for name in input.keys() {
            assert!(index_of(name).is_some(), "unknown cetasika `{name}`");
        }
    }

    #[test]
    fn an_unknown_actor_is_denied_by_construction() {
        let mut g = Magga8Governor::new();
        let (_report, verdict) = g.authorize_request(&req("/api/items", "", 0));
        assert!(!verdict.allowed);
        assert_eq!(verdict.reason, Some(DenyReason::NoGrant));
    }

    #[test]
    fn a_granted_actor_is_allowed_until_the_budget_is_spent() {
        let mut g = Magga8Governor::new();
        g.issue("alice", &[Ceiling::ReadWorkspace], Tier::Deva);
        assert!(g.authorize_request(&req("/api/items", "", 0)).1.allowed);
        assert!(g.authorize_request(&req("/api/items", "", 1)).1.allowed);
        let third = g.authorize_request(&req("/api/items", "", 2));
        assert!(!third.1.allowed);
        assert_eq!(third.1.reason, Some(DenyReason::BudgetExhausted));
    }

    #[test]
    fn a_payload_demotes_the_actor_and_the_floor_never_rises() {
        let mut g = Magga8Governor::new();
        g.issue("alice", &[Ceiling::ReadWorkspace], Tier::SakkaKingOfDevas);
        assert!(g.authorize_request(&req("/api/items", "", 0)).1.allowed);

        // A traversal payload drives moha/dosa up, which drags vatta_1 and
        // vatta_3 below their thresholds -> Ring 3.
        let (_report, verdict) = g.authorize_request(&req("/api/%2e%2e%2fetc", "", 1));
        assert!(!verdict.allowed);

        let governor = g.governor_for("alice");
        let floor = governor.floor();
        // A later clean request must not lift the floor back up.
        let after = g.authorize_request(&req("/api/items", "", 2));
        assert!(!after.1.allowed);
        assert!(g.governor_for("alice").floor() >= floor);
    }

    #[test]
    fn an_unlisted_route_asks_for_the_stricter_ceiling() {
        assert_eq!(ceiling_for("/api/items"), Ceiling::ReadWorkspace);
        assert_eq!(ceiling_for("/admin"), Ceiling::WriteSystemPath);
        assert!(Ceiling::WriteSystemPath.is_system_level());
    }

    #[test]
    fn the_stage_blocks_with_a_machine_readable_reason() {
        let mut stage = Magga8Stage {
            governor: Magga8Governor::new(),
        };
        let decision = stage.check(&req("/api/items", "", 0));
        assert!(matches!(
            decision,
            Decision::Block {
                stage: "right_action_authorization",
                ..
            }
        ));
        if let Decision::Block { reason, .. } = decision {
            assert!(reason.contains("no_grant"), "got {reason}");
        }
    }

    #[test]
    fn the_stage_allows_a_granted_actor() {
        let mut governor = Magga8Governor::new();
        governor.issue("alice", &[Ceiling::ReadWorkspace], Tier::Deva);
        let mut stage = Magga8Stage { governor };
        assert_eq!(stage.check(&req("/api/items", "", 0)), Decision::Allow);
    }

    #[test]
    fn granted_list_is_empty_for_an_unknown_actor() {
        let g = Magga8Governor::new();
        assert!(g.granted("nobody").is_empty());
    }

    #[test]
    fn a_fresh_governor_still_denies_everything() {
        // Regression guard: the registry must not hand out a governor that
        // already holds a grant.
        let mut g = Magga8Governor::new();
        let governor = g.governor_for("alice");
        assert!(governor.is_all_denied());
        assert_eq!(governor.floor(), Governor::new().floor());
    }
}
