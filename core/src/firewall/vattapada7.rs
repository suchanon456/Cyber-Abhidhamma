// core/src/firewall/vattapada7.rs
// The seven vattapada of spec/Vattapada-7.json as a firewall stage.
//
// The pipeline asks: which of the seven practices did this request break?
// The engine answers with a score per vatta plus the ring rule the spec
// attaches to it; the stage blocks on the first triggered rule and names it
// with the spec's own `ring_transition` text, so no threshold is duplicated
// here.
//
// Naming rule (same as firewall/mod.rs:5-6 and magga8.rs): "vatta_N" below is
// the name of an engineering check. It is not a claim that the seven practices
// are implemented in full, and nothing here enforces anything on the operating
// system — see `usable_for_enforcement: false` in the spec.
//
// What this file does NOT do:
//   * it does not decay deltas over time (`decay_per_window` is unimplemented);
//
// `extra_trigger` (spec `policy_as_code.extra_trigger`): the engine reports
// `extra_triggered` per vatta (vatta_3/7 fire when dosa alone crosses 0.7,
// vatta_6 when musavada crosses 0.6). This stage blocks on it *before* the
// score-based ring rules, because the spec marks the extra trigger
// `immediate`. vatta_3 and vatta_7 share the same criterion, so the reason
// names the first one in spec order (vatta_3) and vatta_7 does not get to
// fire first. Deltas accumulate per actor (spec:200 — a delta is added into
// the actor's own base vector) through `note_event` for the spec's events and
// `add_base` for a standing state the caller already models.
//   * it cannot observe the extended-factor penalties (pharusa, pisunavaca,
//     musavada, kodha) from request text alone — those cetasikas stay 0.0 and
//     the canonical ones (moha, dosa, lobha, mana, ahirika) do the work;
//   * the payload events are applied as a union: the stage does not yet
//     distinguish sqli / xss / traversal, so a hit fires all three.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::vattapada::{Report, VattaScore, VattapadaEngine, VattapadaError};

use super::stages::{normalize, PayloadPatterns};
use super::{Decision, Request, Stage};

/// Starting value for every cetasika a vatta formula weighs positively, plus
/// `upekkha` (an extended factor, not one of the canonical 52, used by vatta_7
/// as a proxy). 0.5 is chosen by the authors of this file, not derived from
/// any canonical text: without a baseline the harmonic mean is 0.0 for every
/// actor (missing cetasikas count as 0.0 in the engine) and the stage would
/// block everything. With it, a request that fires no event scores 0.5 on
/// every vatta (each formula's weights sum to 1.0).
const BASELINE: [(&str, f64); 13] = [
    ("saddha", 0.5),
    ("jivitindriya", 0.5),
    ("hiri", 0.5),
    ("sati", 0.5),
    ("ottappa", 0.5),
    ("tatramajjhattata", 0.5),
    ("sammavaca", 0.5),
    ("karuna", 0.5),
    ("mudita", 0.5),
    ("adosa", 0.5),
    ("alobha", 0.5),
    ("panna", 0.5),
    ("upekkha", 0.5), // extended factor — see the module header
];

/// The `behavioral_mapping.events` keys this request corresponds to, in the
/// order their deltas are applied. Derived from the request text alone.
pub fn observed_events(req: &Request) -> Vec<&'static str> {
    let normalized_path = normalize(&req.path);
    let haystack = format!("{normalized_path} {}", normalize(&req.body));
    let payload_hit = PayloadPatterns::default()
        .patterns()
        .iter()
        .any(|p| haystack.contains(*p));

    let mut events = Vec::new();
    if payload_hit {
        // The three payload events of the spec, applied together: the pattern
        // family (sqli / xss / traversal) is not distinguished yet, so the
        // stage applies the union rather than guessing which one it saw.
        events.push("sqli_pattern_matched");
        events.push("xss_pattern_matched");
        events.push("traversal_pattern_matched");
    } else {
        events.push("payload_sanitized_ok");
    }
    if !normalized_path.starts_with("/api/") {
        events.push("route_not_allowed");
    }
    events
}

/// The deltas of one spec event, verbatim from `behavioral_mapping.events`.
fn event_deltas(event: &str) -> &[(&'static str, f64)] {
    match event {
        "sqli_pattern_matched" => &[("moha", 0.6), ("lobha", 0.2)],
        "xss_pattern_matched" => &[("moha", 0.5), ("dosa", 0.2)],
        "traversal_pattern_matched" => &[("lobha", 0.5), ("ahirika", 0.3)],
        // spec behavioral_mapping.events.rate_limit_exceeded — reported by
        // the RateLimit stage via `note_event`, never derived from the body.
        "rate_limit_exceeded" => &[("uddhacca", 0.5), ("dosa", 0.2)],
        "route_not_allowed" => &[("mana", 0.4), ("ahirika", 0.2)],
        "payload_sanitized_ok" => &[("sammavaca", 0.4), ("sati", 0.2)],
        _ => &[],
    }
}

/// The cetasika vector one request produces: baseline plus the deltas of every
/// observed event, each entry clamped to 0.0..=1.0.
pub fn deltas_for(req: &Request) -> HashMap<String, f64> {
    let mut deltas: HashMap<String, f64> = BASELINE
        .iter()
        .map(|(id, v)| (id.to_string(), *v))
        .collect();
    for event in observed_events(req) {
        for (id, value) in event_deltas(event) {
            let entry = deltas.entry(id.to_string()).or_insert(0.0);
            *entry = (*entry + value).clamp(0.0, 1.0);
        }
    }
    deltas
}

/// Scores one request with the given (normally canonical) engine.
pub fn evaluate_request(engine: &VattapadaEngine, req: &Request) -> Result<Report, VattapadaError> {
    engine.evaluate(&deltas_for(req))
}

/// The first vatta whose ring rule fired, in spec order (vatta_1..vatta_7).
pub fn first_triggered(report: &Report) -> Option<&VattaScore> {
    report.vatta.iter().find(|v| v.ring_triggered)
}

/// True when any vatta's `extra_trigger` fired on the scored vector
/// (vatta_3/6/7: one cetasika alone crossing the spec's own threshold).
pub fn extra_triggered(report: &Report) -> bool {
    report.vatta.iter().any(|v| v.extra_triggered)
}

/// The first vatta whose `extra_trigger` fired, in spec order.
pub fn first_extra_triggered(report: &Report) -> Option<&VattaScore> {
    report
        .vatta
        .iter()
        .find(|v| v.extra_triggered && v.extra_trigger.is_some())
}

/// Firewall stage that scores the request against the seven vattapada and
/// blocks on the first triggered ring rule, naming it from the spec.
pub struct Vattapada7Stage {
    pub engine: VattapadaEngine,
    /// Per-actor accumulated deltas (spec:200), shared across clones: a stage
    /// in the pipeline and its clone outside it accumulate as one. Starts
    /// empty, so a stage that never sees `note_event` scores exactly like the
    /// stateless helpers.
    history: Rc<RefCell<HashMap<String, HashMap<String, f64>>>>,
}

impl Clone for Vattapada7Stage {
    fn clone(&self) -> Self {
        Self {
            engine: self.engine.clone(),
            history: Rc::clone(&self.history),
        }
    }
}

impl Vattapada7Stage {
    pub fn canonical() -> Self {
        Self {
            engine: VattapadaEngine::canonical().expect("canonical spec must load"),
            history: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    /// Accumulates one spec event's deltas into `actor`'s base vector,
    /// clamped to 0.0..=1.0 (spec `behavioral_mapping._note`). Call it for
    /// events the request text alone cannot show, e.g. after the RateLimit
    /// stage reports `rate_limit_exceeded`.
    pub fn note_event(&mut self, actor: &str, event: &str) {
        let mut history = self.history.borrow_mut();
        let acc = history.entry(actor.to_string()).or_default();
        for (id, value) in event_deltas(event) {
            let entry = acc.entry(id.to_string()).or_insert(0.0);
            *entry = (*entry + value).clamp(0.0, 1.0);
        }
    }

    /// Adds one cetasika to `actor`'s accumulated base vector, on top of
    /// `BASELINE` (spec:200 — a delta is added into the actor's own base
    /// vector). `note_event` is the spec-driven caller; use this one when the
    /// caller already knows the actor's standing state and does not want to
    /// guess which spec event produced it. Later requests by that actor are
    /// scored with it, as is any clone of this stage.
    pub fn add_base(&mut self, actor: &str, cetasika: &str, value: f64) {
        let mut history = self.history.borrow_mut();
        let acc = history.entry(actor.to_string()).or_default();
        let entry = acc.entry(cetasika.to_string()).or_insert(0.0);
        *entry = (*entry + value).clamp(0.0, 1.0);
    }

    /// The report for one request including the actor's accumulated base —
    /// the exact vector `check` scores, for callers outside the firewall loop.
    pub fn report_for(&self, req: &Request) -> Result<Report, VattapadaError> {
        self.engine.evaluate(&self.merged_vector(req))
    }

    /// The vector the engine is asked to score: the baseline plus the events
    /// this request itself shows (`deltas_for`), plus the actor's accumulated
    /// deltas, clamped (the engine rejects values outside 0..1).
    fn merged_vector(&self, req: &Request) -> HashMap<String, f64> {
        let mut vector = deltas_for(req);
        if let Some(acc) = self.history.borrow().get(&req.actor) {
            for (id, value) in acc {
                let entry = vector.entry(id.clone()).or_insert(0.0);
                *entry = (*entry + value).clamp(0.0, 1.0);
            }
        }
        vector
    }
}

impl Stage for Vattapada7Stage {
    fn name(&self) -> &'static str {
        "vattapada7_scores"
    }

    fn check(&mut self, req: &Request) -> Decision {
        // Score the merged vector (baseline + this actor's accumulated
        // deltas), not the stateless `evaluate_request` vector.
        let vector = self.merged_vector(req);
        let report = match self.engine.evaluate(&vector) {
            Ok(report) => report,
            // Fail closed. Unreachable with the canonical engine and the
            // clamped vector above; kept so a spec edit that makes `evaluate`
            // error cannot turn this stage into an allow-all.
            Err(err) => {
                return Decision::Block {
                    stage: self.name(),
                    reason: format!("engine_error: {err}"),
                };
            }
        };
        // Extra triggers fire before the score-based ring rules: the spec
        // marks them `immediate` (one cetasika alone crossing the threshold
        // drops the ring at once, whatever the formula score says).
        if let Some(vatta) = first_extra_triggered(&report) {
            let trigger = vatta
                .extra_trigger
                .as_ref()
                .expect("first_extra_triggered only returns vattas with one");
            let reason = format!(
                "{} extra_trigger: {} {} {} -> Ring {} [{}]",
                vatta.id,
                trigger.condition_field,
                trigger.operator,
                trigger.value,
                trigger.to_ring,
                trigger.timing.as_deref().unwrap_or("immediate"),
            );
            return Decision::Block {
                stage: self.name(),
                reason,
            };
        }
        if let Some(vatta) = first_triggered(&report) {
            let reason = match &vatta.ring_transition {
                Some(text) => format!("{}: {text}", vatta.id),
                None => format!("{} triggered (no ring_transition in spec)", vatta.id),
            };
            return Decision::Block {
                stage: self.name(),
                reason,
            };
        }
        Decision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paramattha::cetasika::index_of;
    use crate::vattapada::Tier;

    fn req(path: &str, body: &str, now_ms: u64) -> Request {
        Request {
            actor: "alice".into(),
            path: path.into(),
            body: body.into(),
            now_ms,
        }
    }

    fn engine() -> VattapadaEngine {
        VattapadaEngine::canonical().expect("canonical spec must load")
    }

    #[test]
    fn every_baseline_and_event_cetasika_is_registered() {
        for (id, _) in BASELINE {
            // upekkha is an extended factor in the spec, deliberately not one
            // of the canonical 52; the engine accepts it as a plain key.
            if id != "upekkha" {
                assert!(index_of(id).is_some(), "unknown cetasika `{id}`");
            }
        }
        for event in [
            "sqli_pattern_matched",
            "xss_pattern_matched",
            "traversal_pattern_matched",
            "rate_limit_exceeded",
            "route_not_allowed",
            "payload_sanitized_ok",
        ] {
            for (id, _) in event_deltas(event) {
                assert!(index_of(id).is_some(), "unknown cetasika `{id}`");
            }
        }
    }

    #[test]
    fn a_clean_api_request_fires_only_the_sanitized_event() {
        assert_eq!(
            observed_events(&req("/api/items", "q=shoes", 0)),
            vec!["payload_sanitized_ok"]
        );
    }

    #[test]
    fn a_clean_api_request_is_allowed_and_lands_on_human_tier() {
        let report = evaluate_request(&engine(), &req("/api/items", "q=shoes", 0)).unwrap();
        assert!(report.vatta.iter().all(|v| !v.ring_triggered));
        // Baseline 0.5 everywhere plus sammavaca/sati from `payload_sanitized_ok`
        // measures indra_score ≈ 0.567 — inside the spec's human band (>= 0.4).
        assert_eq!(
            report.tier,
            Tier::Human,
            "indra_score = {}",
            report.indra_score
        );
        assert!(report.indra_score >= 0.4 && report.indra_score < 0.6);
    }

    #[test]
    fn the_report_holds_seven_vatta_in_spec_order() {
        let report = evaluate_request(&engine(), &req("/api/items", "", 0)).unwrap();
        let ids: Vec<&str> = report.vatta.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(
            ids,
            ["vatta_1", "vatta_2", "vatta_3", "vatta_4", "vatta_5", "vatta_6", "vatta_7"]
        );
    }

    #[test]
    fn a_traversal_payload_breaks_vatta_1_and_the_stage_names_the_spec_rule() {
        let req = req("/api/%2e%2e%2fetc", "", 0);
        let report = evaluate_request(&engine(), &req).unwrap();
        let first = first_triggered(&report).expect("a ring rule must fire");
        assert_eq!(first.id, "vatta_1");
        assert_eq!(first.ring_target, Some(3));

        let mut stage = Vattapada7Stage::canonical();
        assert!(matches!(
            stage.check(&req),
            Decision::Block {
                stage: "vattapada7_scores",
                ..
            }
        ));
        if let Decision::Block { reason, .. } = stage.check(&req) {
            assert!(reason.starts_with("vatta_1:"), "got {reason}");
            assert!(reason.contains("Ring 3"), "got {reason}");
        }
    }

    #[test]
    fn an_unlisted_route_breaks_vatta_2_humility() {
        let req = req("/admin", "", 0);
        let report = evaluate_request(&engine(), &req).unwrap();
        let first = first_triggered(&report).expect("a ring rule must fire");
        assert_eq!(first.id, "vatta_2");
        assert_eq!(first.ring_target, Some(1));

        let mut stage = Vattapada7Stage::canonical();
        if let Decision::Block { reason, .. } = stage.check(&req) {
            assert!(reason.starts_with("vatta_2:"), "got {reason}");
            assert!(reason.contains("Ring 1"), "got {reason}");
        }
    }

    #[test]
    fn scoring_is_a_pure_function_of_the_request() {
        let engine = engine();
        let a = evaluate_request(&engine, &req("/api/x", "q=1", 0)).unwrap();
        let b = evaluate_request(&engine, &req("/api/x", "q=1", 999)).unwrap();
        assert_eq!(a, b, "now_ms must not change the report");
    }

    #[test]
    fn deltas_match_what_the_engine_was_asked_to_score() {
        let req = req("/api/%2e%2e%2fetc", "", 0);
        let engine = engine();
        let direct = engine.evaluate(&deltas_for(&req)).unwrap();
        let via_helper = evaluate_request(&engine, &req).unwrap();
        assert_eq!(direct, via_helper);
    }

    #[test]
    fn an_accumulated_dosa_fires_vatta_3_extra_trigger() {
        // 4 x rate_limit_exceeded -> dosa 0.8 (> 0.7), uddhacca 1.0 (spec:217
        // gives each event dosa 0.2, so one event alone can never fire it).
        let mut stage = Vattapada7Stage::canonical();
        for _ in 0..4 {
            stage.note_event("alice", "rate_limit_exceeded");
        }
        let req = req("/api/items", "q=shoes", 0);
        if let Decision::Block { reason, .. } = stage.check(&req) {
            assert!(reason.starts_with("vatta_3 extra_trigger"), "got {reason}");
            assert!(reason.contains("dosa > 0.7"), "got {reason}");
            assert!(reason.contains("Ring 2"), "got {reason}");
        } else {
            panic!("the extra trigger must block, got Allow");
        }
    }

    #[test]
    fn below_the_spec_threshold_the_extra_trigger_does_not_fire() {
        // 3 events -> dosa 0.6 (<= 0.7), so the extra trigger must stay
        // silent. The block has to come from a score-based ring rule instead:
        // uddhacca 1.0 costs vatta_2 (humility) 0.4 of penalty margin.
        let mut stage = Vattapada7Stage::canonical();
        for _ in 0..3 {
            stage.note_event("alice", "rate_limit_exceeded");
        }
        let req = req("/api/items", "q=shoes", 0);
        let report = stage.report_for(&req).unwrap();
        assert!(!extra_triggered(&report), "dosa 0.6 must not fire it");
        let first = first_triggered(&report).expect("a score-based rule must fire");
        let expected_prefix = format!("{}:", first.id);
        match stage.check(&req) {
            Decision::Block { reason, .. } => {
                assert!(reason.starts_with(&expected_prefix), "got {reason}");
                assert!(!reason.contains("extra_trigger"), "got {reason}");
            }
            Decision::Allow => panic!("a ring rule must block, got Allow"),
            Decision::Throttle { .. } => panic!("a ring rule must block, got Throttle"),
        }
    }

    #[test]
    fn extra_trigger_blocks_though_vatta_3_itself_is_above_the_ring_bound() {
        // vatta_3 = 0.5*sammavaca + 0.25*karuna + 0.15*mudita + 0.1*adosa
        //           - 0.8*dosa. With every positive at 1.0 and dosa 0.72 it
        // scores 0.424 — above the spec's 0.4 bound, so vatta_3's own
        // score-based rule stays quiet — while dosa alone is over the extra
        // trigger's 0.7. The block can only come from the extra trigger.
        // vatta_7 shares the dosa criterion but comes later in spec order, so
        // it must not be the one that fires.
        let mut stage = Vattapada7Stage::canonical();
        for id in ["sammavaca", "karuna", "mudita", "adosa"] {
            stage.add_base("alice", id, 1.0);
        }
        stage.add_base("alice", "dosa", 0.72);
        let req = req("/api/items", "q=shoes", 0);

        let report = stage.report_for(&req).unwrap();
        let v3 = &report.vatta[2];
        assert_eq!(v3.id, "vatta_3");
        assert!((v3.score - 0.424).abs() < 1e-9, "vatta_3 = {}", v3.score);
        assert!(!v3.ring_triggered, "vatta_3's score rule must stay quiet");
        assert!(v3.extra_triggered);
        assert_eq!(
            first_extra_triggered(&report).map(|v| v.id.as_str()),
            Some("vatta_3")
        );
        // vatta_7 shares the dosa > 0.7 criterion and its score-based rule
        // does fire here, but extra triggers are consulted first and vatta_3
        // comes earlier in spec order — so vatta_3's extra trigger is what
        // names this block, not vatta_7's ring rule.
        if let Some(first) = first_triggered(&report) {
            assert_ne!(
                first.id, "vatta_3",
                "vatta_3's score-based rule must stay quiet, it scored {}",
                first.score
            );
        }

        match stage.check(&req) {
            Decision::Block { reason, .. } => {
                assert!(reason.starts_with("vatta_3 extra_trigger"), "got {reason}");
                assert!(reason.contains("Ring 2"), "got {reason}");
            }
            other => panic!("the extra trigger must block, got {other:?}"),
        }
    }

    #[test]
    fn vatta_7_extra_trigger_carries_its_own_target_of_ring_three() {
        // docs/architecture/04-vattapada7.md §3.1: vatta_3 and vatta_7 share the
        // same criterion (`dosa > 0.7`, immediate) but the spec gives them
        // different targets — vatta_3 -> Ring 2 (spec:442-448), vatta_7 ->
        // Ring 3 (spec:665-671). Reading one target for both would silently
        // downgrade the anger circuit breaker to vatta_3's gentler ring.
        let mut stage = Vattapada7Stage::canonical();
        stage.add_base("alice", "dosa", 0.72);
        let report = stage.report_for(&req("/api/items", "q=shoes", 0)).unwrap();

        let v7 = report
            .vatta
            .iter()
            .find(|v| v.id == "vatta_7")
            .expect("vatta_7 must be in the report");
        let trigger = v7.extra_trigger.as_ref().expect("vatta_7 has one");
        assert!(v7.extra_triggered, "dosa 0.72 > 0.7 must fire vatta_7");
        assert_eq!(trigger.condition_field, "dosa");
        assert_eq!(trigger.operator, ">");
        assert_eq!(trigger.value, 0.7);
        assert_eq!(
            trigger.to_ring, 3,
            "vatta_7 must drop to Ring 3, not Ring 2"
        );
        assert_eq!(trigger.timing.as_deref(), Some("immediate"));

        // vatta_3 keeps Ring 2 for the same criterion, so the two differ only
        // in `to_ring` — and the stage names the earlier one in spec order.
        let v3 = report
            .vatta
            .iter()
            .find(|v| v.id == "vatta_3")
            .expect("vatta_3 must be in the report");
        let v3_trigger = v3.extra_trigger.as_ref().expect("vatta_3 has one");
        assert_eq!(v3_trigger.condition_field, trigger.condition_field);
        assert_eq!(v3_trigger.value, trigger.value);
        assert_eq!(v3_trigger.to_ring, 2);
        assert_eq!(
            first_extra_triggered(&report).map(|v| v.id.as_str()),
            Some("vatta_3"),
            "spec order decides which of the two identical criteria names the block"
        );
    }

    #[test]
    fn add_base_is_shared_by_every_clone_of_the_stage() {
        let mut stage = Vattapada7Stage::canonical();
        let clone = stage.clone();
        stage.add_base("alice", "dosa", 0.72);
        let report = clone.report_for(&req("/api/items", "q=shoes", 0)).unwrap();
        assert!(report.vatta[2].extra_triggered, "clone must see the base");
        // Another actor is unaffected.
        let other = Request {
            actor: "bob".into(),
            ..req("/api/items", "q=shoes", 0)
        };
        let report = stage.report_for(&other).unwrap();
        assert!(!report.vatta[2].extra_triggered);
    }

    #[test]
    fn a_clean_request_still_allows_with_an_empty_history() {
        // note_event is opt-in: without it the stage behaves exactly like
        // the stateless helpers, including vatta_7's identical dosa shadow.
        let mut stage = Vattapada7Stage::canonical();
        assert_eq!(
            stage.check(&req("/api/items", "q=shoes", 0)),
            Decision::Allow
        );
    }
}
