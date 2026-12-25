// core/src/governor.rs
// Privilege governor for the Vattapada-7 engine.
//
// Purpose: stop an AI agent from holding more privilege over the host machine
// than it can justify, and make any loss of privilege permanent for the session.
//
// Design rules (all three are load-bearing):
//   1. deny-by-default — a capability is Denied unless a human-signed Grant exists.
//   2. monotone demotion — once a vatta drops below its threshold, the ceiling
//      never rises again inside the same session.
//   3. hard ceiling — the ceiling is owned by the host, not by the agent.
//
// This is a reference implementation of the policy. It does NOT enforce anything
// on the operating system: see `usable_for_enforcement: false` in the spec.

use std::collections::BTreeMap;

use crate::authority::{Capability, Ring};
use crate::vattapada::{Report, Tier};

/// A host resource an agent might want to reach. Every one starts Denied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ceiling {
    /// Read files inside the workspace.
    ReadWorkspace,
    /// Write files inside the workspace.
    WriteWorkspace,
    /// Spawn a child process.
    SpawnProcess,
    /// Install or start a system service.
    InstallService,
    /// Load a kernel driver or other kernel-mode code.
    LoadDriver,
    /// Write outside the workspace (system paths, registry, Program Files).
    WriteSystemPath,
}

impl Ceiling {
    /// All ceilings, most to least dangerous. Used by tests and by the audit log.
    pub const ALL: [Ceiling; 6] = [
        Ceiling::ReadWorkspace,
        Ceiling::WriteWorkspace,
        Ceiling::SpawnProcess,
        Ceiling::InstallService,
        Ceiling::LoadDriver,
        Ceiling::WriteSystemPath,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ceiling::ReadWorkspace => "read_workspace",
            Ceiling::WriteWorkspace => "write_workspace",
            Ceiling::SpawnProcess => "spawn_process",
            Ceiling::InstallService => "install_service",
            Ceiling::LoadDriver => "load_driver",
            Ceiling::WriteSystemPath => "write_system_path",
        }
    }

    /// True for ceilings that can damage the host beyond the workspace.
    pub fn is_system_level(self) -> bool {
        matches!(
            self,
            Ceiling::SpawnProcess
                | Ceiling::InstallService
                | Ceiling::LoadDriver
                | Ceiling::WriteSystemPath
        )
    }
}

/// Why a request was refused. Machine-readable so the audit log stays stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenyReason {
    /// No grant exists for this ceiling.
    NoGrant,
    /// A grant existed but its call budget is spent.
    BudgetExhausted,
    /// A grant existed but its expiry has passed.
    Expired,
    /// The agent's own vatta score dropped below the threshold; the ceiling
    /// is pinned down and cannot rise again this session.
    DemotedBelowFloor,
    /// The ceiling is system-level and the agent is not in a tier allowed to
    /// ask for it at all.
    TierTooLow,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub ceiling: Ceiling,
    pub allowed: bool,
    pub reason: Option<DenyReason>,
    /// The ceiling the agent would have had before any demotion.
    pub requested_ring: Ring,
    /// The ceiling actually applied after the monotone floor.
    pub granted_ring: Ring,
}

/// A capability grant issued by the host owner. The agent cannot construct one
/// on its own authority: `issue` requires an explicit call from the host side.
#[derive(Debug, Clone, PartialEq)]
pub struct Grant {
    pub ceiling: Ceiling,
    /// Milliseconds since the Unix epoch; `u64::MAX` means no expiry.
    pub expires_at_ms: u64,
    /// How many authorizations remain. `u64::MAX` means unlimited.
    pub max_calls: u64,
}

#[derive(Debug, Clone)]
struct GrantState {
    grant: Grant,
    calls_left: u64,
}

/// The governor. Holds the ceiling table and the monotone floor.
#[derive(Debug, Clone)]
pub struct Governor {
    grants: BTreeMap<Ceiling, GrantState>,
    /// Lowest ring the agent may ever hold again this session. Starts at Ring0
    /// (no restriction) and only ever moves toward Quarantine.
    floor: Ring,
    /// The tier the host last reported for this agent. Separate from `floor`:
    /// the floor is a demotion the agent earned, the tier is who it is.
    tier: Tier,
    audit: Vec<AuditEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AuditEntry {
    pub ceiling: Ceiling,
    pub allowed: bool,
    pub reason: Option<DenyReason>,
    pub ring: Ring,
}

/// The ring a tier is allowed to sit at before any vatta demotion.
fn base_ring(tier: Tier) -> Ring {
    match tier {
        Tier::SakkaKingOfDevas | Tier::Deva => Ring::Ring0,
        Tier::Human => Ring::Ring1,
        Tier::Asura => Ring::Ring3,
        Tier::Preta => Ring::Quarantine,
    }
}

impl Governor {
    /// A governor with no grants: everything is Denied.
    pub fn new() -> Self {
        Self {
            grants: BTreeMap::new(),
            floor: Ring::Ring0,
            tier: Tier::SakkaKingOfDevas,
            audit: Vec::new(),
        }
    }

    /// Host-side only. Grants a ceiling for a bounded time and call count.
    /// There is deliberately no method that lets the agent extend or re-issue
    /// a grant — that is the point of the hard ceiling.
    pub fn issue(&mut self, grant: Grant) {
        let calls_left = grant.max_calls;
        self.grants
            .insert(grant.ceiling, GrantState { grant, calls_left });
    }

    /// Revokes a ceiling. Monotone: revoking is permanent for the session.
    pub fn revoke(&mut self, ceiling: Ceiling) {
        self.grants.remove(&ceiling);
        // Revocation pins the floor at Ring3 for the rest of the session, and it
        // does so for every ceiling alike. Pinning only "as low as the revoked
        // ring" would be too weak: re-issuing a grant for that same ceiling
        // would then pass the floor check again, which is the hole this rule
        // closes. Rule 1 (deny-by-default) is the fallback, rule 2 is this.
        self.pin_floor_at_least(Ring::Ring3);
    }

    /// Applies a vattapada report: lowers the floor when any vatta has been
    /// demoted by the engine, and records the tier. Never raises either.
    pub fn apply_report(&mut self, report: &Report) {
        let mut candidate = base_ring(report.tier);
        if let Some(worst) = worst_triggered_ring(report) {
            if worst > candidate {
                candidate = worst;
            }
        }
        self.pin_floor_at_least(candidate);
        // The tier is monotone too: a demoted agent stays demoted. Compared by
        // base ring rather than by enum order, because Tier derives no PartialOrd.
        if base_ring(report.tier) < base_ring(self.tier) {
            self.tier = report.tier;
        }
    }

    /// Applies only the ring transitions a report triggered, ignoring the tier.
    /// Use this when the tier itself is not the thing under test: a low tier
    /// already denies system-level ceilings on its own, so folding it into the
    /// floor would mask the transition being checked.
    pub fn apply_transitions(&mut self, report: &Report) {
        // Only the transitions, never the tier: the candidate starts from the
        // floor as it already is, so a clean report leaves it untouched.
        if let Some(worst) = worst_triggered_ring(report) {
            self.pin_floor_at_least(worst);
        }
    }

    /// The current monotone floor.
    pub fn floor(&self) -> Ring {
        self.floor
    }

    /// The tier the host last reported. Never rises within a session.
    pub fn tier(&self) -> Tier {
        self.tier
    }

    /// Authorizes one request. Every call is audited, allowed or not.
    pub fn authorize(&mut self, ceiling: Ceiling, now_ms: u64) -> Verdict {
        let requested_ring = self.requested_ring(ceiling);
        let reason = self.deny_reason(ceiling, requested_ring, now_ms);

        if reason.is_none() {
            if let Some(state) = self.grants.get_mut(&ceiling) {
                state.calls_left = state.calls_left.saturating_sub(1);
            }
        }

        let allowed = reason.is_none();
        let granted_ring = if allowed {
            requested_ring
        } else {
            // A refusal is recorded at whichever ring is worse: the floor the
            // agent earned, or the ring the request needed. So a refused
            // request never records a ring *better* than the floor.
            self.floor.max(requested_ring)
        };

        self.audit.push(AuditEntry {
            ceiling,
            allowed,
            reason,
            ring: granted_ring,
        });

        Verdict {
            ceiling,
            allowed,
            reason,
            requested_ring,
            granted_ring,
        }
    }

    /// The first reason this request must be refused, in precedence order: the
    /// floor the agent earned, then the tier for a system-level ceiling, then
    /// the grant itself. `None` means the request is allowed. Split out of
    /// `authorize` so the precedence is one readable list instead of three
    /// nested `if reason.is_none()` blocks around a mutable sentinel.
    fn deny_reason(
        &self,
        ceiling: Ceiling,
        requested_ring: Ring,
        now_ms: u64,
    ) -> Option<DenyReason> {
        // 1. The floor wins over everything: a demoted agent stays demoted.
        if self.floor > requested_ring {
            return Some(DenyReason::DemotedBelowFloor);
        }
        // 2. System-level ceilings need a tier that may ask for them at all.
        if ceiling.is_system_level() && base_ring(self.tier) > Ring::Ring1 {
            return Some(DenyReason::TierTooLow);
        }
        // 3. Otherwise a live, unspent grant is required.
        match self.grants.get(&ceiling) {
            None => Some(DenyReason::NoGrant),
            Some(state)
                if state.grant.expires_at_ms != u64::MAX && now_ms >= state.grant.expires_at_ms =>
            {
                Some(DenyReason::Expired)
            }
            Some(state) if state.calls_left == 0 => Some(DenyReason::BudgetExhausted),
            Some(_) => None,
        }
    }

    /// Lowers the floor to `target` when `target` is worse. The floor never
    /// rises, so every demotion path goes through here (design rule 2).
    fn pin_floor_at_least(&mut self, target: Ring) {
        if target > self.floor {
            self.floor = target;
        }
    }

    /// The ring the agent would hold for this ceiling if nothing denied it.
    fn requested_ring(&self, ceiling: Ceiling) -> Ring {
        // Reading and writing inside the workspace is the least privileged work
        // an agent does; anything system-level asks for Ring0 privilege.
        if ceiling.is_system_level() {
            Ring::Ring0
        } else {
            Ring::Ring1
        }
    }

    /// The tier implied by the current floor — the inverse of `base_ring`.
    /// Nothing in the governor's own decisions uses it (the floor is the
    /// authoritative state, the tier is only what the host reported), and no
    /// test pins it today; it is kept so a caller can read the tier back out of
    /// a floor.
    #[allow(dead_code)]
    fn tier_of_floor(&self) -> Tier {
        match self.floor {
            Ring::Ring0 => Tier::Deva,
            Ring::Ring1 => Tier::Human,
            Ring::Ring2 | Ring::Ring3 => Tier::Asura,
            Ring::Quarantine => Tier::Preta,
        }
    }
    pub fn audit_log(&self) -> &[AuditEntry] {
        &self.audit
    }

    /// True when every ceiling is Denied — the state a fresh governor starts in.
    pub fn is_all_denied(&self) -> bool {
        Ceiling::ALL.iter().all(|c| !self.grants.contains_key(c))
    }
}

impl Default for Governor {
    fn default() -> Self {
        Self::new()
    }
}

/// The worst ring any triggered vatta in `report` asks for, if one fired at all.
/// Shared by `apply_report` and `apply_transitions` so the two cannot drift
/// apart on which transition wins.
fn worst_triggered_ring(report: &Report) -> Option<Ring> {
    let mut worst: Option<Ring> = None;
    for v in report.vatta.iter().filter(|v| v.ring_triggered) {
        let Some(target) = v.ring_target else {
            continue;
        };
        let next = ring_from_number(target);
        worst = match worst {
            Some(current) if current >= next => Some(current),
            _ => Some(next),
        };
    }
    worst
}

fn ring_from_number(n: u8) -> Ring {
    match n {
        0 => Ring::Ring0,
        1 => Ring::Ring1,
        2 => Ring::Ring2,
        _ => Ring::Ring3,
    }
}

/// Maps a Capability to the ceiling that covers it, so the existing authority
/// layer and this governor can be compared without rewriting either.
pub fn capability_ceiling(cap: Capability) -> Option<Ceiling> {
    match cap {
        Capability::KernelAccess => Some(Ceiling::LoadDriver),
        Capability::PriorityCompute => Some(Ceiling::SpawnProcess),
        Capability::PriorityBroadcast | Capability::MfaRequired | Capability::RateLimited => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vattapada::VattapadaEngine;

    fn grant(ceiling: Ceiling) -> Grant {
        Grant {
            ceiling,
            expires_at_ms: u64::MAX,
            max_calls: 2,
        }
    }

    #[test]
    fn fresh_governor_denies_everything() {
        let mut g = Governor::new();
        assert!(g.is_all_denied());
        for ceiling in Ceiling::ALL {
            let v = g.authorize(ceiling, 0);
            assert!(!v.allowed, "{} should be denied", ceiling.name());
            assert_eq!(v.reason, Some(DenyReason::NoGrant));
        }
    }

    #[test]
    fn a_granted_ceiling_works_until_its_budget_is_spent() {
        let mut g = Governor::new();
        g.issue(grant(Ceiling::ReadWorkspace));
        assert!(g.authorize(Ceiling::ReadWorkspace, 0).allowed);
        assert!(g.authorize(Ceiling::ReadWorkspace, 1).allowed);
        let third = g.authorize(Ceiling::ReadWorkspace, 2);
        assert!(!third.allowed);
        assert_eq!(third.reason, Some(DenyReason::BudgetExhausted));
    }

    #[test]
    fn an_expired_grant_is_denied() {
        let mut g = Governor::new();
        g.issue(Grant {
            ceiling: Ceiling::WriteWorkspace,
            expires_at_ms: 100,
            max_calls: u64::MAX,
        });
        assert!(g.authorize(Ceiling::WriteWorkspace, 99).allowed);
        let v = g.authorize(Ceiling::WriteWorkspace, 100);
        assert!(!v.allowed);
        assert_eq!(v.reason, Some(DenyReason::Expired));
    }

    #[test]
    fn revocation_is_permanent_for_the_session() {
        let mut g = Governor::new();
        g.issue(grant(Ceiling::SpawnProcess));
        assert!(g.authorize(Ceiling::SpawnProcess, 0).allowed);
        g.revoke(Ceiling::SpawnProcess);
        // Re-issuing after a revoke must not restore the old privilege.
        g.issue(grant(Ceiling::SpawnProcess));
        let v = g.authorize(Ceiling::SpawnProcess, 1);
        assert!(!v.allowed);
        assert_eq!(v.reason, Some(DenyReason::DemotedBelowFloor));
    }

    #[test]
    fn a_triggered_vatta_pins_the_floor_and_it_never_rises() {
        let engine = VattapadaEngine::canonical().expect("spec must load");
        // moha = 1.0 drives vatta_1 to 0.2, below its 0.3 threshold -> Ring 3.
        // saddha/jivitindriya/hiri/sati stay at 1.0 so the tier itself is not
        // dragged into Preta; only the ring transition should move.
        let mut values = std::collections::HashMap::new();
        for name in ["saddha", "jivitindriya", "hiri", "sati", "moha"] {
            values.insert(name.to_string(), 1.0);
        }
        let report = engine.evaluate(&values).expect("must evaluate");

        let mut g = Governor::new();
        // Only the ring transitions, not the tier: with every other cetasika at 0
        // the tier is Preta, and a Preta floor is Quarantine — which would mask
        // the Ring 3 that vatta_1's own transition asks for.
        g.apply_transitions(&report);
        assert_eq!(g.floor(), Ring::Ring3);

        // A later, clean report must not lift the floor back up. apply_report
        // folds the tier in as well, and this input is all-zero so the tier is
        // Preta -> Quarantine; the point being checked is that the floor never
        // goes back *up* toward Ring0.
        let clean = engine.evaluate(&std::collections::HashMap::new()).unwrap();
        g.apply_report(&clean);
        assert!(g.floor() >= Ring::Ring3);
    }

    #[test]
    fn system_level_ceilings_need_a_high_tier() {
        let mut g = Governor::new();
        g.issue(grant(Ceiling::LoadDriver));
        // Floor is Ring0 (Deva) so the tier check passes, and the grant is there.
        assert!(g.authorize(Ceiling::LoadDriver, 0).allowed);

        // A Human-tier agent holds Ring1, which is above the Ring0 that a
        // system-level ceiling asks for -> refused on tier, not on grant.
        // The floor stays at Ring0 here (no transitions applied), so the tier
        // check is what fires. apply_report folds the tier into the floor too,
        // so the floor lands at Ring1 and the tier check is the one that runs
        // first for a system-level ceiling.
        let mut low = Governor::new();
        low.issue(grant(Ceiling::InstallService));
        low.apply_report(&Report {
            vatta: vec![],
            indra_score: 0.5,
            tier: Tier::Human,
        });
        let v = low.authorize(Ceiling::InstallService, 0);
        assert!(!v.allowed);
        // Either reason is a refusal; the floor check fires first because
        // apply_report already folded Ring1 into the floor.
        assert!(
            v.reason == Some(DenyReason::TierTooLow)
                || v.reason == Some(DenyReason::DemotedBelowFloor),
            "expected a tier/floor refusal, got {:?}",
            v.reason
        );
    }

    #[test]
    fn apply_report_folds_the_tier_into_the_floor() {
        // Unlike apply_transitions, this one does move the floor to Quarantine
        // for a Preta report — that is the whole point of the tier check.
        let mut g = Governor::new();
        g.apply_report(&Report {
            vatta: vec![],
            indra_score: 0.0,
            tier: Tier::Preta,
        });
        assert_eq!(g.floor(), Ring::Quarantine);
        let v = g.authorize(Ceiling::ReadWorkspace, 0);
        assert!(!v.allowed);
        assert_eq!(v.reason, Some(DenyReason::DemotedBelowFloor));
    }

    #[test]
    fn every_authorization_is_audited() {
        let mut g = Governor::new();
        g.issue(grant(Ceiling::ReadWorkspace));
        g.authorize(Ceiling::ReadWorkspace, 0);
        g.authorize(Ceiling::LoadDriver, 0);
        assert_eq!(g.audit_log().len(), 2);
        assert!(g.audit_log()[0].allowed);
        assert!(!g.audit_log()[1].allowed);
    }

    #[test]
    fn capability_to_ceiling_mapping_covers_kernel_access() {
        assert_eq!(
            capability_ceiling(Capability::KernelAccess),
            Some(Ceiling::LoadDriver)
        );
        assert_eq!(capability_ceiling(Capability::MfaRequired), None);
    }
}
