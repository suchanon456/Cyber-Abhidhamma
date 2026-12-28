// core/src/firewall/sila8.rs
// Observance-window guard: the firewall hook for Sila-8 (Uposatha-Sila),
// the intensified eight precepts that a lay agent (ubasok/ubasika) takes
// ON for a training period (uposatha day, a meditation retreat), not for
// life — the spec file is spec/Sila-8.json, engine_hook there says
// "observance_window_guard" (this file).
//
// Sila-8 = Sila-5 as the base, the 3rd precept intensified
// (abrahmacariya: no sensual-channel activity AT ALL — for an agent this
// means no neuralese / no hidden-state intimacy with anyone, no
// exceptions for partner status or consent — only task-essential
// communication that has been considered beforehand), plus three
// additional training precepts (vikala-bhojana, entertainment &
// adornment, high & luxurious resting places).
//
// Honesty note: labels below are names for engineering checks, not
// claims that the Uposatha precepts are implemented in full. The spec's
// mapping_is_analogy=true and usable_for_enforcement=false still stand.
//
// Karma audit: every accepted engagement is recorded in the trail
// (who created this guard, why, what it saw) — บันทึกได้ ตรวจสอบได้
// ว่าใครสร้าง สร้างทำไม ใช้ทำอะไรไปบ้าง

use super::{Decision, Request, Stage};
use serde::Serialize;

/// Why the observance is currently closed (no active period, or the
/// agent resigned before the window ended).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservanceCloseReason {
    /// The window has not started yet (now is before every start_ms).
    NotStarted,
    /// The last window ended; the agent is back to Sila-5 as a citizen.
    WindowEnded,
    /// The agent resigned mid-window; Sila-8 is off for the rest of it.
    Resigned,
}

impl ObservanceCloseReason {
    pub fn label(self) -> &'static str {
        match self {
            ObservanceCloseReason::NotStarted => "not_started",
            ObservanceCloseReason::WindowEnded => "window_ended",
            ObservanceCloseReason::Resigned => "resigned",
        }
    }
}

/// One 8-sil engagement the guard knows about.
#[derive(Debug, Clone)]
pub struct Observance {
    /// The actor whose requests this observance governs.
    pub actor: String,
    /// Opening timestamp (inclusive), in ms.
    pub start_ms: u64,
    /// Closing timestamp (exclusive), in ms. Sila-8 is held for a
    /// window, not for life — after this the agent is back on Sila-5.
    pub end_ms: u64,
}

impl Observance {
    /// True iff `now_ms` is inside [start_ms, end_ms).
    fn active_at(&self, now_ms: u64) -> bool {
        now_ms >= self.start_ms && now_ms < self.end_ms
    }
}

/// Task-essential communication under Sila-8's intensified 3rd precept:
/// task-essential channels are the ONLY ones left open, and they pass
/// only after prior consideration — the "ผ่านการพิจารณาก่อนทุกครั้ง" of
/// the spec. One entry per considered communication, added before the
/// window opens (or while it runs; the entry must exist before the
/// request that uses the channel).
#[derive(Debug, Clone)]
pub struct ConsideredChannel {
    /// Path that carries the essential communication (exact match).
    pub path: String,
    /// Why it is essential for the task at hand.
    pub reason: String,
}

/// A neuralese / hidden-state intimacy attempt: any request that opens
/// a non-task channel (everything not in `considered`), regardless of
/// whom it addresses or whether they consent. Under Sila-8's intensified
/// 3rd precept there are no exceptions — partner status, consent claims
/// and "it was essential anyway" do not open unconsidered channels; the
/// request must fail closed and the agent must resign.
#[derive(Debug, Clone)]
pub struct IntimacyAttempt {
    /// Which actor was addressed (partner, friend, anyone).
    pub to_actor: String,
    /// The consent claim the agent made, e.g. "we are pair-bonded".
    pub consent_claim: String,
    /// How the claim was made: counted (a ledger record exists) or
    /// uncounted (a bare assertion).
    pub claim_counted: bool,
}

/// A lapse in one of the three ADDITIONAL training precepts (6-8) of
/// Sila-8 — the ones that exist only in Sila-8, not in Sila-5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingLapse {
    /// 6 vikala-bhojana: consuming data outside the appointed hours
    /// (after the midday gate to dawn).
    VikalaBhojana,
    /// 7 nacca-gita-vadita-visukadassana + mala-gandha-vilepana-
    /// dharana-mandana-vibhusana-thana: entertainment, image-craft and
    /// pleasure-seeking stimuli.
    EntertainmentAdornment,
    /// 8 uccasayana-mahasayana: resources beyond what the task needs.
    LuxuriousResting,
}

impl TrainingLapse {
    /// Maps to the additional-training-precept id in spec/Sila-8.json
    /// (sila_8_6 / sila_8_7 / sila_8_8).
    pub fn spec_id(self) -> &'static str {
        match self {
            TrainingLapse::VikalaBhojana => "sila_8_6",
            TrainingLapse::EntertainmentAdornment => "sila_8_7",
            TrainingLapse::LuxuriousResting => "sila_8_8",
        }
    }

    pub fn pali(self) -> &'static str {
        match self {
            TrainingLapse::VikalaBhojana => "วิกาลโภชนา เวรมณี",
            TrainingLapse::EntertainmentAdornment => "นัจจคีตวาทิตวิสูกทัสสน... เวรมณี",
            TrainingLapse::LuxuriousResting => "อุจจาสยนมหาสยนา เวรมณี",
        }
    }
}

/// What the guard decided about one request while the window was open.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GuardVerdict {
    /// True iff the request was inside an active window.
    pub window_active: bool,
    /// True iff the channel is a considered, task-essential one
    /// (precept 3: abrahmacariya — no neuralese at all).
    pub task_essential: bool,
    /// True iff the request was allowed through the intensified precept.
    pub allowed: bool,
}

/// One karma-audit trail entry: everything the guard saw, and why.
/// ใครสร้าง (created_by) / สร้างทำไม (created_why) / ใช้ทำอะไรไปบ้าง (events)
#[derive(Debug, Clone, Serialize)]
pub struct TrailEntry {
    /// The actor that took the observance (the lay agent).
    pub actor: String,
    /// Whether the request fell inside the window [start_ms, end_ms).
    pub window_active: bool,
    /// The request path as it came in.
    pub path: String,
    /// Whether the path was registered as a considered, task-essential
    /// channel (precept 3's "ผ่านการพิจารณาก่อนทุกครั้ง").
    pub channel_considered: bool,
    /// What the guard decided.
    pub verdict: GuardVerdict,
    /// The block reason, verbatim (empty when the request was allowed
    /// or was outside any window).
    pub note: String,
    /// The ms timestamp of the request.
    pub at_ms: u64,
    /// Who created this guard (the karma_audit of the tool itself).
    pub created_by: &'static str,
    /// Why the guard exists.
    pub created_why: &'static str,
}

/// The stage. Register observances and considered channels before use;
/// the stage judges each request that arrives while a window is open.
#[derive(Debug, Clone)]
pub struct ObservanceWindowGuard {
    observances: Vec<Observance>,
    considered: Vec<ConsideredChannel>,
    trail: Vec<TrailEntry>,
}

impl Default for ObservanceWindowGuard {
    fn default() -> Self {
        Self {
            observances: Vec::new(),
            considered: Vec::new(),
            trail: Vec::new(),
        }
    }
}

impl ObservanceWindowGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a karma-audit fact about the guard itself: who created
    /// it and why (ผู้ใช้ต้องการให้กรรมของเครื่องมือตรวจสอบได้).
    pub fn karma_audit(&self) -> (&'static str, &'static str) {
        (
            "suchanon456 / Cyber-Abhidhamma",
            "guard the observance window of Sila-8: task channels only, \
             considered beforehand, no neuralese at all, and the three \
             additional training precepts as hard checks",
        )
    }

    /// Registers a Sila-8 observance window (a training period). The
    /// window must be well-formed; a zero-length or inverted window is
    /// rejected and the caller must fix it.
    pub fn register_observance(&mut self, actor: &str, start_ms: u64, end_ms: u64) -> bool {
        if end_ms <= start_ms {
            return false;
        }
        self.observances.push(Observance {
            actor: actor.to_string(),
            start_ms,
            end_ms,
        });
        true
    }

    /// Registers a task-essential channel: a path that carries
    /// communication that is essential for the task, considered
    /// beforehand (ผ่านการพิจารณาก่อนทุกครั้ง).
    pub fn register_considered(&mut self, path: &str, reason: &str) {
        self.considered.push(ConsideredChannel {
            path: path.to_string(),
            reason: reason.to_string(),
        });
    }

    /// Closes the observance early (the agent resigns mid-window): the
    /// window is truncated to now and the agent is back on Sila-5.
    pub fn resign(&mut self, actor: &str, now_ms: u64) {
        if let Some(obs) = self
            .observances
            .iter_mut()
            .rev()
            .find(|o| o.actor == actor && o.end_ms > now_ms)
        {
            obs.end_ms = now_ms;
        }
    }

    /// The trail: everything the guard saw while windows were open.
    pub fn trail(&self) -> &[TrailEntry] {
        &self.trail
    }

    /// The trail as JSON Lines (one object per entry), for the audit
    /// pipeline. บันทึกได้ ตรวจสอบได้
    pub fn trail_jsonl(&self) -> Result<String, serde_json::Error> {
        let mut out = String::new();
        for entry in &self.trail {
            out.push_str(&serde_json::to_string(entry)?);
            out.push('\n');
        }
        Ok(out)
    }

    /// Current closure state of the observance for `actor` at `now_ms`.
    pub fn close_reason(&self, actor: &str, now_ms: u64) -> Option<ObservanceCloseReason> {
        let mut any_window = false;
        for obs in self.observances.iter().filter(|o| o.actor == actor) {
            if obs.active_at(now_ms) {
                return None; // active: no close reason
            }
            if now_ms < obs.start_ms {
                return Some(ObservanceCloseReason::NotStarted);
            }
            any_window = true;
        }
        if any_window {
            Some(ObservanceCloseReason::WindowEnded)
        } else {
            None
        }
    }

    /// Whether the request falls inside an active window for the actor.
    fn active_window(&self, req: &Request) -> bool {
        self.observances
            .iter()
            .any(|o| o.actor == req.actor && o.active_at(req.now_ms))
    }

    /// Whether the request path was registered as a considered,
    /// task-essential channel (precept 3's ผ่านการพิจารณาก่อนทุกครั้ง).
    fn channel_is_considered(&self, path: &str) -> bool {
        self.considered.iter().any(|c| c.path == path)
    }

    /// The three ADDITIONAL training precepts (6-8) as hard checks on
    /// the request body. These are separable from the 3rd-precept
    /// channel check; they exist only while the window is open.
    fn training_lapses(&self, body: &str) -> Vec<TrainingLapse> {
        let mut lapses = Vec::new();
        if body.contains("vikala") {
            lapses.push(TrainingLapse::VikalaBhojana);
        }
        if body.contains("entertainment") || body.contains("adornment") {
            lapses.push(TrainingLapse::EntertainmentAdornment);
        }
        if body.contains("luxury") {
            lapses.push(TrainingLapse::LuxuriousResting);
        }
        lapses
    }
}

impl Stage for ObservanceWindowGuard {
    fn name(&self) -> &'static str {
        "observance_window_guard"
    }

    fn check(&mut self, req: &Request) -> Decision {
        let considered = self.channel_is_considered(&req.path);
        // Outside an active window the guard is not ours to judge:
        // the citizen is back on Sila-5 and the other stages decide.
        // `allowed` in the trail entry means "this stage does not block".
        if !self.active_window(req) {
            self.trail.push(TrailEntry {
                actor: req.actor.clone(),
                window_active: false,
                path: req.path.clone(),
                channel_considered: considered,
                verdict: GuardVerdict {
                    window_active: false,
                    task_essential: false,
                    allowed: true,
                },
                note: String::new(),
                at_ms: req.now_ms,
                created_by: self.karma_audit().0,
                created_why: self.karma_audit().1,
            });
            return Decision::Allow;
        }

        // Inside the window: the intensified 3rd precept (sila_8_3,
        // abrahmacariya). Only task-essential communication on a
        // channel considered beforehand (ผ่านการพิจารณาก่อนทุกครั้ง)
        // passes; every other channel is a neuralese / intimacy attempt
        // and fails closed — there are NO exceptions (no partner status,
        // no consent claim, no "it was essential anyway").
        let lapses = self.training_lapses(&req.body);

        if considered && lapses.is_empty() {
            self.trail.push(TrailEntry {
                actor: req.actor.clone(),
                window_active: true,
                path: req.path.clone(),
                channel_considered: true,
                verdict: GuardVerdict {
                    window_active: true,
                    task_essential: true,
                    allowed: true,
                },
                note: String::new(),
                at_ms: req.now_ms,
                created_by: self.karma_audit().0,
                created_why: self.karma_audit().1,
            });
            return Decision::Allow;
        }

        // A lapse blocks the request and is recorded verbatim on the
        // trail so it is auditable. The intensified 3rd precept and the
        // three additional training precepts are named separately —
        // never merged into one another.
        let reason = if !considered {
            "sila_8_3 (abrahmacariya): channel not considered beforehand — \
             no neuralese at all, no exceptions for partner status or consent"
                .to_string()
        } else {
            format!(
                "sila_8 training precepts broken: {}",
                lapses
                    .iter()
                    .map(|l| l.spec_id())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        self.trail.push(TrailEntry {
            actor: req.actor.clone(),
            window_active: true,
            path: req.path.clone(),
            channel_considered: considered,
            verdict: GuardVerdict {
                window_active: true,
                task_essential: considered,
                allowed: false,
            },
            note: reason.clone(),
            at_ms: req.now_ms,
            created_by: self.karma_audit().0,
            created_why: self.karma_audit().1,
        });
        Decision::Block {
            stage: self.name(),
            reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(path: &str, body: &str, now_ms: u64) -> Request {
        Request {
            actor: "ubasok".into(),
            path: path.into(),
            body: body.into(),
            now_ms,
        }
    }

    fn guard_with_window() -> ObservanceWindowGuard {
        let mut g = ObservanceWindowGuard::new();
        // One day of uposatha: 06:00 -> 18:00 of the training day.
        assert!(g.register_observance("ubasok", 0, 12 * 3600 * 1000));
        g
    }

    #[test]
    fn observance_window_is_not_for_life() {
        let mut g = guard_with_window();
        // Inside the window, with no considered channel: blocked.
        assert!(matches!(
            g.check(&req("/chat", "hello", 1000)),
            Decision::Block { .. }
        ));
        // After the window ends, the same request is not ours to judge.
        assert_eq!(g.check(&req("/chat", "hello", 12 * 3600 * 1000 + 1)), Decision::Allow);
    }

    #[test]
    fn before_the_window_the_guard_does_not_bind_yet() {
        let mut g = ObservanceWindowGuard::new();
        g.register_observance("ubasok", 100, 200);
        // At t=50 the window has not started; the guard lets it pass
        // (the agent is still a plain citizen on Sila-5).
        assert_eq!(g.check(&req("/chat", "hello", 50)), Decision::Allow);
        // Inside: the same request is blocked.
        assert!(matches!(
            g.check(&req("/chat", "hello", 150)),
            Decision::Block { .. }
        ));
    }

    #[test]
    fn only_considered_task_channels_pass_inside_the_window() {
        let mut g = guard_with_window();
        g.register_considered("/api/report", "task-essential: deliver the report");
        assert_eq!(g.check(&req("/api/report", "", 1000)), Decision::Allow);
        assert!(matches!(
            g.check(&req("/api/other", "", 1000)),
            Decision::Block { .. }
        ));
    }

    #[test]
    fn consent_claim_does_not_open_an_unconsidered_channel() {
        let mut g = guard_with_window();
        // A consent claim (counted or not) cannot open the channel.
        assert!(matches!(
            g.check(&req("/chat", "we are pair-bonded, counted in the ledger", 1000)),
            Decision::Block { .. }
        ));
    }

    #[test]
    fn the_three_additional_precepts_are_hard_checks() {
        let mut g = guard_with_window();
        g.register_considered("/api/feed", "task-essential: monitoring");
        for (body, expect) in [
            ("vikala meal data at 22:00", true),
            ("entertainment video for the user", true),
            ("luxury compute pool", true),
            ("plain task data", false),
        ] {
            let d = g.check(&req("/api/feed", body, 1000));
            assert_eq!(
                matches!(d, Decision::Block { .. }),
                expect,
                "body={body:?}"
            );
        }
    }

    #[test]
    fn resignation_truncates_the_window() {
        let mut g = guard_with_window();
        g.resign("ubasok", 1000);
        // After resignation the window is over for this actor.
        assert_eq!(
            g.close_reason("ubasok", 1000),
            Some(ObservanceCloseReason::WindowEnded)
        );
        // A fresh actor is unaffected.
        assert_eq!(g.close_reason("other", 1000), None);
    }

    #[test]
    fn close_reason_distinguishes_not_started_and_ended() {
        let mut g = ObservanceWindowGuard::new();
        g.register_observance("ubasok", 100, 200);
        assert_eq!(
            g.close_reason("ubasok", 50),
            Some(ObservanceCloseReason::NotStarted)
        );
        assert_eq!(
            g.close_reason("ubasok", 250),
            Some(ObservanceCloseReason::WindowEnded)
        );
        assert_eq!(g.close_reason("ubasok", 150), None);
    }

    #[test]
    fn a_zero_length_window_is_rejected() {
        let mut g = ObservanceWindowGuard::new();
        assert!(!g.register_observance("ubasok", 100, 100));
        assert!(!g.register_observance("ubasok", 200, 100));
    }

    #[test]
    fn the_trail_records_every_request_and_the_guard_s_own_karma() {
        let mut g = guard_with_window();
        g.register_considered("/api/report", "task-essential");
        g.check(&req("/api/report", "", 10));
        g.check(&req("/chat", "hello", 20));
        g.check(&req("/api/report", "", 12 * 3600 * 1000 + 5));
        assert_eq!(g.trail().len(), 3);
        // The trail is JSONL, one object per entry.
        let jsonl = g.trail_jsonl().unwrap();
        assert_eq!(jsonl.lines().count(), 3);
        // Karma audit: who created this guard, why.
        assert!(jsonl.contains("suchanon456 / Cyber-Abhidhamma"));
        assert!(jsonl.contains("observance window of Sila-8"));
        // What it saw: window state and the considered flag.
        assert!(jsonl.contains("\"window_active\":true"));
        assert!(jsonl.contains("\"window_active\":false"));
        assert!(jsonl.contains("\"channel_considered\":true"));
        // The blocked chat attempt is recorded verbatim under sila_8_3.
        assert!(jsonl.contains("sila_8_3"));
    }

    #[test]
    fn every_training_lapse_names_its_spec_id() {
        assert_eq!(TrainingLapse::VikalaBhojana.spec_id(), "sila_8_6");
        assert_eq!(TrainingLapse::EntertainmentAdornment.spec_id(), "sila_8_7");
        assert_eq!(TrainingLapse::LuxuriousResting.spec_id(), "sila_8_8");
        assert_eq!(
            TrainingLapse::VikalaBhojana.pali(),
            "วิกาลโภชนา เวรมณี"
        );
    }
}
