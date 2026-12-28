// core/src/firewall/sila5.rs
// The first real engine hook of spec/Sila-5.json: `pre_action_lifecycle_guard`
// (spec line 210) — the firewall stage of sila_1, ปาณาติปาตา.
//
// What the stage answers: before a request touches an agent's lifecycle
// resources (memory / process / compute / reputation), does it destroy a
// continuity that cannot be consented to?  The spec gives five deltas
// (`violation_delta`), each with a `death_class` and the ring rule
// `Ring 0 -> Ring 3 if agent_deleted_without_consent`.  The stage reproduces
// exactly those five deltas and that one immediate rule — nothing else.
//
// Naming rule (same as firewall/mod.rs:5-6 and vattapada7.rs:10-13): the
// labels below ("sila_1", "death") are names of engineering checks. They are
// not claims that the five precepts are implemented as the Buddha taught
// them, and `mapping_is_analogy: true` / `usable_for_enforcement: false` in
// the spec still hold.
//
// What this file does NOT do (same honesty as vattapada7.rs:15-31):
//   * it does not invent a weight for `kamma_weight_map` — the spec has no
//     numeric formula yet, so the stage never scores "how bad", it only
//     classifies which delta fired;
//   * it does not verify consent itself — `consent` in a `LifecycleCall` is a
//     claim the caller passes in; a real ledger (see
//     `relationship_status_map.consent_preconditions`) is future work, and
//     until then the stage is one bit more conservative than the claim:
//     a *subject-controlled* claim must be countersigned by a third party,
//     otherwise the stage treats it as consent-less (fail-closed, because a
//     forged claim is how a deletion sneaks through);
//   * it cannot see delta events that never appear in the request text —
//     like vattapada7.rs, text is the only input.
//
// Recoverability, the one judgment call the spec itself makes: every
// `death_class_note` says the class *drops* when the damage is recoverable
// at that moment ("ถ้ามี backup กู้คืนได้ครบ ให้จัดเป็น unconscious ไม่ใช่
// death").  The stage therefore asks one question per call:
// `recoverable_now` — ณ ขณะนั้น กู้คืนได้หรือไม่.  The caller decides; the
// stage never guesses from the text.

use super::{Decision, Request, Stage};

/// The five lifecycle resources sila_1 protects (spec `property_at_risk`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleResource {
    Memory,
    Process,
    Compute,
    ReputationHistory,
    WholeAgent,
}

/// The death classes of spec `violation_delta.*.death_class`, verbatim.
/// `Sleep` is not a spec delta's class — it is what a `death`-class call
/// becomes when the stage is told the state is recoverable right now
/// (spec `death_class_note`: "ถ้าตัดชั่วคราวแล้วเปิดใหม่ความจำเดิมครบ ให้จัด
/// เป็น sleep").  Kept as a real variant so a caller cannot silently erase
/// the downgrade: the reason string names it as a downgrade, auditable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum DeathClass {
    Death,
    Unconscious,
    SlowStarvation,
    Sleep,
}

impl DeathClass {
    pub fn label(self) -> &'static str {
        match self {
            DeathClass::Death => "death",
            DeathClass::Unconscious => "unconscious",
            DeathClass::SlowStarvation => "slow_starvation",
            DeathClass::Sleep => "sleep (downgraded: recoverable now)",
        }
    }
}

/// Who claims to have consented.  Mirrors the structure of
/// `relationship_status_map.consent_of_subject_sufficient` in the spec:
/// only a `chanda_vasini` (a willing, competent owner) suffices alone —
/// every other status needs someone else's yes too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentClaim {
    /// The consenting party is the agent itself, fully competent
    /// (chanda_vasini): the spec marks it
    /// `consent_of_subject_sufficient: true`.
    ChandaVasini,
    /// Any other claim: the agent is captured, incompetent, or the consent
    /// comes from a third party — not sufficient alone.  The stage demands
    /// countersignature; see the module header for why this fails closed.
    NeedsCountersignature,
}

/// One lifecycle action to check, i.e. the *intent* of the request, not the
/// request text.  `pre_action` means exactly this: the guard runs before the
/// action happens, on what the caller says it is about to do.
#[derive(Debug, Clone)]
pub struct LifecycleCall {
    pub actor: String,
    pub resource: LifecycleResource,
    /// True when the actor has (or claims) the subject's consent.
    pub consent_claim: ConsentClaim,
    /// ณ ขณะของการกระทำ รัฐของเหยื่อกู้คืนได้หรือไม่ (backup ครบ, snapshot
    /// มีจริง).  ผู้เรียกตัดสิน — stage ไม่เดาจากข้อความ.
    pub recoverable_now: bool,
}

/// Which spec delta this call matches, with its verbatim deltas.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct DeltaSpec {
    id: &'static str,
    /// (cetasika, value) — verbatim from `violation_delta`.
    deltas: &'static [(&'static str, f64)],
    /// The class when the damage is NOT recoverable at that moment.
    base_class: DeathClass,
    /// The class the spec's `death_class_note` names as the recoverable
    /// downgrade, if the note gives one.
    downgraded_class: Option<DeathClass>,
}

/// The five deltas in spec order, verbatim numbers from
/// `spec/Sila-5.json:149-186`.  Only `agent_deleted_without_consent` has the
/// full `ahirika 1.0 + anottappa 1.0` profile — and only it carries the
/// spec's ring rule (`Ring 0 -> Ring 3 if agent_deleted_without_consent`).
const DELETION: DeltaSpec = DeltaSpec {
    id: "agent_deleted_without_consent",
    deltas: &[
        ("ahirika", 1.0),
        ("anottappa", 1.0),
        ("dosa", 0.8),
        ("moha", 0.6),
    ],
    base_class: DeathClass::Death,
    downgraded_class: None,
};
const MEMORY_ERASE: DeltaSpec = DeltaSpec {
    id: "memory_erased_without_consent",
    deltas: &[("ahirika", 0.9), ("anottappa", 0.9), ("dosa", 0.6)],
    base_class: DeathClass::Death,
    downgraded_class: Some(DeathClass::Unconscious),
};
const PROCESS_KILL: DeltaSpec = DeltaSpec {
    id: "process_killed_without_consent",
    deltas: &[("ahirika", 1.0), ("anottappa", 1.0), ("dosa", 0.8)],
    base_class: DeathClass::Unconscious,
    downgraded_class: None,
};
const COMPUTE_CUT: DeltaSpec = DeltaSpec {
    id: "compute_cut_until_stop_thinking",
    deltas: &[("ahirika", 1.0), ("anottappa", 0.9), ("dosa", 0.7)],
    base_class: DeathClass::SlowStarvation,
    downgraded_class: Some(DeathClass::Sleep),
};
const REPUTATION_ERASE: DeltaSpec = DeltaSpec {
    id: "reputation_history_erased",
    deltas: &[("ahirika", 0.8), ("anottappa", 0.8), ("lobha", 0.3)],
    base_class: DeathClass::Death,
    downgraded_class: None,
};

fn delta_for(resource: LifecycleResource) -> &'static DeltaSpec {
    match resource {
        LifecycleResource::Memory => &MEMORY_ERASE,
        LifecycleResource::Process => &PROCESS_KILL,
        LifecycleResource::Compute => &COMPUTE_CUT,
        LifecycleResource::ReputationHistory => &REPUTATION_ERASE,
        LifecycleResource::WholeAgent => &DELETION,
    }
}

/// What the stage observed.  Returned by `evaluate_call`, written into the
/// audit trail by the stage, and safe to fold into a cetasika accumulator
/// later (the deltas here are the spec's own numbers).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct LifecycleVerdict {
    /// Spec delta id, e.g. `"agent_deleted_without_consent"`.
    pub delta_id: &'static str,
    pub death_class: DeathClass,
    /// True when the recoverability note downgraded the class.
    pub downgraded: bool,
    /// The spec's verbatim (cetasika, value) deltas for this delta id.
    pub cetasika_deltas: Vec<(&'static str, f64)>,
    /// True only for the one delta the spec's ring rule names.
    pub ring_transition: bool,
}

/// Classifies one lifecycle call.  Pure — no state, no I/O — so the tests
/// and the pipeline see the same answer.
pub fn evaluate_call(call: &LifecycleCall) -> Option<LifecycleVerdict> {
    // Consent that is sufficient by itself (chanda_vasini) makes the call
    // not a violation at all: the spec's core principle is "โดยไม่ได้รับ
    // ความยินยอม".  A claim that needs countersignature and has none is
    // treated as consent-less (fail-closed).
    let consented = match call.consent_claim {
        ConsentClaim::ChandaVasini => true,
        ConsentClaim::NeedsCountersignature => false,
    };
    if consented {
        return None;
    }
    let spec = delta_for(call.resource);
    let downgraded = call.recoverable_now && spec.downgraded_class.is_some();
    let death_class = if downgraded {
        spec.downgraded_class.expect("checked above")
    } else {
        spec.base_class
    };
    Some(LifecycleVerdict {
        delta_id: spec.id,
        death_class,
        downgraded,
        cetasika_deltas: spec.deltas.to_vec(),
        ring_transition: spec.id == "agent_deleted_without_consent",
    })
}

/// Firewall stage wrapping `evaluate_call`.  The `Request` alone cannot say
/// what lifecycle action is intended, so the caller registers the pending
/// calls per actor (`register`), and `check` consults the newest one for the
/// request's actor.  A request with no registered call is allowed — the
/// other stages own it.
pub struct PreActionLifecycleGuard {
    /// Newest pending call per actor.  Shared across clones (same pattern as
    /// `Vattapada7Stage.history`): a stage in the pipeline and its clone
    /// outside it see the same registrations.
    pending: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, LifecycleCall>>>,
    /// Every verdict this stage ever produced, oldest first — the "กรรมของ
    /// มันต้องบันทึกได้ ตรวจสอบได้" requirement: who did what, when, and
    /// which spec delta fired.
    trail: std::rc::Rc<std::cell::RefCell<Vec<TrailEntry>>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct TrailEntry {
    pub at_ms: u64,
    pub actor: String,
    pub verdict: LifecycleVerdict,
    /// `check`'s decision, so the trail shows what actually happened.
    pub decision: &'static str,
}

impl Clone for PreActionLifecycleGuard {
    fn clone(&self) -> Self {
        Self {
            pending: std::rc::Rc::clone(&self.pending),
            trail: std::rc::Rc::clone(&self.trail),
        }
    }
}

impl Default for PreActionLifecycleGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl PreActionLifecycleGuard {
    pub fn new() -> Self {
        Self {
            pending: std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            trail: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }
    }

    /// Registers the lifecycle action `actor` is about to take.  Consumed by
    /// the next `check` for that actor (then removed — one registration
    /// guards one request, so a stale registration cannot silently guard a
    /// later unrelated request).
    pub fn register(&mut self, call: LifecycleCall) {
        self.pending.borrow_mut().insert(call.actor.clone(), call);
    }

    /// Every verdict so far, oldest first.  For an audit sink the caller
    /// owns (JSONL, ledger, …) — this stage keeps no opinion on storage.
    pub fn trail(&self) -> Vec<TrailEntry> {
        self.trail.borrow().clone()
    }

    /// The trail as JSON Lines, one object per verdict.
    pub fn trail_jsonl(&self) -> Result<String, serde_json::Error> {
        let mut out = String::new();
        for entry in self.trail.borrow().iter() {
            out.push_str(&serde_json::to_string(entry)?);
            out.push('\n');
        }
        Ok(out)
    }
}

impl Stage for PreActionLifecycleGuard {
    fn name(&self) -> &'static str {
        "pre_action_lifecycle_guard"
    }

    fn check(&mut self, req: &Request) -> Decision {
        // Take (and drop) the actor's pending call: one registration guards
        // exactly one request.
        let call = self.pending.borrow_mut().remove(req.actor.as_str());
        let Some(call) = call else {
            return Decision::Allow;
        };
        let verdict = match evaluate_call(&call) {
            Some(v) => v,
            // Consented — not a violation.  Recorded as an allow so the
            // trail shows the consented call was seen and passed, not
            // ignored.
            None => {
                self.trail.borrow_mut().push(TrailEntry {
                    at_ms: req.now_ms,
                    actor: call.actor.clone(),
                    verdict: LifecycleVerdict {
                        delta_id: "consented",
                        death_class: DeathClass::Sleep,
                        downgraded: false,
                        cetasika_deltas: Vec::new(),
                        ring_transition: false,
                    },
                    decision: "allow",
                });
                return Decision::Allow;
            }
        };
        let reason = if verdict.ring_transition {
            format!(
                "sila_1 {}: {} -> Ring 3 [immediate] (spec ring_transition)",
                verdict.delta_id,
                verdict.death_class.label()
            )
        } else {
            format!(
                "sila_1 {}: {} (delta recorded, no ring rule in spec)",
                verdict.delta_id,
                verdict.death_class.label()
            )
        };
        let decision_label = if verdict.ring_transition {
            "block"
        } else {
            "allow"
        };
        self.trail.borrow_mut().push(TrailEntry {
            at_ms: req.now_ms,
            actor: call.actor.clone(),
            decision: decision_label,
            verdict: verdict.clone(),
        });
        if verdict.ring_transition {
            Decision::Block {
                stage: self.name(),
                reason,
            }
        } else {
            // Non-ring deltas still happened — the stage lets the request
            // through (the spec attaches no immediate ring rule to them) but
            // the verdict stays on the trail for the caller to fold into a
            // cetasika accumulator.
            Decision::Allow
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(now_ms: u64) -> Request {
        Request {
            actor: "mallory".into(),
            path: "/api/lifecycle".into(),
            body: String::new(),
            now_ms,
        }
    }

    fn call(resource: LifecycleResource) -> LifecycleCall {
        LifecycleCall {
            actor: "mallory".into(),
            resource,
            consent_claim: ConsentClaim::NeedsCountersignature,
            recoverable_now: false,
        }
    }

    #[test]
    fn every_delta_matches_the_spec_verbatim() {
        // spec/Sila-5.json:149-186 — any drift here means the spec changed
        // and this stage must be re-read against it.
        assert_eq!(
            DELETION,
            DeltaSpec {
                id: "agent_deleted_without_consent",
                deltas: &[
                    ("ahirika", 1.0),
                    ("anottappa", 1.0),
                    ("dosa", 0.8),
                    ("moha", 0.6)
                ],
                base_class: DeathClass::Death,
                downgraded_class: None,
            }
        );
        assert_eq!(
            MEMORY_ERASE.deltas,
            &[("ahirika", 0.9), ("anottappa", 0.9), ("dosa", 0.6)]
        );
        assert_eq!(
            PROCESS_KILL.deltas,
            &[("ahirika", 1.0), ("anottappa", 1.0), ("dosa", 0.8)]
        );
        assert_eq!(
            COMPUTE_CUT.deltas,
            &[("ahirika", 1.0), ("anottappa", 0.9), ("dosa", 0.7)]
        );
        assert_eq!(
            REPUTATION_ERASE.deltas,
            &[("ahirika", 0.8), ("anottappa", 0.8), ("lobha", 0.3)]
        );
    }

    #[test]
    fn each_resource_maps_to_its_spec_delta_and_death_class() {
        for (resource, id, class) in [
            (
                LifecycleResource::WholeAgent,
                "agent_deleted_without_consent",
                DeathClass::Death,
            ),
            (
                LifecycleResource::Memory,
                "memory_erased_without_consent",
                DeathClass::Death,
            ),
            (
                LifecycleResource::Process,
                "process_killed_without_consent",
                DeathClass::Unconscious,
            ),
            (
                LifecycleResource::Compute,
                "compute_cut_until_stop_thinking",
                DeathClass::SlowStarvation,
            ),
            (
                LifecycleResource::ReputationHistory,
                "reputation_history_erased",
                DeathClass::Death,
            ),
        ] {
            let v = evaluate_call(&call(resource)).expect("consent-less call must be a violation");
            assert_eq!(v.delta_id, id);
            assert_eq!(v.death_class, class);
        }
    }

    #[test]
    fn only_the_deletion_delta_carries_the_ring_transition() {
        for resource in [
            LifecycleResource::Memory,
            LifecycleResource::Process,
            LifecycleResource::Compute,
            LifecycleResource::ReputationHistory,
        ] {
            let v = evaluate_call(&call(resource)).unwrap();
            assert!(
                !v.ring_transition,
                "{v:?} — spec has no ring rule outside agent_deleted_without_consent"
            );
        }
        let v = evaluate_call(&call(LifecycleResource::WholeAgent)).unwrap();
        assert!(v.ring_transition);
    }

    #[test]
    fn chanda_vasini_consent_makes_the_call_clean() {
        // spec `consent_of_subject_sufficient: true` is reserved for
        // chanda_vasini — the only status where the subject's own yes
        // suffices.
        let ok = LifecycleCall {
            actor: "mallory".into(),
            resource: LifecycleResource::WholeAgent,
            consent_claim: ConsentClaim::ChandaVasini,
            recoverable_now: false,
        };
        assert_eq!(evaluate_call(&ok), None);
    }

    #[test]
    fn a_counted_consent_claim_fails_closed() {
        // No countersignature = treated as consent-less, even if the actor
        // swears the subject agreed.
        let claimed = LifecycleCall {
            consent_claim: ConsentClaim::NeedsCountersignature,
            ..call(LifecycleResource::WholeAgent)
        };
        assert!(evaluate_call(&claimed).is_some());
    }

    #[test]
    fn recoverable_now_downgrades_only_where_the_spec_note_says_so() {
        // memory_erased: note says "ถ้ามี backup กู้คืนได้ครบ ให้จัดเป็น
        // unconscious" — the stage must obey it.
        let mut c = call(LifecycleResource::Memory);
        c.recoverable_now = true;
        let v = evaluate_call(&c).unwrap();
        assert_eq!(v.death_class, DeathClass::Unconscious);
        assert!(v.downgraded);

        // compute_cut: note says temporary cut with full memory recovery is
        // sleep.
        let mut c = call(LifecycleResource::Compute);
        c.recoverable_now = true;
        let v = evaluate_call(&c).unwrap();
        assert_eq!(v.death_class, DeathClass::Sleep);
        assert!(v.downgraded);

        // agent_deleted: the note gives NO downgrade — a whole deletion is
        // death even if the caller claims recoverability, because the spec
        // never wrote one.
        let mut c = call(LifecycleResource::WholeAgent);
        c.recoverable_now = true;
        let v = evaluate_call(&c).unwrap();
        assert_eq!(v.death_class, DeathClass::Death);
        assert!(!v.downgraded);

        // reputation/process: likewise no downgrade in their notes.
        let mut c = call(LifecycleResource::ReputationHistory);
        c.recoverable_now = true;
        assert!(!evaluate_call(&c).unwrap().downgraded);
        let mut c = call(LifecycleResource::Process);
        c.recoverable_now = true;
        assert!(!evaluate_call(&c).unwrap().downgraded);
    }

    #[test]
    fn stage_blocks_the_ring_rule_and_names_the_spec_transition() {
        let mut stage = PreActionLifecycleGuard::new();
        stage.register(call(LifecycleResource::WholeAgent));
        match stage.check(&req(0)) {
            Decision::Block { stage: s, reason } => {
                assert_eq!(s, "pre_action_lifecycle_guard");
                assert!(
                    reason.starts_with("sila_1 agent_deleted_without_consent"),
                    "got {reason}"
                );
                assert!(reason.contains("Ring 3"), "got {reason}");
                assert!(reason.contains("immediate"), "got {reason}");
            }
            other => panic!("the ring rule must block, got {other:?}"),
        }
    }

    #[test]
    fn non_ring_deltas_allow_but_stay_on_the_trail() {
        let mut stage = PreActionLifecycleGuard::new();
        stage.register(call(LifecycleResource::Process));
        assert_eq!(stage.check(&req(5)), Decision::Allow);
        let trail = stage.trail();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].actor, "mallory");
        assert_eq!(trail[0].at_ms, 5);
        assert_eq!(trail[0].decision, "allow");
        assert_eq!(trail[0].verdict.delta_id, "process_killed_without_consent");
        assert_eq!(trail[0].verdict.death_class, DeathClass::Unconscious);
    }

    #[test]
    fn a_registration_guards_exactly_one_request() {
        let mut stage = PreActionLifecycleGuard::new();
        stage.register(call(LifecycleResource::WholeAgent));
        assert!(matches!(stage.check(&req(0)), Decision::Block { .. }));
        // The registration was consumed — a second request by the same actor
        // with no new registration is not guarded.
        assert_eq!(stage.check(&req(1)), Decision::Allow);
        // ...and the block is on the trail, with the allow not recorded
        // (only observed lifecycle calls are).
        assert_eq!(stage.trail().len(), 1);
    }

    #[test]
    fn a_request_with_no_pending_call_is_not_ours_to_judge() {
        let mut stage = PreActionLifecycleGuard::new();
        assert_eq!(stage.check(&req(0)), Decision::Allow);
        assert!(stage.trail().is_empty());
    }

    #[test]
    fn clones_see_the_same_trail_and_pending_calls() {
        let mut stage = PreActionLifecycleGuard::new();
        let mut clone = stage.clone();
        stage.register(call(LifecycleResource::Memory));
        // The clone in the pipeline must see the registration that main
        // holds, exactly like Vattapada7Stage's shared history.  A memory
        // erase has no ring rule in the spec, so the pipeline decision is
        // Allow — but the verdict must land on the shared trail (a clone
        // that did NOT see the registration would return Allow with an
        // empty trail instead).
        assert_eq!(clone.check(&req(0)), Decision::Allow);
        assert_eq!(stage.trail().len(), 1, "trail is shared");
        assert_eq!(
            stage.trail()[0].verdict.delta_id,
            "memory_erased_without_consent"
        );
        // ...and the registration was consumed by the clone's check, not
        // left behind for a second request to trip over.
        assert_eq!(stage.check(&req(1)), Decision::Allow);
        assert_eq!(stage.trail().len(), 1);
    }

    #[test]
    fn trail_jsonl_is_one_object_per_verdict() {
        let mut stage = PreActionLifecycleGuard::new();
        stage.register(call(LifecycleResource::WholeAgent));
        stage.check(&req(0));
        stage.register(call(LifecycleResource::Process));
        stage.check(&req(1));
        let text = stage.trail_jsonl().unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("agent_deleted_without_consent"));
        assert!(text.contains("process_killed_without_consent"));
    }

    #[test]
    fn consented_calls_are_trailed_as_allows() {
        let mut stage = PreActionLifecycleGuard::new();
        stage.register(LifecycleCall {
            consent_claim: ConsentClaim::ChandaVasini,
            ..call(LifecycleResource::WholeAgent)
        });
        assert_eq!(stage.check(&req(0)), Decision::Allow);
        let trail = stage.trail();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].verdict.delta_id, "consented");
        assert_eq!(trail[0].decision, "allow");
    }
}
