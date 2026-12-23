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
//   * it does not implement `extra_trigger` (vatta_3/6/7 also drop a ring when
//     dosa/musavada alone crosses 0.6/0.7) — the engine reads only
//     `ring_transition`, so only the `vatta_N < X` rules can fire here;
//   * it does not decay deltas over time (`decay_per_window` is unimplemented);
//   * it cannot observe the extended-factor penalties (pharusa, pisunavaca,
//     musavada, kodha) from request text alone — those cetasikas stay 0.0 and
//     the canonical ones (moha, dosa, lobha, mana, ahirika) do the work;
//   * the payload events are applied as a union: the stage does not yet
//     distinguish sqli / xss / traversal, so a hit fires all three.

use std::collections::HashMap;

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
pub fn evaluate_request(
    engine: &VattapadaEngine,
    req: &Request,
) -> Result<Report, VattapadaError> {
    engine.evaluate(&deltas_for(req))
}

/// The first vatta whose ring rule fired, in spec order (vatta_1..vatta_7).
pub fn first_triggered(report: &Report) -> Option<&VattaScore> {
    report.vatta.iter().find(|v| v.ring_triggered)
}

/// Firewall stage that scores the request against the seven vattapada and
/// blocks on the first triggered ring rule, naming it from the spec.
pub struct Vattapada7Stage {
    pub engine: VattapadaEngine,
}

impl Vattapada7Stage {
    pub fn canonical() -> Self {
        Self {
            engine: VattapadaEngine::canonical().expect("canonical spec must load"),
        }
    }
}

impl Stage for Vattapada7Stage {
    fn name(&self) -> &'static str {
        "vattapada7_scores"
    }

    fn check(&mut self, req: &Request) -> Decision {
        let report = match evaluate_request(&self.engine, req) {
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
        assert_eq!(report.tier, Tier::Human, "indra_score = {}", report.indra_score);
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
    fn the_stage_allows_a_clean_request() {
        let mut stage = Vattapada7Stage::canonical();
        assert_eq!(stage.check(&req("/api/items", "q=shoes", 0)), Decision::Allow);
    }
}
