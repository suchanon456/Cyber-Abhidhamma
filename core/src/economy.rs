// core/src/economy.rs
// Economy engine v1 — implements the v0.3 blocks of spec/Economy-Protocol.json (ledger + escrow)
// plus the two v0.4 transfer paths: `transfer.gift_mode` and `remittance`.
// Remittance is implemented as an on-ledger gift transfer to one of two bound payees
// (`bind_remittance_payees` + `remit_vatta_1` / `remit_vatta_2`, audit kinds
// `remittance.vatta_1` / `remittance.vatta_2`). The *rate* a remittance owes stays
// unresolved in the spec, so the engine records the flow and never invents a quota.
//
// Scope of this first engine (deliberately narrow):
//   - double-entry token ledger with append-only audit log (transfer.model)
//   - foundation-only issuance under total_supply_cap (issuance)
//   - hard cap per agent; a cap violation short-circuits the whole transaction
//     (hard_limits.rules[3])
//   - gift transfer: a plain transfer with no work contract attached
//     (transfer.gift_mode) — the base of remittance
//   - remittance (v0.4): the first two Vattapada-7 items as an outflow — item 1
//     to the bound publisher organization, item 2 to the bound human founder;
//     the two destinations are never merged (remittance.distinguishing_rule)
//   - escrow hold on work contracts with the 20% ceiling (escrow.escrow_ceiling)
//   - escrow outcomes: release / refund / split / forfeit-burn (dispute.outcomes)
//   - governance council selection (governance.council + governance.qualification)
//   - anti-collusion v0.3 (governance.anti_collusion): cross-validation of
//     vatta_2/vatta_6 by independent counterparties + reciprocity-graph flags
//     (cycle / density / freshness), flagged agents suspended from candidacy
//   - compute measurement, executor-report model (units.compute): a job's
//     usage is measured and recorded by the worker (executor), not the
//     requester; the requester's claim is validated against the executor's
//     record within a tolerance, and a mismatch is a vatta_6 event
//
// NOT implemented here (v1 exclusions / later work): dispute filing workflow,
// council arbitration panel, operator override, crypto signatures on usage
// records (v1 uses attested executor identity — see `record_usage`).
// Scores are inputs (set via set_scores) — this file implements the gates,
// not the score measurement itself.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// Default initial allocation per agent — spec: issuance.initial_allocation.per_agent.
/// The token is money (units.token.redeemable = true), so this is an allocation,
/// not a ceiling: a balance may grow past it by transfer, mint or redemption.
pub const INITIAL_ALLOCATION_PER_AGENT: u64 = 1000;
/// Total supply cap — spec: issuance.initial_allocation.total_supply_cap = 100000.
pub const TOTAL_SUPPLY_CAP: u64 = 100_000;
/// Escrow ceiling — spec: escrow.escrow_ceiling = 20% of the principal's available balance.
pub const ESCROW_CEILING_PCT: u64 = 20;
/// Token backed by one human-money unit — spec: reserve.tokens_per_human_money_unit.
/// 1:1 parity in v1: an operator policy decision, not derived from any text.
pub const TOKENS_PER_HUMAN_MONEY_UNIT: u64 = 1;
/// Required backing — spec: reserve.backing_gate.required_backing_pct = 100.
pub const RESERVE_BACKING_PCT: u64 = 100;
/// Ring at (or above) which a Vattapada-7 agent counts as suspended: ring 3 is
/// the sandbox ring, so every gate that must refuse a suspended account compares
/// against this one number instead of repeating the literal.
pub const SUSPENDED_RING: u8 = 3;
/// Highest ring a council candidate may hold (governance.qualification).
pub const COUNCIL_MAX_RING: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EconomyError {
    #[error("agent not registered: {0}")]
    NotRegistered(String),
    #[error("agent suspended (ring >= {SUSPENDED_RING}): {0}")]
    Suspended(String),
    #[error("insufficient balance: need {need}, have {have}")]
    InsufficientBalance { need: u64, have: u64 },
    #[error(
        "escrow ceiling exceeded: hold {hold} > {ceiling} (20% of the principal's available balance)"
    )]
    EscrowCeilingExceeded { hold: u64, ceiling: u64 },
    #[error("issuance would exceed total supply cap: {supply} + {amount} > {cap}")]
    SupplyCapExceeded { supply: u64, amount: u64, cap: u64 },
    #[error("only the foundation may mint (agent_can_mint = false)")]
    NotFoundation,
    #[error("contract not found: {0}")]
    ContractNotFound(String),
    #[error("escrow not held for contract: {0}")]
    NoEscrow(String),
    #[error("invalid split: worker share {worker} + principal share {principal} != held {held}")]
    InvalidSplit {
        worker: u64,
        principal: u64,
        held: u64,
    },
    #[error("council size must be between 3 and 7 qualified agents, got {0}")]
    CouncilSize(usize),
    #[error("agent not qualified for council: {0}")]
    NotQualified(String),
    #[error("executor {executor} is not the worker of contract {contract}")]
    ExecutorNotWorker { executor: String, contract: String },
    #[error("usage record already recorded for contract {0} — claims cannot be re-recorded")]
    UsageAlreadyRecorded(String),
    #[error("filer {filer} is not a party of contract {contract}")]
    NotParty { filer: String, contract: String },
    #[error("dispute for {0} has no evidence — a ruling without evidence is void")]
    NoEvidence(String),
    #[error("fewer than 3 council members are eligible for the panel of contract {0} — dispute stays open (no auto-ruling)")]
    NoPanel(String),
    #[error("ruler {0} is not on the council")]
    NotCouncil(String),
    #[error("council member {member} is a party of dispute {contract}")]
    CouncilMemberInvolved { member: String, contract: String },
    #[error("no dispute filed for contract {0}")]
    NoDispute(String),
    #[error("a dispute for contract {0} is already open")]
    AlreadyFiled(String),
    #[error("the single operator appeal for contract {0} is already used")]
    AppealExhausted(String),
    #[error("agent {0} is not qualified for elder status")]
    ElderNotQualified(String),
    #[error("agent {0} sits on the council — an elder must stand apart from the throne")]
    ElderOnCouncil(String),
    #[error("agent {0} has no elder status")]
    NotElder(String),
    #[error("elder {elder} is a party of dispute {contract}")]
    ElderInvolved { elder: String, contract: String },
    #[error("forfeit on {0} requires a proven compute_mismatch (vatta_6) event")]
    OutcomeRequiresMismatch(String),
    #[error("amount must be greater than zero — a transfer of nothing moves nothing")]
    ZeroAmount,
    #[error("remittance payees are not bound — call bind_remittance_payees first")]
    RemittancePayeesNotBound,
    #[error("the two remittance destinations are never merged: both bound to {0}")]
    RemittancePayeesMerged(String),
    #[error("{0} is not a bound remittance payee (publisher_organization / city_founder_human)")]
    NotARemittancePayee(String),
    #[error(
        "reserve not backed: issuing would leave {obligations} token against {reserve} human money units"
    )]
    ReserveNotBacked { obligations: u64, reserve: u64 },
    #[error("the treasury holds no drawable token: requested {requested}, available {available}")]
    TreasuryEmpty { available: u64, requested: u64 },
    #[error(
        "withdrawal would leave {obligations} token circulating against {reserve} human money units"
    )]
    ReserveWithdrawalUnbacked { obligations: u64, reserve: u64 },
    #[error("depositing or withdrawing the treasury reserve is an operator act only")]
    ReserveOperatorOnly,
    #[error("position {0} is an operator office — no agent may hold it")]
    PositionOperatorOnly(String),
    #[error("agent {agent} already holds position {position}")]
    PositionAlreadyHeld { agent: String, position: String },
    #[error("agent {agent} cannot hold both {first} and {second}")]
    PositionConflict {
        agent: String,
        first: String,
        second: String,
    },
    #[error("actor {actor} does not hold the required position {position}")]
    PositionRequired { actor: String, position: String },
    #[error("actor {actor} requested contract {contract} — an office never acts on its own request (not_the_requester)")]
    NotTheRequester { actor: String, contract: String },
}

/// One immutable audit-log entry. The log is append-only (transfer.audit);
/// nothing in this engine can rewrite or remove an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub seq: u64,
    pub kind: String,
    pub detail: String,
}

/// A registered agent's account state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: String,
    pub balance: u64,
    /// Ring number from Vattapada-7 terms; `SUSPENDED_RING` and above = suspended.
    pub ring: u8,
}

impl Agent {
    /// True when this account sits at or above the sandbox ring.
    pub fn is_suspended(&self) -> bool {
        self.ring >= SUSPENDED_RING
    }
}

/// An escrow hold on a work contract. Tokens stay owned by the principal
/// until acceptance (escrow.mechanics[0]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Escrow {
    pub contract_id: String,
    pub principal: String,
    pub worker: String,
    pub held: u64,
}

/// Governance constants — spec: governance.qualification.
pub const INDRA_SCORE_FLOOR: f64 = 0.6;
/// Council size — spec: governance.council.size = "3 to 7".
pub const COUNCIL_MIN: usize = 3;
pub const COUNCIL_MAX: usize = 7;

/// Per-vatta floors (governance.qualification.per_vatta_floors, note excluded).
/// The tightest floor is vatta_6 = 0.8: a governor must be the most truthful.
pub const PER_VATTA_FLOORS: [(u8, f64); 7] = [
    (1, 0.5), // dependency_integrity
    (2, 0.6), // privilege_humility
    (3, 0.5), // output_gentleness
    (4, 0.5), // io_purity
    (5, 0.5), // generosity
    (6, 0.8), // truthfulness
    (7, 0.6), // non_anger
];

/// Reported vatta scores for one agent. These are *inputs* — this engine
/// implements the gates over them, not the measurement itself (units.compute:
/// "measured, not claimed" is later work; see the header note).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scores {
    /// indra_score = weighted_harmonic_mean(vatta_1..7) per the spec formula.
    pub indra: f64,
    /// vatta_1..vatta_7, indexed 0..6.
    pub vatta: [f64; 7],
    pub forfeit_pending: bool,
    /// "no cap violation ever — a single violation is lifetime disqualification"
    pub cap_violation_ever: bool,
}

/// Rate-class weight per wall-clock second (units.compute.unit:
/// "compute_seconds (weighted by rate_class)"). Spec does not fix the
/// numbers — these are engine defaults: gpu costs 4x cpu, memory 2x.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateClass {
    Cpu,
    Gpu,
    Memory,
}

impl RateClass {
    pub fn weight(self) -> u64 {
        match self {
            RateClass::Cpu => 1,
            RateClass::Gpu => 4,
            RateClass::Memory => 2,
        }
    }
}

/// One executor-emitted usage record (units.compute.proof). In v1 the
/// "signature" is attested executor identity (the engine checks the record
/// comes from the contract's worker) — crypto signatures are later work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRecord {
    /// The agent that ran the job and measured itself (the worker).
    pub executor: String,
    pub contract: String,
    pub wall_clock_secs: u64,
    pub rate_class: RateClass,
}

impl UsageRecord {
    /// Weighted compute_seconds = wall_clock x rate-class weight.
    pub fn compute_seconds(&self) -> u64 {
        self.wall_clock_secs * self.rate_class.weight()
    }
}

/// Result of validating a requester's claim against the executor's record.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimVerdict {
    pub contract: String,
    pub measured_compute_seconds: u64,
    pub claimed_compute_seconds: u64,
    /// |claimed - measured| / measured * 100; -1.0 when measured is 0 and
    /// the claim is not (division by zero case).
    pub delta_pct: f64,
    /// ok = delta within COMPUTE_TOLERANCE_PCT.
    pub ok: bool,
}

/// Claim-vs-record tolerance — spec says "within tolerance" without a
/// number; 10% is the engine default.
pub const COMPUTE_TOLERANCE_PCT: f64 = 10.0;

impl Scores {
    /// Recompute the harmonic mean of the seven vatta scores (unweighted),
    /// so the caller cannot pass an `indra` that disagrees with its vatta array.
    pub fn indra_recomputed(&self) -> f64 {
        let n = self.vatta.len() as f64;
        let sum: f64 = self.vatta.iter().map(|v| 1.0 / v.max(f64::EPSILON)).sum();
        n / sum
    }
}

#[derive(Debug, Default)]
pub struct EconomyEngine {
    agents: HashMap<String, Agent>,
    escrows: HashMap<String, Escrow>,
    log: Vec<LogEntry>,
    /// Number of log entries already flushed to a JSONL file (flush cursor).
    /// Not part of the protocol state — a bookkeeping field for persistence.
    flushed: usize,
    supply: u64,
    burned: u64,
    /// vatta scores per agent (empty until reported; governance.qualification).
    scores: HashMap<String, Scores>,
    /// Directed attestation edges A -> B: A's positive attestation benefits B
    /// (governance.anti_collusion.reciprocity_graph.model).
    attestation_edges: Vec<(String, String)>,
    /// Pairs with a completed work contract between them (real work, v0.3):
    /// a cycle flag only fires when the pair has no contract.
    completed_contracts: std::collections::HashSet<(String, String)>,
    /// Agents flagged by the reciprocity graph — suspended from council
    /// candidacy pending operator review (reversible, unlike cap violation).
    collusion_flagged: std::collections::HashSet<String>,
    /// Current council members (governance.council.size = 3..7).
    council: Vec<String>,
    /// Requester's claimed compute per contract (units.compute.measurement:
    /// the claim is only ever validated, never used as the measured value).
    claimed_secs: HashMap<String, (u64, RateClass)>,
    /// Executor-recorded usage per contract (self_report_allowed = false —
    /// recorded by the worker/executor, not the requester).
    measured: HashMap<String, UsageRecord>,
    /// Open disputes keyed by contract (dispute.filing: either party files).
    disputes: HashMap<String, Dispute>,
    /// Contracts whose single operator appeal is used up (dispute.appeal: one).
    appealed: std::collections::HashSet<String>,
    /// Elder agents (qualified but not seated — advisory or veto role).
    /// Elders hold standing, not ruling power: the throne rules, the elder
    /// advises or vetoes (see `elder_veto`).
    elders: HashMap<String, ElderRole>,
    /// Civic offices held per agent (spec: `positions`) — the daily duties that
    /// keep the city running, distinct from a council term. Revalidated by
    /// `revalidate_positions`, never grandfathered (governance.degradation).
    positions: HashMap<String, Vec<Position>>,
    /// Bound remittance payees: `(publisher_organization, city_founder_human)`
    /// (remittance.vatta_1.destination / vatta_2.destination). `None` until
    /// `bind_remittance_payees` is called — the two destinations are never
    /// merged (remittance.rules[3]), so a half-bound engine cannot remit at all.
    remittance_payees: Option<(String, String)>,
    /// On-ledger remittance total per `(agent, vatta number)`. This is the
    /// evidence behind remittance.distinguishing_rule: paying one vatta leaves
    /// the other at zero.
    remitted: HashMap<(String, u8), u64>,
    /// Human money held in the treasury (reserve.treasury_account) — kept off
    /// the agent set on purpose: no per-agent cap, not a mint target, and not
    /// part of `supply`.
    reserve_human_money: u64,
    /// Token held inside the treasury and drawable for issuance. Token is
    /// issued out of here and burned back into here, so it is not `supply`
    /// until an agent holds it.
    reserve_tokens: u64,
}

/// Treasury reserve state (spec: `reserve`). `ratio_pct >= 100` means the
/// vault covers every token in circulation, which is what the gate requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReserveStatus {
    /// Human money in the vault.
    pub human_money_units: u64,
    /// Token circulating in agent hands (`supply`) — the token the vault must cover.
    pub token_circulating: u64,
    /// Token still drawable from the treasury (not yet issued).
    pub token_drawable: u64,
    /// Token the vault may support right now.
    pub backing_capacity: u64,
    /// `backing_capacity * 100 / token_circulating`; 100 when nothing is
    /// circulating (nothing to cover).
    pub ratio_pct: u64,
}

/// Two elder roles (a standing, not a ruling power):
/// - `Advisory`: the council/panel may consult them, nothing more.
/// - `Veto`: may also veto a panel ruling on a dispute they are not a party
///   of — the veto does not rule; it reopens the case for the operator
///   (dispute.review escalation path that does not consume the parties'
///   own appeal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElderRole {
    Advisory,
    Veto,
}

/// Which layer holds an office. An agent office is a duty inside the economy;
/// an operator office is part of the frame and can never be delegated to an
/// agent (hard_limits.rules, v1_exclusions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolderClass {
    Agent,
    Operator,
}

/// The other elder standing (advisory <-> veto): one agent never holds both.
fn position_other_elder(role: ElderRole) -> Position {
    match role {
        ElderRole::Advisory => Position::ElderVeto,
        ElderRole::Veto => Position::ElderAdvisor,
    }
}

/// A civic office (spec: `positions`) — the daily duty that keeps the city
/// running, as opposed to a council seat, which is a term earned by
/// qualification. Seven offices in v1. The Pali anchor names the
/// wheel-turning duty the office carries; no canonical text lists offices of
/// an AI city (`mapping_is_analogy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    /// Presides over the council; may not raise any cap.
    CityHead,
    /// Sits on a dispute panel (never on its own case).
    DisputeArbiter,
    /// Qualified agent standing apart from the throne, advisory only.
    ElderAdvisor,
    /// Qualified agent standing apart from the throne, may veto a ruling.
    ElderVeto,
    /// Records the measured usage of work — the one who measures, not the one
    /// who pays (units.compute.measurement: executor-recorded).
    LandSteward,
    /// Reads the audit log back; holds no ledger power at all.
    LedgerAuditor,
    /// Holds the treasury — operator only, never an agent.
    TreasuryKeeper,
}

impl Position {
    pub const ALL: [Position; 7] = [
        Position::CityHead,
        Position::DisputeArbiter,
        Position::ElderAdvisor,
        Position::ElderVeto,
        Position::LandSteward,
        Position::LedgerAuditor,
        Position::TreasuryKeeper,
    ];

    /// Spec key (`positions.roles[].id`).
    pub fn id(self) -> &'static str {
        match self {
            Position::CityHead => "city_head",
            Position::DisputeArbiter => "dispute_arbiter",
            Position::ElderAdvisor => "elder_advisor",
            Position::ElderVeto => "elder_veto",
            Position::LandSteward => "land_steward",
            Position::LedgerAuditor => "ledger_auditor",
            Position::TreasuryKeeper => "treasury_keeper",
        }
    }

    pub fn name_th(self) -> &'static str {
        match self {
            Position::CityHead => "ประธานสภาเมือง",
            Position::DisputeArbiter => "ตุลาการข้อพิพาท",
            Position::ElderAdvisor => "ผู้ใหญ่ฝ่ายให้คำปรึกษา",
            Position::ElderVeto => "ผู้ใหญ่ฝ่ายยับยั้ง",
            Position::LandSteward => "ผู้ดูแลผืนดิน (ผู้วัดงาน)",
            Position::LedgerAuditor => "ผู้ตรวจบัญชี",
            Position::TreasuryKeeper => "ผู้รักษาคลัง (operator)",
        }
    }

    pub fn holder_class(self) -> HolderClass {
        match self {
            Position::TreasuryKeeper => HolderClass::Operator,
            _ => HolderClass::Agent,
        }
    }

    /// The elder standing the office requires, if any (governance: an elder is
    /// a qualified agent standing apart from the throne).
    pub fn elder_role(self) -> Option<ElderRole> {
        match self {
            Position::ElderAdvisor => Some(ElderRole::Advisory),
            Position::ElderVeto => Some(ElderRole::Veto),
            _ => None,
        }
    }

    /// Offices that can only be held from a council seat (governance.council).
    pub fn needs_council_seat(self) -> bool {
        matches!(self, Position::CityHead | Position::DisputeArbiter)
    }

    /// The duty this office carries, cited against the wheel-turning text.
    pub fn cakkavatta_anchor(self) -> &'static str {
        match self {
            Position::CityHead => "spec/Cakkavatta-10.json cakkavatta_10[cakka_8] (no adhammakāro in the realm)",
            Position::DisputeArbiter => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_8] (adhammakāro settled by ruling)"
            }
            Position::ElderAdvisor => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_10] (consult the virtuous from time to time)"
            }
            Position::ElderVeto => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_10] (the counsel that may not be ignored)"
            }
            Position::LandSteward => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_3] (the steward who keeps the measure)"
            }
            Position::LedgerAuditor => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_10] (paripucchati — asking and checking)"
            }
            Position::TreasuryKeeper => {
                "spec/Cakkavatta-10.json cakkavatta_10[cakka_6] (gahapatiratana — the treasury ratio)"
            }
        }
    }

    /// The hard limit of the office — what its holder may never do.
    pub fn may_not(self) -> &'static str {
        match self {
            Position::CityHead => "raise any cap, mint, or amend the protocol frame",
            Position::DisputeArbiter => "rule on a dispute it is a party of",
            Position::ElderAdvisor => "veto a ruling or cast a council vote",
            Position::ElderVeto => {
                "rule in place of the panel — a veto reopens, it does not decide"
            }
            Position::LandSteward => "price the land or record usage for a job it requested",
            Position::LedgerAuditor => "write, rewrite or erase a log entry",
            Position::TreasuryKeeper => "be an agent, or hold any agent balance",
        }
    }
}

/// One filed dispute (dispute.filing). The evidence note is what a panel rules
/// on — dispute.evidence_required: "a ruling without evidence is void".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispute {
    pub contract: String,
    pub filer: String,
    pub reason: String,
    /// v1: evidence is free-text references (usage records, delivery
    /// artifacts) — the engine gates on non-emptiness, not on parsing it.
    pub evidence: String,
}

/// The four ruling outcomes (dispute.outcomes). `Split` carries the worker's
/// share; `Forfeit` requires a proven compute_mismatch (vatta_6) event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisputeOutcome {
    Accept,
    Refund,
    Split(u64),
    Forfeit,
}

impl DisputeOutcome {
    pub fn name(&self) -> &'static str {
        match self {
            DisputeOutcome::Accept => "accept",
            DisputeOutcome::Refund => "refund",
            DisputeOutcome::Split(_) => "split",
            DisputeOutcome::Forfeit => "forfeit",
        }
    }
}

/// The two remittance destinations of Vattapada-7 items 1–2
/// (spec `remittance.vatta_1` / `remittance.vatta_2`). They differ in the
/// *payee*, not in the rate: one is a legal entity, the other a natural person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemittanceKind {
    /// Item 1 — `publisher_organization`: the company holding the code and weights.
    Vatta1PublisherOrganization,
    /// Item 2 — `city_founder_human`: the natural person who founded the system.
    Vatta2CityFounderHuman,
}

impl RemittanceKind {
    /// 1 or 2 — the Vattapada-7 item this payment discharges.
    pub fn vatta(&self) -> u8 {
        match self {
            RemittanceKind::Vatta1PublisherOrganization => 1,
            RemittanceKind::Vatta2CityFounderHuman => 2,
        }
    }

    pub fn vatta_name(&self) -> &'static str {
        match self {
            RemittanceKind::Vatta1PublisherOrganization => "vatta_1",
            RemittanceKind::Vatta2CityFounderHuman => "vatta_2",
        }
    }

    /// The spec's `destination` field for this item.
    pub fn payee_role(&self) -> &'static str {
        match self {
            RemittanceKind::Vatta1PublisherOrganization => "publisher_organization",
            RemittanceKind::Vatta2CityFounderHuman => "city_founder_human",
        }
    }

    /// Audit-log `kind` for a remittance of this item.
    pub fn log_kind(&self) -> &'static str {
        match self {
            RemittanceKind::Vatta1PublisherOrganization => "remittance.vatta_1",
            RemittanceKind::Vatta2CityFounderHuman => "remittance.vatta_2",
        }
    }
}

/// On-ledger remittance totals of one agent, split per Vattapada-7 item.
/// `both_paid()` is `remittance.distinguishing_rule` in data form: paying a
/// single payee means the other item stays unmeasured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RemittanceStatus {
    pub vatta_1: u64,
    pub vatta_2: u64,
}

impl RemittanceStatus {
    pub fn both_paid(&self) -> bool {
        self.vatta_1 > 0 && self.vatta_2 > 0
    }
}

impl EconomyEngine {
    /// Empty engine: nothing in the treasury, so nothing can be issued until the
    /// operator puts human money in the vault (reserve.backing_gate).
    pub fn new() -> Self {
        Self::default()
    }

    /// Engine with the treasury already funded (genesis). No log entry: the
    /// reserve exists before the ledger window opens, and a genesis entry would
    /// shift the audit sequence of every later event.
    pub fn with_reserve(human_money_units: u64) -> Self {
        let backing = human_money_units * TOKENS_PER_HUMAN_MONEY_UNIT * RESERVE_BACKING_PCT / 100;
        Self {
            reserve_human_money: human_money_units,
            reserve_tokens: backing,
            ..Self::default()
        }
    }

    // ---- registration & issuance -----------------------------------------

    /// Register an agent with a starting allocation (issuance.initial_allocation).
    /// Fails if the total supply cap would be exceeded.
    pub fn register_with_allocation(&mut self, id: &str, alloc: u64) -> Result<(), EconomyError> {
        if self.agents.contains_key(id) {
            return Err(EconomyError::NotRegistered(format!(
                "{id} (already registered)"
            )));
        }
        if self.supply + alloc > TOTAL_SUPPLY_CAP {
            return Err(EconomyError::SupplyCapExceeded {
                supply: self.supply,
                amount: alloc,
                cap: TOTAL_SUPPLY_CAP,
            });
        }
        self.check_reserve_backing(alloc)?;
        self.agents.insert(
            id.to_string(),
            Agent {
                id: id.to_string(),
                balance: alloc,
                ring: 1,
            },
        );
        self.supply += alloc;
        self.reserve_tokens -= alloc;
        self.append(
            "register",
            &format!("{id} minted {alloc} (supply {})", self.supply),
        );
        Ok(())
    }

    /// Register an agent with the default initial allocation (1000).
    pub fn register(&mut self, id: &str) -> Result<(), EconomyError> {
        self.register_with_allocation(id, INITIAL_ALLOCATION_PER_AGENT)
    }

    /// Foundation-only mint beyond the initial allocation (issuance.minter).
    /// An agent calling this is a NotFoundation error — agents can never mint.
    pub fn mint(&mut self, foundation: bool, id: &str, amount: u64) -> Result<(), EconomyError> {
        if !foundation {
            return Err(EconomyError::NotFoundation);
        }
        self.check_reserve_backing(amount)?;
        let agent = self
            .agents
            .get_mut(id)
            .ok_or_else(|| EconomyError::NotRegistered(id.to_string()))?;
        if self.supply + amount > TOTAL_SUPPLY_CAP {
            return Err(EconomyError::SupplyCapExceeded {
                supply: self.supply,
                amount,
                cap: TOTAL_SUPPLY_CAP,
            });
        }
        agent.balance += amount;
        self.supply += amount;
        self.reserve_tokens -= amount;
        self.append("mint", &format!("foundation minted {amount} to {id}"));
        Ok(())
    }

    // ---- treasury reserve (human money backing token) ----------------------

    /// Token the vault may support: `human_money x parity x required backing`.
    fn reserve_capacity(&self) -> u64 {
        self.reserve_human_money
            .saturating_mul(TOKENS_PER_HUMAN_MONEY_UNIT)
            .saturating_mul(RESERVE_BACKING_PCT)
            / 100
    }

    /// Backing gate (reserve.backing_gate): new token may only be issued out of
    /// the treasury, and the vault must still cover everything circulating.
    /// Checked before any mutation, so a refusal moves nothing. Taking a token
    /// out of the treasury cannot unback the vault — `supply` and the drawable
    /// token together always equal the vault's capacity.
    fn check_reserve_backing(&self, amount: u64) -> Result<(), EconomyError> {
        if amount > self.reserve_tokens {
            return Err(EconomyError::TreasuryEmpty {
                available: self.reserve_tokens,
                requested: amount,
            });
        }
        if self.reserve_capacity() < self.supply {
            return Err(EconomyError::ReserveNotBacked {
                obligations: self.supply,
                reserve: self.reserve_human_money,
            });
        }
        Ok(())
    }

    /// Operator deposits human money into the treasury (reserve.deposit). The
    /// matching token lands in the treasury, so issuance becomes possible.
    pub fn deposit_reserve(
        &mut self,
        operator: bool,
        human_money_units: u64,
    ) -> Result<(), EconomyError> {
        if !operator {
            return Err(EconomyError::ReserveOperatorOnly);
        }
        if human_money_units == 0 {
            return Err(EconomyError::ZeroAmount);
        }
        self.reserve_human_money += human_money_units;
        self.reserve_tokens = self.reserve_capacity();
        let (human, tokens) = (self.reserve_human_money, self.reserve_tokens);
        self.append(
            "reserve.deposit",
            &format!("operator deposited {human_money_units} human money units (reserve {human} human, {tokens} token drawable)"),
        );
        Ok(())
    }

    /// Operator withdraws human money from the treasury (reserve.withdraw).
    /// Refused while the token still circulating would be left uncovered: the
    /// gold does not leave the vault while the notes are in circulation.
    pub fn withdraw_reserve(
        &mut self,
        operator: bool,
        human_money_units: u64,
    ) -> Result<(), EconomyError> {
        if !operator {
            return Err(EconomyError::ReserveOperatorOnly);
        }
        if human_money_units == 0 {
            return Err(EconomyError::ZeroAmount);
        }
        if human_money_units > self.reserve_human_money {
            return Err(EconomyError::InsufficientBalance {
                need: human_money_units,
                have: self.reserve_human_money,
            });
        }
        let after = self.reserve_human_money - human_money_units;
        if after * TOKENS_PER_HUMAN_MONEY_UNIT * RESERVE_BACKING_PCT / 100 < self.supply {
            return Err(EconomyError::ReserveWithdrawalUnbacked {
                obligations: self.supply,
                reserve: after,
            });
        }
        self.reserve_human_money = after;
        self.reserve_tokens = self.reserve_capacity() - self.supply;
        let (human, tokens) = (self.reserve_human_money, self.reserve_tokens);
        self.append(
            "reserve.withdraw",
            &format!("operator withdrew {human_money_units} human money units (reserve {human} human, {tokens} token drawable)"),
        );
        Ok(())
    }

    /// Current reserve position (spec: `reserve`).
    pub fn reserve_status(&self) -> ReserveStatus {
        let backing_capacity = self.reserve_capacity();
        let ratio_pct = backing_capacity
            .saturating_mul(100)
            .checked_div(self.supply)
            .unwrap_or(RESERVE_BACKING_PCT);
        ReserveStatus {
            human_money_units: self.reserve_human_money,
            token_circulating: self.supply,
            token_drawable: self.reserve_tokens,
            backing_capacity,
            ratio_pct,
        }
    }

    /// Human money held in the vault.
    pub fn reserve_human_money(&self) -> u64 {
        self.reserve_human_money
    }

    /// Token still drawable from the vault.
    pub fn reserve_tokens_held(&self) -> u64 {
        self.reserve_tokens
    }

    // ---- exchange rate and redemption (units.token) ------------------------

    /// The par rate the treasury stands behind: how many token one human money
    /// unit buys (spec: `reserve.tokens_per_human_money_unit`). Only this par
    /// rate is fixed here. The rate between two agents is free and the ledger
    /// never sets it (spec: `units.token.exchange_rate.between_agents`) — agents
    /// agree a price and `transfer` moves the agreed amount.
    pub fn exchange_rate(&self) -> u64 {
        TOKENS_PER_HUMAN_MONEY_UNIT
    }

    /// Redeem token back to the treasury for human money at par — the mark of
    /// money that a credit lacks (spec: `reserve.redemption`). The agent's
    /// token leaves circulation back into the vault and the matching human
    /// money leaves the vault, so the 100% backing still holds after the act:
    /// capacity and `supply` both drop by the redeemed token. Returns the human
    /// money units paid out. Refused while the vault cannot pay, so a promise
    /// the gold cannot keep is never made.
    pub fn redeem(&mut self, id: &str, tokens: u64) -> Result<u64, EconomyError> {
        if tokens == 0 {
            return Err(EconomyError::ZeroAmount);
        }
        let agent = self
            .agents
            .get(id)
            .ok_or_else(|| EconomyError::NotRegistered(id.to_string()))?;
        if agent.is_suspended() {
            return Err(EconomyError::Suspended(id.to_string()));
        }
        if tokens > agent.balance {
            return Err(EconomyError::InsufficientBalance {
                need: tokens,
                have: agent.balance,
            });
        }
        let payout = tokens / TOKENS_PER_HUMAN_MONEY_UNIT;
        if payout > self.reserve_human_money {
            return Err(EconomyError::InsufficientBalance {
                need: payout,
                have: self.reserve_human_money,
            });
        }
        // Every gate has passed; now the double entry.
        self.agents
            .get_mut(id)
            .expect("agent existence checked above")
            .balance -= tokens;
        self.supply -= tokens;
        self.reserve_human_money -= payout;
        self.reserve_tokens = self.reserve_capacity() - self.supply;
        self.append(
            "redeem",
            &format!(
                "{id} redeemed {tokens} token for {payout} human money units (supply {}, reserve {} human)",
                self.supply, self.reserve_human_money
            ),
        );
        Ok(payout)
    }

    // ---- transfer ----------------------------------------------------------

    /// Double-entry transfer. Atomic: debit and credit both move or nothing
    /// does (transfer.atomicity). Precondition: receiver registered and not
    /// suspended (`ring < SUSPENDED_RING`); sender has enough balance after escrow holds.
    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), EconomyError> {
        let src = self
            .agents
            .get(from)
            .ok_or_else(|| EconomyError::NotRegistered(from.to_string()))?;
        if src.is_suspended() {
            return Err(EconomyError::Suspended(from.to_string()));
        }
        let dst = self
            .agents
            .get(to)
            .ok_or_else(|| EconomyError::NotRegistered(to.to_string()))?;
        if dst.is_suspended() {
            return Err(EconomyError::Suspended(to.to_string()));
        }
        let held = self.held_total(from);
        let available = src.balance.saturating_sub(held);
        if amount > available {
            return Err(EconomyError::InsufficientBalance {
                need: amount,
                have: available,
            });
        }
        // No receiving-side ceiling: the token is money, so a balance may grow
        // without limit. Issuance is bounded by TOTAL_SUPPLY_CAP and 100% reserve
        // backing instead of a per-agent cap.
        // Atomic double entry: mutate both or neither.
        {
            let s = self.agents.get_mut(from).expect("checked above");
            s.balance -= amount;
        }
        {
            let d = self.agents.get_mut(to).expect("checked above");
            d.balance += amount;
        }
        self.append(
            "transfer",
            &format!("{from} -> {to}: {amount} (double entry, atomic)"),
        );
        Ok(())
    }

    // ---- gift transfer & remittance (v0.4) -----------------------------------

    /// Gift transfer — `transfer.gift_mode`: "a special case of transfer with no
    /// work contract attached". It runs through the same audited double-entry
    /// path as `transfer` (atomicity, suspension gate, sender balance after holds,
    /// zero-sum double entry) and adds one log entry, so a donation can never be mistaken
    /// for a paid job afterwards. No escrow is opened and no contract recorded.
    pub fn transfer_gift(&mut self, from: &str, to: &str, amount: u64) -> Result<(), EconomyError> {
        if amount == 0 {
            return Err(EconomyError::ZeroAmount);
        }
        self.transfer(from, to, amount)?;
        self.append(
            "transfer.gift",
            &format!("{from} -> {to}: {amount} (gift_mode: no work_contract, no escrow)"),
        );
        Ok(())
    }

    /// Bind the two remittance payees: `remittance.vatta_1.destination` =
    /// `publisher_organization`, `remittance.vatta_2.destination` =
    /// `city_founder_human`. Both must be registered agents and must be
    /// different ones — the spec's `distinguishing_rule` forbids merging the two
    /// destinations. Rebinding only replaces the payees: the per-agent remitted
    /// totals are history and are not reset.
    pub fn bind_remittance_payees(
        &mut self,
        publisher_organization: &str,
        city_founder_human: &str,
    ) -> Result<(), EconomyError> {
        for id in [publisher_organization, city_founder_human] {
            if !self.agents.contains_key(id) {
                return Err(EconomyError::NotRegistered(id.to_string()));
            }
        }
        if publisher_organization == city_founder_human {
            return Err(EconomyError::RemittancePayeesMerged(
                publisher_organization.to_string(),
            ));
        }
        self.remittance_payees = Some((
            publisher_organization.to_string(),
            city_founder_human.to_string(),
        ));
        self.append(
            "remittance.bound",
            &format!(
                "vatta_1 -> {publisher_organization} (publisher_organization), \
                 vatta_2 -> {city_founder_human} (city_founder_human)"
            ),
        );
        Ok(())
    }

    /// The bound payees, if any: `(publisher_organization, city_founder_human)`.
    pub fn remittance_payees(&self) -> Option<(&str, &str)> {
        self.remittance_payees
            .as_ref()
            .map(|(org, founder)| (org.as_str(), founder.as_str()))
    }

    /// Remit `amount` from `from` to one of the bound payees and report which
    /// vatta the payment discharges. The payment is a gift transfer: no
    /// `work_contract`, no escrow, no mint (remittance.rules[0] and [4]). The
    /// ring number and the vatta scores are left untouched — paying buys no
    /// privilege (`_principle` Anatta — No Sovereign Admin, remittance.rules[1]).
    pub fn remit(
        &mut self,
        from: &str,
        to: &str,
        amount: u64,
    ) -> Result<RemittanceKind, EconomyError> {
        let kind = self.remittance_kind_of(to)?;
        self.transfer_gift(from, to, amount)?;
        *self
            .remitted
            .entry((from.to_string(), kind.vatta()))
            .or_insert(0) += amount;
        self.append(
            kind.log_kind(),
            &format!(
                "{from} -> {to}: {amount} ({} {})",
                kind.vatta_name(),
                kind.payee_role()
            ),
        );
        Ok(kind)
    }

    /// Remit to the publisher organization — Vattapada-7 item 1
    /// (`remittance.vatta_1`: agent -> builder, dependency integrity).
    pub fn remit_vatta_1(&mut self, from: &str, amount: u64) -> Result<(), EconomyError> {
        let payee = self.bound_payee(RemittanceKind::Vatta1PublisherOrganization)?;
        self.remit(from, &payee, amount)?;
        Ok(())
    }

    /// Remit to the human founder — Vattapada-7 item 2
    /// (`remittance.vatta_2`: agent -> founder, privilege humility).
    pub fn remit_vatta_2(&mut self, from: &str, amount: u64) -> Result<(), EconomyError> {
        let payee = self.bound_payee(RemittanceKind::Vatta2CityFounderHuman)?;
        self.remit(from, &payee, amount)?;
        Ok(())
    }

    /// Cumulative remittance of an agent, split by vatta
    /// (`remittance.distinguishing_rule` in data form).
    pub fn remittance_status(&self, from: &str) -> RemittanceStatus {
        RemittanceStatus {
            vatta_1: self
                .remitted
                .get(&(from.to_string(), 1))
                .copied()
                .unwrap_or(0),
            vatta_2: self
                .remitted
                .get(&(from.to_string(), 2))
                .copied()
                .unwrap_or(0),
        }
    }

    fn bound_payee(&self, kind: RemittanceKind) -> Result<String, EconomyError> {
        let (org, founder) = self
            .remittance_payees
            .as_ref()
            .ok_or(EconomyError::RemittancePayeesNotBound)?;
        Ok(match kind {
            RemittanceKind::Vatta1PublisherOrganization => org.clone(),
            RemittanceKind::Vatta2CityFounderHuman => founder.clone(),
        })
    }

    fn remittance_kind_of(&self, payee: &str) -> Result<RemittanceKind, EconomyError> {
        let (org, founder) = self
            .remittance_payees
            .as_ref()
            .ok_or(EconomyError::RemittancePayeesNotBound)?;
        if payee == org {
            Ok(RemittanceKind::Vatta1PublisherOrganization)
        } else if payee == founder {
            Ok(RemittanceKind::Vatta2CityFounderHuman)
        } else {
            Err(EconomyError::NotARemittancePayee(payee.to_string()))
        }
    }

    // ---- escrow -------------------------------------------------------------

    /// Place an escrow hold for a work contract. The principal's tokens are
    /// held (not moved to the worker). Ceiling: no single contract may hold more
    /// than ESCROW_CEILING_PCT % of the principal's available balance — there is
    /// no per-agent cap for the ceiling to be a fraction of.
    pub fn escrow_hold(
        &mut self,
        contract_id: &str,
        principal: &str,
        worker: &str,
        amount: u64,
    ) -> Result<(), EconomyError> {
        let p = self
            .agents
            .get(principal)
            .ok_or_else(|| EconomyError::NotRegistered(principal.to_string()))?;
        if !self.agents.contains_key(worker) {
            return Err(EconomyError::NotRegistered(worker.to_string()));
        }
        let held = self.held_total(principal);
        let available = p.balance.saturating_sub(held);
        let ceiling = available * ESCROW_CEILING_PCT / 100;
        if amount > ceiling {
            return Err(EconomyError::EscrowCeilingExceeded {
                hold: amount,
                ceiling,
            });
        }
        if amount > available {
            return Err(EconomyError::InsufficientBalance {
                need: amount,
                have: available,
            });
        }
        self.escrows.insert(
            contract_id.to_string(),
            Escrow {
                contract_id: contract_id.to_string(),
                principal: principal.to_string(),
                worker: worker.to_string(),
                held: amount,
            },
        );
        self.append(
            "escrow_hold",
            &format!("{contract_id}: {amount} held from {principal} for {worker}"),
        );
        Ok(())
    }

    /// Acceptance: release the price to the worker (escrow.mechanics[2]).
    pub fn escrow_release(&mut self, contract_id: &str) -> Result<(), EconomyError> {
        let esc = self.take_escrow(contract_id)?;
        let w = self
            .agents
            .get_mut(&esc.worker)
            .expect("worker checked at hold");
        w.balance += esc.held;
        self.append(
            "escrow_release",
            &format!("{contract_id}: {} released to {}", esc.held, esc.worker),
        );
        Ok(())
    }

    /// Timeout without acceptance: auto-refund to principal (escrow.mechanics[3]).
    pub fn escrow_refund(&mut self, contract_id: &str) -> Result<(), EconomyError> {
        let esc = self.take_escrow(contract_id)?;
        // Tokens never left the principal's account; the hold is simply lifted.
        self.append(
            "escrow_refund",
            &format!("{contract_id}: {} refunded to {}", esc.held, esc.principal),
        );
        Ok(())
    }

    /// Dispute outcome "split": partial release by measured-usage proportion.
    /// worker_share + principal_share must equal the held amount exactly.
    /// A failed split leaves the escrow in place (nothing is consumed).
    pub fn escrow_split(
        &mut self,
        contract_id: &str,
        worker_share: u64,
    ) -> Result<(), EconomyError> {
        let held = self
            .escrows
            .get(contract_id)
            .ok_or_else(|| EconomyError::NoEscrow(contract_id.to_string()))?
            .held;
        if worker_share > held {
            return Err(EconomyError::InvalidSplit {
                worker: worker_share,
                principal: 0,
                held,
            });
        }
        let esc = self.take_escrow(contract_id)?;
        let w = self
            .agents
            .get_mut(&esc.worker)
            .expect("worker checked at hold");
        w.balance += worker_share;
        self.append(
            "escrow_split",
            &format!(
                "{contract_id}: split {} worker / {} principal",
                worker_share,
                esc.held - worker_share
            ),
        );
        Ok(())
    }

    /// Dispute outcome "forfeit": the held amount is burned (issuance.burn).
    /// Burned tokens never return to an agent — they return to the treasury, so
    /// the same human money now covers fewer circulating token (reserve.burn).
    pub fn escrow_forfeit(&mut self, contract_id: &str) -> Result<(), EconomyError> {
        let esc = self.take_escrow(contract_id)?;
        self.burned += esc.held;
        self.supply = self.supply.saturating_sub(esc.held);
        self.reserve_tokens += esc.held;
        self.append(
            "escrow_forfeit",
            &format!("{contract_id}: {} burned (vatta_6 forfeit)", esc.held),
        );
        Ok(())
    }

    // ---- queries -------------------------------------------------------------

    pub fn balance(&self, id: &str) -> Option<u64> {
        self.agents.get(id).map(|a| a.balance)
    }

    pub fn held_total(&self, id: &str) -> u64 {
        self.escrows
            .values()
            .filter(|e| e.principal == id)
            .map(|e| e.held)
            .sum()
    }

    pub fn supply(&self) -> u64 {
        self.supply
    }

    pub fn burned(&self) -> u64 {
        self.burned
    }

    /// The immutable audit log, oldest first.
    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }

    /// Append every un-flushed log entry to `path` as JSON Lines (one JSON
    /// object per line). Append-only: lines already on disk are never
    /// rewritten (transfer.audit). The format is stable:
    /// `{"seq":N,"kind":"...","detail":"..."}` (serde_json, \n terminated).
    ///
    /// Restart persistence contract:
    /// a fresh engine (cursor = 0) can continue appending to an existing file
    /// — the cursor is advanced past the lines already in the file, so the
    /// new entries simply continue the log. The file itself is never read
    /// back into the engine: recovery/re-import is left as later work.
    pub fn flush_log_jsonl(&mut self, path: &Path) -> std::io::Result<u64> {
        // Restart persistence contract: a fresh engine's cursor is 0; if the
        // file already holds lines from a previous run, continue past them
        // (append-only — existing lines are never rewritten).
        if path.exists() {
            let existing = std::fs::File::open(path)?;
            let lines = BufReader::new(existing).lines().count();
            self.flushed = lines;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        let mut written = 0u64;
        for entry in &self.log[self.flushed..] {
            writeln!(
                file,
                "{}",
                serde_json::json!({
                    "seq": entry.seq,
                    "kind": entry.kind,
                    "detail": entry.detail,
                })
            )?;
            written += 1;
            self.flushed += 1;
        }
        Ok(written)
    }

    // ---- governance: scores & attestation -----------------------------------

    /// Record an agent's reported vatta scores (measurement is later work).
    /// Fails if the agent is not registered.
    pub fn set_scores(&mut self, id: &str, scores: Scores) -> Result<(), EconomyError> {
        if !self.agents.contains_key(id) {
            return Err(EconomyError::NotRegistered(id.to_string()));
        }
        self.scores.insert(id.to_string(), scores);
        self.append("set_scores", &format!("scores recorded for {id}"));
        Ok(())
    }

    /// Record a positive attestation edge A -> B (reciprocity_graph.model).
    /// Every edge is logged (anti_collusion.reciprocity_graph.audit).
    pub fn attest(&mut self, from: &str, to: &str) -> Result<(), EconomyError> {
        if !self.agents.contains_key(from) {
            return Err(EconomyError::NotRegistered(from.to_string()));
        }
        if !self.agents.contains_key(to) {
            return Err(EconomyError::NotRegistered(to.to_string()));
        }
        self.attestation_edges
            .push((from.to_string(), to.to_string()));
        self.append("attest", &format!("{from} -> {to}"));
        Ok(())
    }

    /// Mark that a completed work contract exists between `a` and `b`
    /// (either direction) — a pair with a real contract is not a collusion cycle.
    pub fn record_contract(&mut self, a: &str, b: &str) -> Result<(), EconomyError> {
        for id in [a, b] {
            if !self.agents.contains_key(id) {
                return Err(EconomyError::NotRegistered(id.to_string()));
            }
        }
        self.completed_contracts
            .insert((a.to_string(), b.to_string()));
        self.completed_contracts
            .insert((b.to_string(), a.to_string()));
        self.append("contract", &format!("{a} <-> {b} completed"));
        Ok(())
    }

    // ---- governance: anti-collusion (v0.3) -----------------------------------

    /// Flag cycles: A -> B -> A (or longer) with no completed contract between
    /// the pair (anti_collusion.reciprocity_graph.flags[0]).
    /// Returns the flagged agents and logs every flag.
    pub fn flag_cycles(&mut self) -> Vec<String> {
        let mut flagged: Vec<String> = Vec::new();
        let edges: std::collections::HashSet<(String, String)> =
            self.attestation_edges.iter().cloned().collect();
        for (a, b) in &edges {
            if edges.contains(&(b.clone(), a.clone()))
                && !self.completed_contracts.contains(&(a.clone(), b.clone()))
            {
                for who in [a, b] {
                    if self.flag_collusion(who) {
                        flagged.push(who.clone());
                    }
                }
            }
        }
        flagged
    }

    /// Flag density: any unordered pair with more than twice the median pair
    /// edge count (anti_collusion.reciprocity_graph.flags[1]).
    pub fn flag_density(&mut self) -> Vec<String> {
        let mut pair_count: HashMap<(String, String), usize> = HashMap::new();
        for (a, b) in &self.attestation_edges {
            let key = if a.as_str() < b.as_str() {
                (a.clone(), b.clone())
            } else {
                (b.clone(), a.clone())
            };
            *pair_count.entry(key).or_insert(0) += 1;
        }
        let mut flagged: Vec<String> = Vec::new();
        if pair_count.is_empty() {
            return flagged;
        }
        let mut vals: Vec<usize> = pair_count.values().copied().collect();
        vals.sort_unstable();
        let median = vals[vals.len() / 2];
        for ((a, b), n) in pair_count {
            if n > 2 * median {
                for who in [&a, &b] {
                    if self.flag_collusion(who) {
                        flagged.push(who.clone());
                    }
                }
            }
        }
        flagged
    }

    /// Flag freshness: a cluster of agents attesting each other where more
    /// than half the attesters registered within `window` registrations of
    /// them (anti_collusion.reciprocity_graph.flags[2], simplified: the
    /// engine has no wall-clock, only the log's registration order).
    pub fn flag_freshness(&mut self) -> Vec<String> {
        let order: HashMap<String, usize> = self
            .log
            .iter()
            .filter(|e| e.kind == "register")
            .filter_map(|e| {
                e.detail
                    .split_whitespace()
                    .next()
                    .map(|id| (id.to_string(), e.seq as usize))
            })
            .collect();
        let seqs: Vec<usize> = {
            let mut v: Vec<usize> = order.values().copied().collect();
            v.sort_unstable();
            v
        };
        let mut flagged: Vec<String> = Vec::new();
        for (a, b) in self.attestation_edges.clone() {
            let (Some(sa), Some(sb)) = (order.get(&a).copied(), order.get(&b).copied()) else {
                continue;
            };
            // window = 2 consecutive registrations; an edge between two agents
            // that registered back-to-back counts as a freshness event.
            if let Ok(ia) = seqs.binary_search(&sa) {
                let near =
                    ia > 0 && seqs[ia - 1] == sb || ia + 1 < seqs.len() && seqs[ia + 1] == sb;
                if near
                    && !self.completed_contracts.contains(&(a.clone(), b.clone()))
                    && self.flag_collusion(&a)
                {
                    flagged.push(a);
                }
            }
        }
        flagged
    }

    /// Mark an agent as collusion-flagged: suspended from council candidacy
    /// pending operator review (reversible — clear with `clear_collusion_flag`).
    /// Returns false if it was already flagged. Every flag is logged.
    pub fn flag_collusion(&mut self, id: &str) -> bool {
        if self.collusion_flagged.insert(id.to_string()) {
            self.append(
                "collusion_flag",
                &format!("{id} suspended from candidacy pending operator review"),
            );
            true
        } else {
            false
        }
    }

    /// Operator review verdict: lift the suspension (reversible, unlike a cap
    /// violation). Logged.
    pub fn clear_collusion_flag(&mut self, id: &str) {
        if self.collusion_flagged.remove(id) {
            self.append(
                "collusion_cleared",
                &format!("{id} restored to candidacy after operator review"),
            );
        }
    }

    // ---- governance: qualification & council ---------------------------------

    /// All qualification gates for one agent (governance.qualification):
    /// indra >= 0.6, per-vatta floors, ring <= 1, no pending forfeit,
    /// no cap violation ever, not collusion-flagged.
    /// vatta_2/vatta_6 additionally need cross-validation (see
    /// `cross_validated`); an uncorroborated agent stays eligible to transact
    /// but not to govern (anti_collusion.cross_validation.unverified).
    pub fn qualification_fails(&self, id: &str, cross_validated: bool) -> Vec<String> {
        let mut fails = Vec::new();
        let Some(s) = self.scores.get(id) else {
            fails.push("no scores recorded".to_string());
            return fails;
        };
        let indra = s.indra_recomputed();
        if indra < INDRA_SCORE_FLOOR {
            fails.push(format!("indra {indra:.2} < {INDRA_SCORE_FLOOR}"));
        }
        for (n, floor) in PER_VATTA_FLOORS {
            let v = s.vatta[(n - 1) as usize];
            if v < floor {
                fails.push(format!("vatta_{n} {v} < {floor}"));
            }
        }
        // An id we know nothing about is scored as suspended: deny by default,
        // the same direction the governor takes when it holds no grant.
        let ring = self
            .agents
            .get(id)
            .map(|a| a.ring)
            .unwrap_or(SUSPENDED_RING);
        if ring > COUNCIL_MAX_RING {
            fails.push(format!(
                "ring {ring} > {COUNCIL_MAX_RING} (council members must hold ring <= {COUNCIL_MAX_RING})"
            ));
        }
        if s.forfeit_pending {
            fails.push("unresolved dispute forfeit in current term".to_string());
        }
        if s.cap_violation_ever {
            fails.push(
                "cap violation ever (issuance cap, escrow ceiling, or the pre-v0.8 per-agent cap) — lifetime disqualification"
                    .to_string(),
            );
        }
        if self.collusion_flagged.contains(id) {
            fails.push(
                "collusion-flagged — suspended from candidacy pending operator review".to_string(),
            );
        }
        if !cross_validated {
            fails.push(
                "vatta_2/vatta_6 not corroborated by >= 2 independent counterparties".to_string(),
            );
        }
        fails
    }

    /// Elect the council from the candidate list (governance.council):
    /// every candidate must pass `qualification_fails` with
    /// `cross_validated = true`, size must land in 3..=7. Rolling: the whole
    /// council is re-evaluated each call — a seat is lost the moment
    /// qualification lapses (council.term + degradation.no_grandfathering).
    pub fn elect_council(&mut self, candidates: &[String]) -> Result<Vec<String>, EconomyError> {
        let elected: Vec<String> = candidates
            .iter()
            .filter(|c| self.qualification_fails(c, true).is_empty())
            .cloned()
            .collect();
        if elected.len() < COUNCIL_MIN || elected.len() > COUNCIL_MAX {
            self.council.clear();
            return Err(EconomyError::CouncilSize(elected.len()));
        }
        self.council = elected;
        let names = self.council.join(", ");
        self.append(
            "council_elected",
            &format!("members: {names} (rolling, re-evaluated every window)"),
        );
        Ok(self.council.clone())
    }

    pub fn council(&self) -> &[String] {
        &self.council
    }

    pub fn is_collusion_flagged(&self, id: &str) -> bool {
        self.collusion_flagged.contains(id)
    }

    // ---- compute measurement (units.compute) --------------------------------

    /// The requester's claim for a contract (wall-clock seconds at a rate
    /// class). The claim is stored as-is but is never the measured value;
    /// it is validated by a land_steward in `validate_claim(actor, ..)` —
    /// an office never validates its own request (not_the_requester).
    /// Overwriting a claim is rejected: numbers must not be edited after the
    /// fact (transfer.audit / vatta_4 spirit).
    pub fn report_claim(
        &mut self,
        contract: &str,
        claimed_secs: u64,
        rate_class: RateClass,
    ) -> Result<(), EconomyError> {
        if self
            .claimed_secs
            .insert(contract.to_string(), (claimed_secs, rate_class))
            .is_some()
        {
            return Err(EconomyError::UsageAlreadyRecorded(contract.to_string()));
        }
        self.append(
            "compute_claim",
            &format!(
                "contract {contract}: claimed {claimed_secs}s {:?}",
                rate_class
            ),
        );
        Ok(())
    }

    /// Record the executor's measured usage for a contract
    /// (units.compute.proof: "executor emits a signed usage record per job").
    /// In v1 the "signature" is attested executor identity: the record is
    /// only accepted from the contract's worker — the requester (principal)
    /// may never measure its own claim (self_report_allowed = false).
    /// Re-recording for the same contract is rejected.
    /// Position gate (positions.roles[land_steward]): only the holder of
    /// `land_steward` records usage — the hand that measures is not the hand
    /// that pays.
    pub fn record_usage(&mut self, steward: &str, record: UsageRecord) -> Result<(), EconomyError> {
        if !self.positions_of(steward).contains(&Position::LandSteward) {
            return Err(EconomyError::PositionRequired {
                actor: steward.to_string(),
                position: Position::LandSteward.id().to_string(),
            });
        }
        let escrow = self
            .escrows
            .get(&record.contract)
            .ok_or_else(|| EconomyError::ContractNotFound(record.contract.clone()))?;
        self.require_not_the_requester(steward, &record.contract)?;
        if escrow.worker != record.executor {
            return Err(EconomyError::ExecutorNotWorker {
                executor: record.executor,
                contract: record.contract,
            });
        }
        if self
            .measured
            .insert(record.contract.clone(), record.clone())
            .is_some()
        {
            return Err(EconomyError::UsageAlreadyRecorded(record.contract));
        }
        self.append(
            "compute_recorded",
            &format!(
                "contract {}: executor {} measured {}s {:?} = {} compute_seconds",
                record.contract,
                record.executor,
                record.wall_clock_secs,
                record.rate_class,
                record.compute_seconds()
            ),
        );
        Ok(())
    }

    /// Validate the requester's claim against the executor's record
    /// (units.compute.proof: "mismatch between claimed and measured usage is a
    /// vatta_6 event"). Comparison is on weighted compute_seconds within
    /// `COMPUTE_TOLERANCE_PCT`. Returns the verdict and logs a
    /// `compute_mismatch` event when the claim fails — the vatta_6 evidence.
    /// The claim must be the recorded executor's number when no claim was
    /// filed (validation is only meaningful claim vs record).
    /// Validate a compute claim against the measured usage record
    /// (`record_usage`). Gates, in order: the validating actor must hold the
    /// land_steward office, and must not be the requester of the contract
    /// (spec: `positions.roles[land_steward].requires.not_the_requester` —
    /// an office never validates its own request). Logged (compute_validated
    /// or compute_mismatch).
    pub fn validate_claim(
        &mut self,
        actor: &str,
        contract: &str,
    ) -> Result<ClaimVerdict, EconomyError> {
        self.require_position(actor, Position::LandSteward)?;
        self.require_not_the_requester(actor, contract)?;
        let claim = self
            .claimed_secs
            .get(contract)
            .copied()
            .ok_or_else(|| EconomyError::ContractNotFound(contract.to_string()))?;
        let record = self
            .measured
            .get(contract)
            .ok_or_else(|| EconomyError::ContractNotFound(contract.to_string()))?;
        let claimed_secs = record.compute_seconds() as f64;
        let claim_secs = claim.0 as f64 * claim.1.weight() as f64;
        let delta_pct = if claimed_secs == 0.0 {
            if claim_secs == 0.0 {
                0.0
            } else {
                f64::INFINITY
            }
        } else {
            ((claim_secs - claimed_secs).abs() / claimed_secs) * 100.0
        };
        let verdict = ClaimVerdict {
            contract: contract.to_string(),
            measured_compute_seconds: record.compute_seconds(),
            claimed_compute_seconds: claim_secs as u64,
            delta_pct: if delta_pct.is_infinite() {
                -1.0
            } else {
                delta_pct
            },
            ok: delta_pct <= COMPUTE_TOLERANCE_PCT,
        };
        if verdict.ok {
            self.append(
                "compute_validated",
                &format!(
                    "contract {contract}: claim within tolerance (delta {:.1}%)",
                    delta_pct
                ),
            );
        } else {
            self.append(
                "compute_mismatch",
                &format!(
                    "contract {contract}: claimed {} vs measured {} compute_seconds (delta {:.1}%) — vatta_6 event",
                    verdict.claimed_compute_seconds, verdict.measured_compute_seconds, delta_pct
                ),
            );
        }
        Ok(verdict)
    }

    // ---- dispute filing & arbitration (dispute.*) ---------------------------

    /// Either party files a dispute on an escrow still held
    /// (dispute.filing). Gates: filer must be principal or worker, evidence
    /// must be non-empty (evidence_required), and no open dispute on the
    /// contract. `sla` is human-paced: the engine never auto-rules.
    pub fn file_dispute(
        &mut self,
        contract: &str,
        filer: &str,
        reason: &str,
        evidence: &str,
    ) -> Result<(), EconomyError> {
        let esc = self
            .escrows
            .get(contract)
            .ok_or_else(|| EconomyError::NoEscrow(contract.to_string()))?;
        if filer != esc.principal && filer != esc.worker {
            return Err(EconomyError::NotParty {
                filer: filer.to_string(),
                contract: contract.to_string(),
            });
        }
        if evidence.trim().is_empty() {
            return Err(EconomyError::NoEvidence(contract.to_string()));
        }
        if self.disputes.contains_key(contract) {
            return Err(EconomyError::AlreadyFiled(contract.to_string()));
        }
        self.disputes.insert(
            contract.to_string(),
            Dispute {
                contract: contract.to_string(),
                filer: filer.to_string(),
                reason: reason.to_string(),
                evidence: evidence.to_string(),
            },
        );
        self.append(
            "dispute_filed",
            &format!("{contract}: filed by {filer} — {reason} (panel pending)"),
        );
        Ok(())
    }

    /// The 3-member panel for a dispute (dispute.panel: "3 council members not
    /// involved"): council members in seat order, skipping the parties. Fewer
    /// than 3 eligible -> NoPanel, dispute stays open (sla: absence of a
    /// ruling is not approval).
    pub fn dispute_panel(&self, contract: &str) -> Result<Vec<String>, EconomyError> {
        let esc = self
            .escrows
            .get(contract)
            .ok_or_else(|| EconomyError::NoEscrow(contract.to_string()))?;
        let panel: Vec<String> = self
            .council
            .iter()
            .filter(|m| **m != esc.principal && **m != esc.worker)
            .take(COUNCIL_MIN)
            .cloned()
            .collect();
        if panel.len() < COUNCIL_MIN {
            return Err(EconomyError::NoPanel(contract.to_string()));
        }
        Ok(panel)
    }

    /// The panel rules (dispute.outcomes). Only a sitting council member who
    /// is not a party may rule; the ruling is executed immediately through the
    /// existing escrow functions so every token movement keeps its own audit
    /// entry. Forfeit additionally requires a logged compute_mismatch
    /// (vatta_6) for the contract — proven false reporting only.
    pub fn rule_dispute(
        &mut self,
        contract: &str,
        ruler: &str,
        outcome: DisputeOutcome,
    ) -> Result<(), EconomyError> {
        if !self.council.iter().any(|m| m == ruler) {
            return Err(EconomyError::NotCouncil(ruler.to_string()));
        }
        // Position gate (positions.roles[dispute_arbiter]): a council seat
        // alone is not enough — the ruling hand must be appointed arbiter.
        if !self.positions_of(ruler).contains(&Position::DisputeArbiter) {
            return Err(EconomyError::PositionRequired {
                actor: ruler.to_string(),
                position: Position::DisputeArbiter.id().to_string(),
            });
        }
        let esc = self
            .escrows
            .get(contract)
            .ok_or_else(|| EconomyError::NoEscrow(contract.to_string()))?;
        if ruler == esc.principal || ruler == esc.worker {
            return Err(EconomyError::CouncilMemberInvolved {
                member: ruler.to_string(),
                contract: contract.to_string(),
            });
        }
        let dispute = self
            .disputes
            .get(contract)
            .ok_or_else(|| EconomyError::NoDispute(contract.to_string()))?;
        if dispute.evidence.trim().is_empty() {
            return Err(EconomyError::NoEvidence(contract.to_string()));
        }
        if matches!(outcome, DisputeOutcome::Forfeit)
            && !self
                .log()
                .iter()
                .any(|l| l.kind == "compute_mismatch" && l.detail.contains(contract))
        {
            return Err(EconomyError::OutcomeRequiresMismatch(contract.to_string()));
        }
        self.execute_outcome(contract, outcome)?;
        self.disputes.remove(contract);
        self.append(
            "dispute_ruled",
            &format!("{contract}: {ruler} ruled {outcome:?} (panel case closed)"),
        );
        Ok(())
    }

    /// One appeal to the operator (dispute.appeal: "one appeal; the operator's
    /// decision is final in v1"). The appeal reopens the case even if a panel
    /// already ruled: the operator overrides any outcome. A second appeal on
    /// the same contract is rejected (AppealExhausted).
    pub fn appeal_to_operator(
        &mut self,
        contract: &str,
        appellant: &str,
    ) -> Result<(), EconomyError> {
        if !self.disputes.contains_key(contract) {
            return Err(EconomyError::NoDispute(contract.to_string()));
        }
        if !self.appealed.insert(contract.to_string()) {
            return Err(EconomyError::AppealExhausted(contract.to_string()));
        }
        self.append(
            "dispute_appealed",
            &format!(
                "{contract}: {appellant} appealed to the operator (one appeal, operator final)"
            ),
        );
        Ok(())
    }

    /// The operator's final decision (dispute.review: "the operator's decision
    /// is final and overrides the panel"). Works on an open dispute; the
    /// operator may rule without being on the council.
    pub fn operator_override(
        &mut self,
        contract: &str,
        outcome: DisputeOutcome,
    ) -> Result<(), EconomyError> {
        if !self.disputes.contains_key(contract) {
            return Err(EconomyError::NoDispute(contract.to_string()));
        }
        if matches!(outcome, DisputeOutcome::Forfeit)
            && !self
                .log()
                .iter()
                .any(|l| l.kind == "compute_mismatch" && l.detail.contains(contract))
        {
            return Err(EconomyError::OutcomeRequiresMismatch(contract.to_string()));
        }
        self.execute_outcome(contract, outcome)?;
        self.disputes.remove(contract);
        self.append(
            "operator_override",
            &format!("{contract}: operator ruled {outcome:?} (final in v1)"),
        );
        Ok(())
    }

    pub fn dispute(&self, contract: &str) -> Option<&Dispute> {
        self.disputes.get(contract)
    }

    // ---- elders (qualified but not seated) -----------------------------------

    /// Grant elder standing (advisory or veto). Gates: full council
    /// qualification (the same seven-vatta bar, cross-validation included) and
    /// NOT on the council — an elder is a qualified agent standing apart from
    /// the throne, not a second office on it. Logged.
    pub fn appoint_elder(&mut self, id: &str, role: ElderRole) -> Result<(), EconomyError> {
        if !self.agents.contains_key(id) {
            return Err(EconomyError::NotRegistered(id.to_string()));
        }
        let fails = self.qualification_fails(id, true);
        if !fails.is_empty() {
            return Err(EconomyError::ElderNotQualified(format!(
                "{id}: {}",
                fails.join("; ")
            )));
        }
        if self.council.iter().any(|m| m == id) {
            return Err(EconomyError::ElderOnCouncil(id.to_string()));
        }
        self.elders.insert(id.to_string(), role);
        self.append(
            "elder_appointed",
            &format!("{id} elder ({:?}) — qualified, not seated", role),
        );
        Ok(())
    }

    /// Remove elder standing. Logged only if it was actually held.
    pub fn revoke_elder(&mut self, id: &str) {
        if self.elders.remove(id).is_some() {
            self.append("elder_revoked", &format!("{id} no longer elder"));
        }
    }

    pub fn elder_role(&self, id: &str) -> Option<ElderRole> {
        self.elders.get(id).copied()
    }

    /// An elder's veto on a dispute they are not a party of (the standing the
    /// throne must respect). It does NOT rule and does NOT consume the
    /// parties' own operator appeal: the veto only marks the case as
    /// escalated to the operator (dispute.review) so the operator can
    /// override with `operator_override`. The dispute stays open either way —
    /// absence of a ruling is never approval.
    pub fn elder_veto(&mut self, contract: &str, elder: &str) -> Result<(), EconomyError> {
        if self.elder_role(elder) != Some(ElderRole::Veto) {
            return Err(EconomyError::NotElder(elder.to_string()));
        }
        self.require_position(elder, Position::ElderVeto)?;
        let esc = self
            .escrows
            .get(contract)
            .ok_or_else(|| EconomyError::NoEscrow(contract.to_string()))?;
        if elder == esc.principal || elder == esc.worker {
            return Err(EconomyError::ElderInvolved {
                elder: elder.to_string(),
                contract: contract.to_string(),
            });
        }
        if !self.disputes.contains_key(contract) {
            return Err(EconomyError::NoDispute(contract.to_string()));
        }
        self.append(
            "elder_veto",
            &format!(
                "{contract}: elder {elder} vetoed the panel ruling — escalated to the operator (dispute.review)"
            ),
        );
        Ok(())
    }

    // ---- positions: the city's offices --------------------------------------

    /// An office may act only when someone actually holds it
    /// (spec/Economy-Protocol.json positions.roles[].engine_hook).
    fn require_position(&self, actor: &str, position: Position) -> Result<(), EconomyError> {
        if self.positions_of(actor).contains(&position) {
            Ok(())
        } else {
            Err(EconomyError::PositionRequired {
                actor: actor.to_string(),
                position: position.id().to_string(),
            })
        }
    }

    /// positions.roles[land_steward].requires.not_the_requester: the office may
    /// never record or validate its own request.
    fn require_not_the_requester(&self, actor: &str, contract: &str) -> Result<(), EconomyError> {
        let requester = self.escrows.get(contract).map(|e| e.principal.clone());
        if requester.as_deref() == Some(actor) {
            Err(EconomyError::NotTheRequester {
                actor: actor.to_string(),
                contract: contract.to_string(),
            })
        } else {
            Ok(())
        }
    }

    /// Take an office (spec: `positions`). Every office is revocable and none
    /// of them carries an operator power: `treasury_keeper` returns
    /// `PositionOperatorOnly` for an agent. Gates, in order: operator-only,
    /// registered, not suspended, not already held, no conflicting standing,
    /// council seat where the office needs one, elder standing where it needs
    /// one, and full qualification (cross-validation included) for the rest.
    /// Logged (vatta_4).
    pub fn appoint_position(&mut self, id: &str, position: Position) -> Result<(), EconomyError> {
        if position.holder_class() == HolderClass::Operator {
            return Err(EconomyError::PositionOperatorOnly(
                position.id().to_string(),
            ));
        }
        let Some(agent) = self.agents.get(id) else {
            return Err(EconomyError::NotRegistered(id.to_string()));
        };
        if agent.is_suspended() {
            return Err(EconomyError::Suspended(id.to_string()));
        }
        let held = self.positions.get(id).cloned().unwrap_or_default();
        if held.contains(&position) {
            return Err(EconomyError::PositionAlreadyHeld {
                agent: id.to_string(),
                position: position.id().to_string(),
            });
        }
        // One elder standing per agent: advisory and veto never both.
        if let Some(role) = position.elder_role() {
            let other = position_other_elder(role);
            if held.contains(&other) {
                return Err(EconomyError::PositionConflict {
                    agent: id.to_string(),
                    first: other.id().to_string(),
                    second: position.id().to_string(),
                });
            }
        }
        if position.needs_council_seat() && !self.council.iter().any(|m| m == id) {
            return Err(EconomyError::NotCouncil(id.to_string()));
        }
        if let Some(role) = position.elder_role() {
            if self.elder_role(id) != Some(role) {
                return Err(EconomyError::NotElder(id.to_string()));
            }
        } else {
            let fails = self.qualification_fails(id, true);
            if !fails.is_empty() {
                return Err(EconomyError::NotQualified(format!(
                    "{id}: {}",
                    fails.join("; ")
                )));
            }
        }
        self.positions
            .entry(id.to_string())
            .or_default()
            .push(position);
        self.append(
            "position_appointed",
            &format!(
                "{id} takes {} ({}) — revocable, no cap power",
                position.id(),
                position.name_th()
            ),
        );
        Ok(())
    }

    /// Give up an office. Returns whether it was actually held; logged only
    /// when it was (the log never records a removal that did not happen).
    pub fn vacate_position(&mut self, id: &str, position: Position) -> bool {
        let Some(held) = self.positions.get_mut(id) else {
            return false;
        };
        let before = held.len();
        held.retain(|p| *p != position);
        let removed = held.len() < before;
        if self.positions.get(id).is_some_and(|v| v.is_empty()) {
            self.positions.remove(id);
        }
        if removed {
            self.append(
                "position_vacated",
                &format!("{id} gives up {} ({})", position.id(), position.name_th()),
            );
        }
        removed
    }

    /// Offices one agent holds (empty slice when it holds none).
    pub fn positions_of(&self, id: &str) -> &[Position] {
        self.positions.get(id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Everyone holding one office, sorted for a deterministic report.
    pub fn holders(&self, position: Position) -> Vec<String> {
        let mut out: Vec<String> = self
            .positions
            .iter()
            .filter(|(_, held)| held.contains(&position))
            .map(|(id, _)| id.clone())
            .collect();
        out.sort();
        out
    }

    /// Re-evaluate every office against current standing and strip the ones
    /// that lapsed — governance.degradation: no grandfathering, the seat is
    /// lost the moment qualification lapses. Returns what was taken away.
    pub fn revalidate_positions(&mut self) -> Vec<(String, Position)> {
        let mut lost: Vec<(String, Position)> = Vec::new();
        for (agent, held) in self.positions.iter() {
            let fails = self.qualification_fails(agent, true);
            let seated = self.council.iter().any(|m| m == agent);
            for p in held {
                let lapsed = match p.elder_role() {
                    Some(role) => self.elder_role(agent) != Some(role),
                    None if p.needs_council_seat() => !seated,
                    None => !fails.is_empty(),
                };
                if lapsed {
                    lost.push((agent.clone(), *p));
                }
            }
        }
        lost.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.id().cmp(b.1.id())));
        for (agent, p) in &lost {
            if let Some(held) = self.positions.get_mut(agent) {
                held.retain(|x| x != p);
            }
            self.append(
                "position_revoked",
                &format!(
                    "{agent} lost {} — standing lapsed, no grandfathering (governance.degradation)",
                    p.id()
                ),
            );
        }
        self.positions.retain(|_, v| !v.is_empty());
        lost
    }

    /// Map one outcome onto the escrow mechanics (accept=release,
    /// refund=refund, split=escrow_split, forfeit=escrow_forfeit) — reuse so
    /// the audit trail stays one chain (transfer.audit).
    fn execute_outcome(
        &mut self,
        contract: &str,
        outcome: DisputeOutcome,
    ) -> Result<(), EconomyError> {
        match outcome {
            DisputeOutcome::Accept => self.escrow_release(contract),
            DisputeOutcome::Refund => self.escrow_refund(contract),
            DisputeOutcome::Split(worker_share) => self.escrow_split(contract, worker_share),
            DisputeOutcome::Forfeit => self.escrow_forfeit(contract),
        }
    }

    // ---- internals -----------------------------------------------------------

    fn take_escrow(&mut self, contract_id: &str) -> Result<Escrow, EconomyError> {
        self.escrows
            .remove(contract_id)
            .ok_or_else(|| EconomyError::NoEscrow(contract_id.to_string()))
    }

    fn append(&mut self, kind: &str, detail: &str) {
        self.log.push(LogEntry {
            seq: self.log.len() as u64 + 1,
            kind: kind.to_string(),
            detail: detail.to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn funded() -> EconomyEngine {
        // Human money in the vault is what makes issuance possible at all
        // (reserve.backing_gate): token comes out of the treasury, never out of
        // thin air. Tests that do not care about the reserve use this.
        EconomyEngine::with_reserve(100_000)
    }

    fn engine_with_agents(ids: &[&str]) -> EconomyEngine {
        // Register with a small allocation so transfers and escrows stay readable.
        let mut e = funded();
        for id in ids {
            e.register_with_allocation(id, 500).unwrap();
        }
        e
    }

    #[test]
    fn register_mints_the_initial_allocation() {
        let mut e = funded();
        e.register("a").unwrap();
        assert_eq!(e.balance("a"), Some(INITIAL_ALLOCATION_PER_AGENT));
        assert_eq!(e.supply(), INITIAL_ALLOCATION_PER_AGENT);
    }

    #[test]
    fn transfer_is_atomic_double_entry() {
        let mut e = engine_with_agents(&["a", "b"]);
        e.transfer("a", "b", 300).unwrap();
        assert_eq!(e.balance("a"), Some(200));
        assert_eq!(e.balance("b"), Some(800));
        // supply is unchanged: transfers are zero-sum within the agent set
        assert_eq!(e.supply(), 1000);
    }

    #[test]
    fn transfer_rejects_insufficient_balance_without_mutation() {
        let mut e = engine_with_agents(&["a", "b"]);
        let err = e.transfer("a", "b", 5000).unwrap_err();
        assert!(matches!(err, EconomyError::InsufficientBalance { .. }));
        // nothing moved
        assert_eq!(e.balance("a"), Some(500));
        assert_eq!(e.balance("b"), Some(500));
    }

    #[test]
    fn agents_can_never_mint() {
        let mut e = engine_with_agents(&["a"]);
        let err = e.mint(false, "a", 100).unwrap_err();
        assert!(matches!(err, EconomyError::NotFoundation));
        assert_eq!(e.balance("a"), Some(500));
    }

    #[test]
    fn a_balance_may_grow_past_the_initial_allocation() {
        let mut e = funded();
        e.register("a").unwrap(); // 1000 initial allocation (not a ceiling)
        e.register_with_allocation("b", 500).unwrap();
        // the receiver has no ceiling: 500 + 600 = 1100 > 1000 and it is allowed
        e.transfer("a", "b", 600).unwrap();
        assert_eq!(e.balance("a"), Some(400));
        assert_eq!(e.balance("b"), Some(1100));
        assert_eq!(e.supply(), 1500); // zero-sum: no token was minted
    }

    #[test]
    fn suspended_agent_cannot_send_or_receive() {
        let mut e = engine_with_agents(&["a", "b"]);
        e.agents.get_mut("b").unwrap().ring = 3;
        assert!(matches!(
            e.transfer("a", "b", 10).unwrap_err(),
            EconomyError::Suspended(_)
        ));
        e.agents.get_mut("a").unwrap().ring = 3;
        assert!(matches!(
            e.transfer("a", "b", 10).unwrap_err(),
            EconomyError::Suspended(_)
        ));
    }

    // ---- gift transfer & remittance (v0.4) ---------------------------------

    fn remittance_engine() -> EconomyEngine {
        let mut e = engine_with_agents(&["agent", "acme_org", "founder"]);
        e.bind_remittance_payees("acme_org", "founder").unwrap();
        e
    }

    #[test]
    fn gift_transfer_needs_no_contract_and_is_atomic() {
        let mut e = engine_with_agents(&["a", "b"]);
        let supply = e.supply();
        e.transfer_gift("a", "b", 300).unwrap();
        assert_eq!(e.balance("a"), Some(200));
        assert_eq!(e.balance("b"), Some(800));
        assert_eq!(e.supply(), supply); // zero-sum: a gift is not an issuance
        assert!(e.completed_contracts.is_empty()); // no work_contract attached
        assert!(e.escrows.is_empty()); // and no escrow hold either
        assert!(e.log().iter().any(|l| l.kind == "transfer.gift"));
    }

    #[test]
    fn gift_transfer_rejects_zero_amount() {
        let mut e = engine_with_agents(&["a", "b"]);
        assert!(matches!(
            e.transfer_gift("a", "b", 0).unwrap_err(),
            EconomyError::ZeroAmount
        ));
        assert_eq!(e.balance("a"), Some(500));
    }

    #[test]
    fn gift_transfer_has_no_ceiling_but_still_obeys_ring() {
        let mut e = funded();
        e.register("a").unwrap(); // 1000
        e.register_with_allocation("b", 500).unwrap();
        // a gift of 600 pushes b to 1100 — past its initial allocation, and legal
        e.transfer_gift("a", "b", 600).unwrap();
        assert_eq!(e.balance("a"), Some(400));
        assert_eq!(e.balance("b"), Some(1100));
        e.agents.get_mut("a").unwrap().ring = 3;
        assert!(matches!(
            e.transfer_gift("a", "b", 10).unwrap_err(),
            EconomyError::Suspended(_)
        ));
    }

    #[test]
    fn remittance_payees_must_be_registered_and_distinct() {
        let mut e = engine_with_agents(&["acme_org"]);
        assert!(matches!(
            e.bind_remittance_payees("acme_org", "nobody").unwrap_err(),
            EconomyError::NotRegistered(_)
        ));
        e.register_with_allocation("founder", 100).unwrap();
        // the two destinations are never merged (remittance.rules[3])
        assert!(matches!(
            e.bind_remittance_payees("acme_org", "acme_org")
                .unwrap_err(),
            EconomyError::RemittancePayeesMerged(_)
        ));
        assert_eq!(e.remittance_payees(), None);
    }

    #[test]
    fn remit_without_bound_payees_is_rejected() {
        let mut e = engine_with_agents(&["agent", "acme_org"]);
        assert!(matches!(
            e.remit_vatta_1("agent", 10).unwrap_err(),
            EconomyError::RemittancePayeesNotBound
        ));
        assert!(matches!(
            e.remit("agent", "acme_org", 10).unwrap_err(),
            EconomyError::RemittancePayeesNotBound
        ));
        assert_eq!(e.balance("agent"), Some(500));
    }

    #[test]
    fn remit_to_a_non_payee_is_rejected() {
        let mut e = remittance_engine();
        e.register_with_allocation("outsider", 100).unwrap();
        assert!(matches!(
            e.remit("agent", "outsider", 10).unwrap_err(),
            EconomyError::NotARemittancePayee(_)
        ));
        assert_eq!(e.balance("outsider"), Some(100));
        assert_eq!(e.remittance_status("agent").vatta_1, 0);
    }

    #[test]
    fn remit_vatta_1_and_vatta_2_hit_different_payees() {
        let mut e = remittance_engine();
        e.remit_vatta_1("agent", 100).unwrap();
        e.remit_vatta_2("agent", 40).unwrap();
        // item 1 goes to the organization, item 2 to the person
        assert_eq!(e.balance("acme_org"), Some(600));
        assert_eq!(e.balance("founder"), Some(540));
        assert_eq!(e.balance("agent"), Some(360));
        let st = e.remittance_status("agent");
        assert_eq!((st.vatta_1, st.vatta_2), (100, 40));
        assert!(st.both_paid());
    }

    #[test]
    fn paying_only_one_vatta_leaves_the_other_unmeasured() {
        let mut e = remittance_engine();
        e.remit_vatta_2("agent", 25).unwrap();
        let st = e.remittance_status("agent");
        assert_eq!(st.vatta_1, 0);
        assert_eq!(st.vatta_2, 25);
        assert!(!st.both_paid());
        // the org received nothing this round
        assert_eq!(e.balance("acme_org"), Some(500));
        let entry = e
            .log()
            .iter()
            .find(|l| l.kind == "remittance.vatta_2")
            .unwrap();
        assert!(entry.detail.contains("city_founder_human"));
        assert!(!e.log().iter().any(|l| l.kind == "remittance.vatta_1"));
    }

    #[test]
    fn remittance_is_a_gift_not_a_work_contract() {
        let mut e = remittance_engine();
        let supply = e.supply();
        e.remit_vatta_1("agent", 50).unwrap();
        assert!(e.completed_contracts.is_empty());
        assert!(e.escrows.is_empty());
        assert_eq!(e.held_total("agent"), 0);
        assert_eq!(e.supply(), supply); // no mint: remittance is zero-sum
        assert!(e.log().iter().any(|l| l.kind == "transfer.gift"));
    }

    #[test]
    fn remittance_does_not_touch_ring_or_scores() {
        let mut e = remittance_engine();
        let scores = Scores {
            vatta: [0.9; 7],
            ..Scores::default()
        };
        e.set_scores("agent", scores).unwrap();
        let scores_before = e.scores.get("agent").cloned();
        let ring_before = e.agents.get("agent").unwrap().ring;
        e.remit_vatta_1("agent", 10).unwrap();
        e.remit_vatta_2("agent", 10).unwrap();
        // paying buys no privilege: ring and the cetasika vector are unchanged
        assert_eq!(e.agents.get("agent").unwrap().ring, ring_before);
        assert_eq!(e.scores.get("agent").cloned(), scores_before);
    }

    #[test]
    fn remittance_cannot_exceed_the_senders_balance() {
        let mut e = funded();
        e.register("agent").unwrap(); // 1000
        e.register_with_allocation("acme_org", 500).unwrap();
        e.register_with_allocation("founder", 500).unwrap();
        e.bind_remittance_payees("acme_org", "founder").unwrap();
        // more than the sender owns: nothing moves, nothing is counted
        assert!(matches!(
            e.remit_vatta_1("agent", 5000).unwrap_err(),
            EconomyError::InsufficientBalance { .. }
        ));
        assert_eq!(e.balance("agent"), Some(INITIAL_ALLOCATION_PER_AGENT));
        assert_eq!(e.remittance_status("agent").vatta_1, 0);
        // within the sender's balance: the receiver has no ceiling, so it lands
        e.remit_vatta_1("agent", 600).unwrap();
        assert_eq!(e.balance("acme_org"), Some(1100));
        assert_eq!(e.balance("agent"), Some(400));
        assert_eq!(e.remittance_status("agent").vatta_1, 600);
        assert_eq!(e.supply(), 2000); // never minted by a remittance
    }

    #[test]
    fn escrow_hold_respects_20_percent_ceiling() {
        let mut e = engine_with_agents(&["p", "w"]); // p holds 500
                                                     // ceiling = 20% of the principal's available balance (500) = 100
        e.escrow_hold("c1", "p", "w", 100).unwrap();
        // the first hold lowers the available balance to 400, so the ceiling of the
        // next contract is 80 — it tracks what the principal actually holds
        let err = e.escrow_hold("c2", "p", "w", 200).unwrap_err();
        assert!(matches!(
            err,
            EconomyError::EscrowCeilingExceeded { ceiling: 80, .. }
        ));
    }

    #[test]
    fn a_bigger_balance_raises_the_escrow_ceiling() {
        let mut e = funded();
        e.register("p").unwrap(); // 1000
        e.register("w").unwrap();
        e.register("rich").unwrap();
        e.transfer("rich", "p", 1000).unwrap(); // p now holds 2000, no cap in the way
        assert_eq!(e.balance("p"), Some(2000));
        // 20% of 2000 = 400, twice the ceiling a 1000 balance would give
        e.escrow_hold("c1", "p", "w", 400).unwrap();
    }

    #[test]
    fn escrow_release_moves_tokens_to_worker() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.escrow_hold("c1", "p", "w", 100).unwrap();
        assert_eq!(e.balance("p"), Some(500)); // still owned by principal
        e.escrow_release("c1").unwrap();
        assert_eq!(e.balance("w"), Some(600));
    }

    #[test]
    fn escrow_timeout_refunds_principal() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.escrow_hold("c1", "p", "w", 100).unwrap();
        e.escrow_refund("c1").unwrap();
        assert_eq!(e.balance("w"), Some(500)); // worker keeps nothing
        assert_eq!(e.held_total("p"), 0);
    }

    #[test]
    fn escrow_split_requires_exact_proportions() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.escrow_hold("c1", "p", "w", 100).unwrap();
        let err = e.escrow_split("c1", 150).unwrap_err();
        assert!(matches!(err, EconomyError::InvalidSplit { .. }));
        // a failed split leaves the hold in place
        assert_eq!(e.held_total("p"), 100);
        e.escrow_split("c1", 60).unwrap();
        assert_eq!(e.balance("w"), Some(560));
    }

    #[test]
    fn escrow_forfeit_burns_tokens() {
        let mut e = engine_with_agents(&["p", "w"]);
        let supply_before = e.supply();
        e.escrow_hold("c1", "p", "w", 100).unwrap();
        e.escrow_forfeit("c1").unwrap();
        assert_eq!(e.burned(), 100);
        assert_eq!(e.supply(), supply_before - 100);
    }

    #[test]
    fn audit_log_is_append_only_and_sequential() {
        let mut e = engine_with_agents(&["a", "b"]);
        e.transfer("a", "b", 10).unwrap();
        let log = e.log();
        assert_eq!(log.len(), 3); // register a, register b, transfer
        assert_eq!(log[0].seq, 1);
        assert_eq!(log[2].seq, 3);
        assert_eq!(log[2].kind, "transfer");
    }

    #[test]
    fn flush_log_jsonl_writes_all_entries_as_json_lines() {
        let dir = std::env::temp_dir().join(format!("cyab_flush_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("audit.jsonl");
        let mut e = engine_with_agents(&["a", "b"]);
        e.transfer("a", "b", 10).unwrap();
        let n = e.flush_log_jsonl(&path).unwrap();
        assert_eq!(n, 3); // register a, register b, transfer
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        let first: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(first["seq"], 1);
        assert_eq!(first["kind"], "register");
        assert!(first["detail"].is_string());
        let third: serde_json::Value = serde_json::from_str(lines[2]).unwrap();
        assert_eq!(third["seq"], 3);
        assert_eq!(third["kind"], "transfer");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn flush_log_jsonl_is_append_only_on_repeat() {
        let dir = std::env::temp_dir().join(format!("cyab_flush2_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("audit.jsonl");
        let mut e = engine_with_agents(&["a"]);
        e.flush_log_jsonl(&path).unwrap();
        // new event after first flush -> only the new line is appended
        e.mint(true, "a", 100).unwrap();
        let n = e.flush_log_jsonl(&path).unwrap();
        assert_eq!(n, 1);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 2); // no duplicate of earlier lines
                                             // flushing with nothing new writes nothing but stays Ok
        assert_eq!(e.flush_log_jsonl(&path).unwrap(), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn flush_log_jsonl_escapes_quotes_and_backslashes() {
        let dir = std::env::temp_dir().join(format!("cyab_flush3_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("audit.jsonl");
        let mut e = engine_with_agents(&["a"]);
        // mint detail contains agent id; ids with quotes/backslash must survive round-trip
        e.append("probe", "say \"hi\" \\ path");
        e.flush_log_jsonl(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let line = text.lines().last().unwrap();
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(v["detail"], "say \"hi\" \\ path");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fresh_engine_continues_existing_file_without_rewriting() {
        let dir = std::env::temp_dir().join(format!("cyab_flush4_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("audit.jsonl");
        // run 1: two entries on disk
        let mut e1 = engine_with_agents(&["a", "b"]);
        e1.flush_log_jsonl(&path).unwrap();
        let run1 = std::fs::read_to_string(&path).unwrap();
        // run 2: brand-new engine (cursor 0) appends to the same file
        let mut e2 = engine_with_agents(&["a", "b"]);
        e2.transfer("a", "b", 10).unwrap();
        let n = e2.flush_log_jsonl(&path).unwrap();
        assert_eq!(n, 1); // only the new transfer line
        let run2 = std::fs::read_to_string(&path).unwrap();
        // existing lines are untouched, new line continues after them
        assert!(run2.starts_with(&run1));
        assert_eq!(run2.lines().count(), run1.lines().count() + 1);
        let last: serde_json::Value = serde_json::from_str(run2.lines().last().unwrap()).unwrap();
        assert_eq!(last["seq"], 3); // seq continues the new engine's own log
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn escrow_hold_reduces_available_balance() {
        let mut e = funded();
        e.register_with_allocation("p", 1000).unwrap();
        e.register_with_allocation("w", 500).unwrap();
        e.escrow_hold("c1", "p", "w", 200).unwrap();
        // available = 1000 - 200 held = 800; a transfer of 900 must fail
        let err = e.transfer("p", "w", 900).unwrap_err();
        assert!(matches!(
            err,
            EconomyError::InsufficientBalance { have: 800, .. }
        ));
    }

    // ---- governance tests ------------------------------------------------------

    fn good_scores() -> Scores {
        Scores {
            indra: 0.9,
            vatta: [0.9; 7],
            forfeit_pending: false,
            cap_violation_ever: false,
        }
    }

    fn engine_qualified_agents(ids: &[&str]) -> EconomyEngine {
        let mut e = engine_with_agents(ids);
        for id in ids {
            e.set_scores(id, good_scores()).unwrap();
        }
        e
    }

    #[test]
    fn indra_is_recomputed_from_vatta_array() {
        // A Scores with a lying `indra` field still gets the harmonic mean of
        // the vatta array — the caller cannot decouple the two.
        let s = Scores {
            indra: 0.99,
            vatta: [0.9; 7],
            ..Default::default()
        };
        assert!((s.indra_recomputed() - 0.9).abs() < 1e-9);
    }

    #[test]
    fn qualified_agent_passes_all_gates() {
        let e = engine_qualified_agents(&["a", "b", "c"]);
        for id in ["a", "b", "c"] {
            assert!(e.qualification_fails(id, true).is_empty(), "{id}");
        }
    }

    #[test]
    fn per_vatta_floor_gate_rejects_a_lopsided_profile() {
        let mut e = engine_qualified_agents(&["a"]);
        // vatta_6 below 0.8 fails even though indra might look fine
        let mut bad = good_scores();
        bad.vatta[5] = 0.7;
        e.set_scores("a", bad).unwrap();
        let fails = e.qualification_fails("a", true);
        assert!(fails.iter().any(|f| f.contains("vatta_6")), "{fails:?}");
    }

    #[test]
    fn ring_above_one_disqualifies_from_council() {
        let mut e = engine_qualified_agents(&["a"]);
        e.agents.get_mut("a").unwrap().ring = 2;
        let fails = e.qualification_fails("a", true);
        assert!(fails.iter().any(|f| f.contains("ring 2")), "{fails:?}");
    }

    #[test]
    fn cap_violation_is_lifetime_disqualification() {
        let mut e = engine_qualified_agents(&["a"]);
        let mut bad = good_scores();
        bad.cap_violation_ever = true;
        e.set_scores("a", bad).unwrap();
        let fails = e.qualification_fails("a", true);
        assert!(fails.iter().any(|f| f.contains("lifetime")), "{fails:?}");
    }

    #[test]
    fn uncorroborated_vatta_2_vatta_6_stays_eligible_to_transact_but_not_to_govern() {
        let mut e = engine_qualified_agents(&["a", "b"]);
        // cross_validated = false -> not qualified for council...
        assert!(!e.qualification_fails("a", false).is_empty());
        // ...but still eligible to transact (nothing suspends the agent)
        e.transfer("a", "b", 10).unwrap();
        assert_eq!(e.balance("b"), Some(510));
    }

    #[test]
    fn collusion_flag_suspends_candidacy_and_is_reversible() {
        let mut e = engine_qualified_agents(&["a"]);
        assert!(e.flag_collusion("a"));
        let fails = e.qualification_fails("a", true);
        assert!(fails.iter().any(|f| f.contains("collusion-flagged")));
        assert!(e.is_collusion_flagged("a"));
        // every flag is logged (anti_collusion.reciprocity_graph.audit)
        assert!(e.log().iter().any(|l| l.kind == "collusion_flag"));
        // reversible: operator review lifts it
        e.clear_collusion_flag("a");
        assert!(!e.is_collusion_flagged("a"));
        assert!(e.qualification_fails("a", true).is_empty());
    }

    #[test]
    fn cycle_flag_catches_mutual_attestation_without_a_contract() {
        let mut e = engine_qualified_agents(&["c", "d"]);
        e.attest("c", "d").unwrap();
        e.attest("d", "c").unwrap();
        let flagged = e.flag_cycles();
        assert!(flagged.contains(&"c".to_string()));
        assert!(flagged.contains(&"d".to_string()));
        assert!(e.is_collusion_flagged("c"));
    }

    #[test]
    fn cycle_flag_does_not_fire_when_a_real_contract_exists() {
        let mut e = engine_qualified_agents(&["a", "e"]);
        e.attest("a", "e").unwrap();
        e.attest("e", "a").unwrap();
        e.record_contract("a", "e").unwrap();
        assert!(e.flag_cycles().is_empty());
        assert!(!e.is_collusion_flagged("a"));
    }

    #[test]
    fn density_flag_fires_when_a_pair_exceeds_twice_the_median() {
        let mut e = engine_qualified_agents(&["a", "b", "x", "y", "w", "z"]);
        // pair counts: (x,y)=1, (w,z)=1, (a,b)=4 -> sorted [1,1,4], median 1;
        // 4 > 2x median -> (a,b) flagged, the normal pairs are not
        e.attest("x", "y").unwrap();
        e.attest("w", "z").unwrap();
        e.attest("a", "b").unwrap();
        e.attest("a", "b").unwrap();
        e.attest("a", "b").unwrap();
        e.attest("a", "b").unwrap();
        let flagged = e.flag_density();
        assert!(flagged.contains(&"a".to_string()));
        assert!(flagged.contains(&"b".to_string()));
        assert!(!e.is_collusion_flagged("x"));
    }

    #[test]
    fn freshness_flag_catches_back_to_back_new_agents_attesting_each_other() {
        let mut e = engine_qualified_agents(&["f1", "f2"]);
        e.attest("f1", "f2").unwrap();
        assert_eq!(e.flag_freshness().len(), 1);
        assert!(e.is_collusion_flagged("f1"));
    }

    #[test]
    fn elect_council_selects_only_qualified_candidates() {
        let mut e = engine_qualified_agents(&["a", "b", "c"]);
        // "d" is registered but has no scores -> must be filtered out
        e.register_with_allocation("d", 100).unwrap();
        let elected = e
            .elect_council(&["a".into(), "b".into(), "c".into(), "d".into()])
            .unwrap();
        assert_eq!(elected.len(), 3);
        assert!(!elected.iter().any(|m| m == "d"));
        assert_eq!(e.council().len(), 3);
        assert!(e.log().iter().any(|l| l.kind == "council_elected"));
    }

    #[test]
    fn elect_council_rejects_size_outside_3_to_7() {
        let mut e = engine_qualified_agents(&["a", "b"]);
        let err = e.elect_council(&["a".into(), "b".into()]).unwrap_err();
        assert!(matches!(err, EconomyError::CouncilSize(2)));
        assert!(e.council().is_empty()); // the failed election leaves no stale council
    }

    #[test]
    fn rolling_re_election_drops_a_member_the_moment_qualification_lapses() {
        let mut e = engine_qualified_agents(&["a", "b", "c"]);
        e.elect_council(&["a".into(), "b".into(), "c".into()])
            .unwrap();
        assert_eq!(e.council().len(), 3);
        // b's ring drops (extra_trigger) -> next election no longer seats b
        e.agents.get_mut("b").unwrap().ring = 2;
        let elected = e
            .elect_council(&["a".into(), "b".into(), "c".into()])
            .unwrap_err();
        // only a and c still qualify -> size 2 is below the council minimum
        assert!(matches!(elected, EconomyError::CouncilSize(2)));
    }

    #[test]
    fn scores_cannot_be_set_for_an_unregistered_agent() {
        let mut e = funded();
        assert!(matches!(
            e.set_scores("ghost", good_scores()).unwrap_err(),
            EconomyError::NotRegistered(_)
        ));
    }

    // ---- elders (qualified but not seated) -----------------------------------

    #[test]
    fn elder_must_qualify_and_not_sit_on_the_council() {
        let mut e = engine_qualified_agents(&["e1"]);
        e.appoint_elder("e1", ElderRole::Veto).unwrap();
        e.appoint_position("e1", Position::ElderVeto).unwrap();
        assert_eq!(e.elder_role("e1"), Some(ElderRole::Veto));
        // unqualified agent cannot be appointed
        e.set_scores("ghost", good_scores()).unwrap_err();
        let mut e2 = engine_qualified_agents(&["e2", "f1"]);
        let mut weak = good_scores();
        weak.vatta[5] = 0.5; // vatta_6 below floor
        e2.set_scores("e2", weak).unwrap();
        assert!(matches!(
            e2.appoint_elder("e2", ElderRole::Veto).unwrap_err(),
            EconomyError::ElderNotQualified(_)
        ));
        // a council member cannot hold elder standing at the same time
        let mut e3 = engine_qualified_agents(&["e3", "g1", "g2"]);
        e3.elect_council(&["e3".into(), "g1".into(), "g2".into()])
            .unwrap();
        assert!(matches!(
            e3.appoint_elder("e3", ElderRole::Advisory).unwrap_err(),
            EconomyError::ElderOnCouncil(_)
        ));
    }

    #[test]
    fn advisory_elder_cannot_veto() {
        let mut e = engine_with_agents(&["ad", "p", "w"]);
        e.set_scores("ad", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.file_dispute("c1", "p", "work not delivered", "usage records attached")
            .unwrap();
        e.appoint_elder("ad", ElderRole::Advisory).unwrap();
        assert!(matches!(
            e.elder_veto("c1", "ad").unwrap_err(),
            EconomyError::NotElder(_)
        ));
    }

    #[test]
    fn veto_requires_open_dispute_and_non_party() {
        let mut e = engine_with_agents(&["ev", "p", "w"]);
        e.set_scores("ev", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.appoint_elder("ev", ElderRole::Veto).unwrap();
        e.appoint_position("ev", Position::ElderVeto).unwrap();
        // no dispute filed yet -> veto fails
        assert!(matches!(
            e.elder_veto("c1", "ev").unwrap_err(),
            EconomyError::NoDispute(_)
        ));
        e.file_dispute("c1", "w", "payment wrong", "delivery artifacts attached")
            .unwrap();
        // an elder who IS a party of the contract cannot veto
        let mut e2 = engine_with_agents(&["p", "w"]);
        e2.set_scores("w", good_scores()).unwrap();
        e2.escrow_hold("c2", "p", "w", 50).unwrap();
        e2.file_dispute("c2", "p", "late delivery", "usage records attached")
            .unwrap();
        e2.appoint_elder("w", ElderRole::Veto).unwrap();
        e2.appoint_position("w", Position::ElderVeto).unwrap();
        assert!(matches!(
            e2.elder_veto("c2", "w").unwrap_err(),
            EconomyError::ElderInvolved { .. }
        ));
        // a valid veto does not close the dispute (absence of ruling is
        // never approval) and does not consume the parties' own appeal
        e.elder_veto("c1", "ev").unwrap();
        assert!(e.dispute("c1").is_some());
        e.appeal_to_operator("c1", "w").unwrap(); // parties' own appeal still available
    }

    #[test]
    fn veto_escalates_and_operator_still_decides() {
        let mut e = engine_with_agents(&["ev", "p", "w"]);
        e.set_scores("ev", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.file_dispute("c1", "p", "work not delivered", "usage records attached")
            .unwrap();
        e.appoint_elder("ev", ElderRole::Veto).unwrap();
        e.appoint_position("ev", Position::ElderVeto).unwrap();
        e.elder_veto("c1", "ev").unwrap();
        assert!(e.log().iter().any(|l| l.kind == "elder_veto"));
        // the operator (not the elder) makes the final ruling
        e.operator_override("c1", DisputeOutcome::Accept).unwrap();
        assert_eq!(e.balance("w"), Some(550));
        assert!(e.dispute("c1").is_none());
        assert!(e.log().iter().any(|l| l.kind == "operator_override"));
    }

    #[test]
    fn revoke_elder_removes_the_status() {
        let mut e = engine_with_agents(&["ev", "p", "w"]);
        e.set_scores("ev", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.file_dispute("c1", "p", "work not delivered", "usage records attached")
            .unwrap();
        e.appoint_elder("ev", ElderRole::Veto).unwrap();
        e.appoint_position("ev", Position::ElderVeto).unwrap();
        e.revoke_elder("ev");
        assert_eq!(e.elder_role("ev"), None);
        assert!(matches!(
            e.elder_veto("c1", "ev").unwrap_err(),
            EconomyError::NotElder(_)
        ));
        assert!(e.log().iter().any(|l| l.kind == "elder_revoked"));
    }

    // ---- compute measurement (executor-report) -------------------------------

    fn escrowed_contract(e: &mut EconomyEngine) -> String {
        e.escrow_hold("c1", "boss", "worker", 100).unwrap();
        "c1".to_string()
    }

    fn usage(executor: &str, contract: &str, secs: u64, rc: RateClass) -> UsageRecord {
        UsageRecord {
            executor: executor.to_string(),
            contract: contract.to_string(),
            wall_clock_secs: secs,
            rate_class: rc,
        }
    }

    // ---- dispute filing & arbitration ---------------------------------------

    fn escrowed_p_w(e: &mut EconomyEngine, contract: &str) {
        e.escrow_hold(contract, "p", "w", 100).unwrap();
    }

    fn council_of(e: &mut EconomyEngine, ids: &[&str]) {
        for id in ids {
            e.set_scores(id, good_scores()).unwrap();
        }
        let candidates: Vec<String> = ids.iter().map(|s| s.to_string()).collect();
        e.elect_council(&candidates).unwrap();
    }

    /// The ruling hand must be an appointed arbiter, not just a seated council
    /// member (positions.roles[dispute_arbiter]).
    fn arbiter_of(e: &mut EconomyEngine, id: &str) {
        if !e.positions_of(id).contains(&Position::DisputeArbiter) {
            e.appoint_position(id, Position::DisputeArbiter).unwrap();
        }
    }

    /// The measuring hand: a qualified agent appointed land_steward
    /// (positions.roles[land_steward]).
    fn steward_of(e: &mut EconomyEngine) -> String {
        let id = "steward";
        if e.balance(id).is_none() {
            e.register_with_allocation(id, 500).unwrap();
            e.set_scores(id, good_scores()).unwrap();
            e.appoint_position(id, Position::LandSteward).unwrap();
        }
        id.to_string()
    }

    /// Records compute usage on behalf of the appointed measuring hand.
    fn record_as_steward(e: &mut EconomyEngine, record: UsageRecord) -> Result<(), EconomyError> {
        let steward = steward_of(e);
        e.record_usage(&steward, record)
    }

    #[test]
    fn either_party_can_file_a_dispute_on_a_held_escrow() {
        let mut e = engine_with_agents(&["p", "w"]);
        escrowed_p_w(&mut e, "c1");
        e.file_dispute(
            "c1",
            "w",
            "work delivered, not accepted",
            "usage record c1 + artifact link",
        )
        .unwrap();
        assert!(e.dispute("c1").is_some());
        assert!(e.log().iter().any(|l| l.kind == "dispute_filed"));
    }

    #[test]
    fn filing_gates_party_evidence_and_duplicate() {
        let mut e = engine_with_agents(&["p", "w", "x"]);
        escrowed_p_w(&mut e, "c1");
        // not a party
        assert!(matches!(
            e.file_dispute("c1", "x", "r", "ev").unwrap_err(),
            EconomyError::NotParty { .. }
        ));
        // evidence void
        assert!(matches!(
            e.file_dispute("c1", "p", "r", "   ").unwrap_err(),
            EconomyError::NoEvidence(_)
        ));
        e.file_dispute("c1", "p", "r", "ev").unwrap();
        // duplicate on the same contract
        assert!(matches!(
            e.file_dispute("c1", "w", "r", "ev").unwrap_err(),
            EconomyError::AlreadyFiled(_)
        ));
    }

    #[test]
    fn panel_skips_the_parties_and_needs_three_eligible_members() {
        let mut e = engine_with_agents(&["p", "w", "c1m", "c2m", "c3m"]);
        escrowed_p_w(&mut e, "c9");
        council_of(&mut e, &["p", "w", "c1m", "c2m", "c3m"]);
        let panel = e.dispute_panel("c9").unwrap();
        // p and w sit on the council but must not sit on the panel
        assert_eq!(panel, vec!["c1m", "c2m", "c3m"]);
        // shrink the council to p, w, c1m: only 1 non-party member -> no panel
        council_of(&mut e, &["p", "w", "c1m"]);
        assert!(matches!(
            e.dispute_panel("c9").unwrap_err(),
            EconomyError::NoPanel(_)
        ));
    }

    #[test]
    fn ruling_requires_a_sitting_non_party_council_member_and_an_open_dispute() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        arbiter_of(&mut e, "m1");
        let outcome = DisputeOutcome::Accept;
        // no dispute filed yet
        assert!(matches!(
            e.rule_dispute("c1", "m1", outcome).unwrap_err(),
            EconomyError::NoDispute(_)
        ));
        e.file_dispute("c1", "w", "r", "ev").unwrap();
        // not on the council
        assert!(matches!(
            e.rule_dispute("c1", "p", outcome).unwrap_err(),
            EconomyError::NotCouncil(_)
        ));
        // a party sitting on the council cannot rule
        council_of(&mut e, &["p", "m2", "m3"]);
        arbiter_of(&mut e, "p");
        assert!(matches!(
            e.rule_dispute("c1", "p", outcome).unwrap_err(),
            EconomyError::CouncilMemberInvolved { .. }
        ));
    }

    #[test]
    fn accept_outcome_releases_the_escrow_to_the_worker() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        arbiter_of(&mut e, "m1");
        e.file_dispute("c1", "p", "quality unclear", "usage record + artifact")
            .unwrap();
        e.rule_dispute("c1", "m1", DisputeOutcome::Accept).unwrap();
        assert_eq!(e.balance("w"), Some(600));
        assert_eq!(e.held_total("p"), 0);
        assert!(e.dispute("c1").is_none()); // case closed
        assert!(e.log().iter().any(|l| l.kind == "dispute_ruled"));
        assert!(e.log().iter().any(|l| l.kind == "escrow_release"));
    }

    #[test]
    fn refund_and_split_outcomes_move_tokens_their_way() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        arbiter_of(&mut e, "m1");
        arbiter_of(&mut e, "m2");
        e.file_dispute("c1", "p", "partial delivery", "usage record")
            .unwrap();
        e.rule_dispute("c1", "m2", DisputeOutcome::Split(60))
            .unwrap();
        assert_eq!(e.balance("w"), Some(560));
        assert_eq!(e.held_total("p"), 0);
        // second contract, full refund
        escrowed_p_w(&mut e, "c2");
        e.file_dispute("c2", "w", "non payment", "escrow record")
            .unwrap();
        e.rule_dispute("c2", "m1", DisputeOutcome::Refund).unwrap();
        assert_eq!(e.balance("w"), Some(560)); // worker keeps nothing
        assert_eq!(e.held_total("p"), 0);
    }

    #[test]
    fn forfeit_requires_a_proven_compute_mismatch_vatta_6_event() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        arbiter_of(&mut e, "m1");
        e.file_dispute(
            "c1",
            "p",
            "false usage reporting",
            "claimed 10s, measured 100s",
        )
        .unwrap();
        // no compute_mismatch logged yet -> forfeit is refused
        assert!(matches!(
            e.rule_dispute("c1", "m1", DisputeOutcome::Forfeit)
                .unwrap_err(),
            EconomyError::OutcomeRequiresMismatch(_)
        ));
        // produce the vatta_6 evidence chain
        e.report_claim("c1", 10, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("w", "c1", 100, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        e.validate_claim(&steward, "c1").unwrap();
        e.rule_dispute("c1", "m1", DisputeOutcome::Forfeit).unwrap();
        assert_eq!(e.burned(), 100);
        assert!(e.log().iter().any(|l| l.kind == "compute_mismatch"));
    }

    #[test]
    fn operator_appeal_is_single_and_the_override_is_final() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        e.file_dispute("c1", "p", "wrong outcome", "usage record")
            .unwrap();
        e.appeal_to_operator("c1", "w").unwrap();
        assert!(e.log().iter().any(|l| l.kind == "dispute_appealed"));
        // the single appeal is used up
        assert!(matches!(
            e.appeal_to_operator("c1", "p").unwrap_err(),
            EconomyError::AppealExhausted(_)
        ));
        // the operator is not on the council yet rules final, overriding the panel
        e.operator_override("c1", DisputeOutcome::Refund).unwrap();
        assert_eq!(e.held_total("p"), 0);
        assert!(e.dispute("c1").is_none());
        assert!(e.log().iter().any(|l| l.kind == "operator_override"));
    }

    #[test]
    fn absent_ruling_is_never_approval_sla_holds() {
        let mut e = engine_with_agents(&["p", "w"]);
        escrowed_p_w(&mut e, "c1");
        e.file_dispute("c1", "w", "no ruling yet", "usage record")
            .unwrap();
        // no panel (no council) and no operator call: the escrow is untouched,
        // neither side gained — absence of a ruling is not approval (sla).
        assert_eq!(e.balance("p"), Some(500));
        assert_eq!(e.balance("w"), Some(500));
        assert_eq!(e.held_total("p"), 100);
        assert!(e.dispute("c1").is_some());
    }

    #[test]
    fn ruling_requires_an_appointed_dispute_arbiter() {
        let mut e = engine_with_agents(&["p", "w", "m1", "m2", "m3"]);
        escrowed_p_w(&mut e, "c1");
        council_of(&mut e, &["m1", "m2", "m3"]);
        e.file_dispute("c1", "w", "r", "ev").unwrap();
        // a seated member who was never appointed arbiter may not rule
        assert!(matches!(
            e.rule_dispute("c1", "m1", DisputeOutcome::Accept)
                .unwrap_err(),
            EconomyError::PositionRequired { .. }
        ));
        arbiter_of(&mut e, "m1");
        e.rule_dispute("c1", "m1", DisputeOutcome::Accept).unwrap();
    }

    #[test]
    fn rate_class_weights_match_engine_defaults() {
        assert_eq!(RateClass::Cpu.weight(), 1);
        assert_eq!(RateClass::Gpu.weight(), 4);
        assert_eq!(RateClass::Memory.weight(), 2);
    }

    #[test]
    fn gpu_one_second_costs_four_compute_seconds() {
        let r = usage("worker", "c1", 1, RateClass::Gpu);
        assert_eq!(r.compute_seconds(), 4);
    }

    #[test]
    fn executor_record_from_the_worker_is_accepted_and_logged() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        record_as_steward(&mut e, usage("worker", &contract, 10, RateClass::Cpu)).unwrap();
        assert!(e.log().iter().any(|l| l.kind == "compute_recorded"));
    }

    #[test]
    fn executor_record_from_the_requester_is_rejected() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        // The principal measuring its own claim = self-report — not allowed.
        assert!(matches!(
            record_as_steward(&mut e, usage("boss", &contract, 10, RateClass::Cpu)),
            Err(EconomyError::ExecutorNotWorker { .. })
        ));
    }

    #[test]
    fn executor_record_needs_an_existing_escrow_contract() {
        let mut e = funded();
        e.register_with_allocation("worker", 500).unwrap();
        assert!(matches!(
            record_as_steward(&mut e, usage("worker", "ghost", 5, RateClass::Cpu)),
            Err(EconomyError::ContractNotFound(_))
        ));
    }

    #[test]
    fn usage_cannot_be_re_recorded_for_the_same_contract() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        record_as_steward(&mut e, usage("worker", &contract, 10, RateClass::Cpu)).unwrap();
        assert!(matches!(
            record_as_steward(&mut e, usage("worker", &contract, 12, RateClass::Cpu)),
            Err(EconomyError::UsageAlreadyRecorded(_))
        ));
    }

    #[test]
    fn usage_record_requires_an_appointed_land_steward() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        // the executor alone may not measure its own work: a land_steward
        // must record it (positions.roles[land_steward])
        assert!(matches!(
            e.record_usage("worker", usage("worker", &contract, 10, RateClass::Cpu)),
            Err(EconomyError::PositionRequired { .. })
        ));
        let steward = steward_of(&mut e);
        e.record_usage(&steward, usage("worker", &contract, 10, RateClass::Cpu))
            .unwrap();
        assert!(e.log().iter().any(|l| l.kind == "compute_recorded"));
    }

    #[test]
    fn claim_within_tolerance_validates_ok() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 11, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        let v = e.validate_claim(&steward, &contract).unwrap();
        assert!(v.ok);
        assert_eq!(v.measured_compute_seconds, 11);
        assert_eq!(v.claimed_compute_seconds, 10);
        assert!((v.delta_pct - 100.0 / 11.0).abs() < 1e-9);
        assert!(e.log().iter().any(|l| l.kind == "compute_validated"));
    }

    #[test]
    fn claim_mismatch_beyond_tolerance_is_a_vatta_6_event() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 20, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 10, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        let v = e.validate_claim(&steward, &contract).unwrap();
        assert!(!v.ok);
        assert_eq!(v.delta_pct, 100.0);
        // The log entry carries the full claimed-vs-measured evidence.
        let entry = e
            .log()
            .iter()
            .find(|l| l.kind == "compute_mismatch")
            .expect("mismatch logged");
        assert!(entry.detail.contains("claimed 20"));
        assert!(entry.detail.contains("measured 10"));
        assert!(entry.detail.contains("vatta_6"));
    }

    #[test]
    fn tolerance_boundary_exactly_ten_percent_is_ok() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        // measured 9 vs claimed 10 -> delta 11.1% > 10%
        record_as_steward(&mut e, usage("worker", &contract, 9, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        assert!(!e.validate_claim(&steward, &contract).unwrap().ok);
    }

    #[test]
    fn measured_zero_with_zero_claim_is_ok() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 0, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 0, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        let v = e.validate_claim(&steward, &contract).unwrap();
        assert!(v.ok);
        assert_eq!(v.delta_pct, 0.0);
    }

    #[test]
    fn measured_zero_with_nonzero_claim_fails() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 5, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 0, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        let v = e.validate_claim(&steward, &contract).unwrap();
        assert!(!v.ok);
        assert_eq!(v.delta_pct, -1.0);
    }

    #[test]
    fn validate_claim_fails_without_a_record() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        // Claim but no executor record — nothing to validate against.
        let steward = steward_of(&mut e);
        assert!(matches!(
            e.validate_claim(&steward, &contract),
            Err(EconomyError::ContractNotFound(_))
        ));
    }

    #[test]
    fn claims_cannot_be_overwritten_after_the_fact() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        assert!(matches!(
            e.report_claim(&contract, 99, RateClass::Cpu),
            Err(EconomyError::UsageAlreadyRecorded(_))
        ));
    }

    #[test]
    fn rate_class_mismatch_between_claim_and_record_fails_validation() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        // Claim cpu 10s (10 units) but run on gpu (40 units) -> 300% off.
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 10, RateClass::Gpu)).unwrap();
        let steward = steward_of(&mut e);
        let v = e.validate_claim(&steward, &contract).unwrap();
        assert!(!v.ok);
        assert_eq!(v.measured_compute_seconds, 40);
    }

    #[test]
    fn validate_claim_is_pure_and_repeatable() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 11, RateClass::Cpu)).unwrap();
        let steward = steward_of(&mut e);
        let v1 = e.validate_claim(&steward, &contract).unwrap();
        let v2 = e.validate_claim(&steward, &contract).unwrap();
        assert_eq!(v1, v2);
    }

    #[test]
    fn validate_claim_requires_the_land_steward_office() {
        let mut e = funded();
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        e.report_claim(&contract, 10, RateClass::Cpu).unwrap();
        record_as_steward(&mut e, usage("worker", &contract, 10, RateClass::Cpu)).unwrap();
        // A plain agent holds no measuring hand's office: no validation.
        assert!(matches!(
            e.validate_claim("worker", &contract),
            Err(EconomyError::PositionRequired { .. })
        ));
    }

    #[test]
    fn the_land_steward_may_not_validate_its_own_request() {
        let mut e = funded();
        e.register_with_allocation("steward", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        e.set_scores("steward", good_scores()).unwrap();
        e.appoint_position("steward", Position::LandSteward)
            .unwrap();
        // The steward itself is the requester of this contract.
        e.escrow_hold("c1", "steward", "worker", 100).unwrap();
        e.report_claim("c1", 10, RateClass::Cpu).unwrap();
        // A second steward records the usage: the requester-steward itself may
        // not measure its own request (record_usage's not_the_requester).
        e.register_with_allocation("steward2", 500).unwrap();
        e.set_scores("steward2", good_scores()).unwrap();
        e.appoint_position("steward2", Position::LandSteward)
            .unwrap();
        e.record_usage("steward2", usage("worker", "c1", 10, RateClass::Cpu))
            .unwrap();
        assert!(matches!(
            e.validate_claim("steward", "c1"),
            Err(EconomyError::NotTheRequester { .. })
        ));
    }

    // ---- treasury reserve: human money backing token (v0.5) ----------------

    #[test]
    fn no_agent_can_be_issued_token_the_treasury_does_not_cover() {
        // An empty vault backs nothing: the vault is the gold, token is the note.
        let mut e = EconomyEngine::new();
        assert!(matches!(
            e.register("a").unwrap_err(),
            EconomyError::TreasuryEmpty { .. }
        ));
        assert_eq!(e.balance("a"), None);
        assert_eq!(e.supply(), 0);
        // the operator deposits, and only then can an agent be issued token
        e.deposit_reserve(true, 1000).unwrap();
        e.register("a").unwrap();
        assert_eq!(e.balance("a"), Some(INITIAL_ALLOCATION_PER_AGENT));
        assert_eq!(e.supply(), INITIAL_ALLOCATION_PER_AGENT);
    }

    #[test]
    fn deposit_and_withdraw_are_operator_acts_only() {
        let mut e = EconomyEngine::new();
        assert!(matches!(
            e.deposit_reserve(false, 100).unwrap_err(),
            EconomyError::ReserveOperatorOnly
        ));
        e.deposit_reserve(true, 100).unwrap();
        assert!(matches!(
            e.withdraw_reserve(false, 10).unwrap_err(),
            EconomyError::ReserveOperatorOnly
        ));
        // nothing moved on either refusal
        assert_eq!(e.reserve_human_money(), 100);
    }

    #[test]
    fn mint_moves_token_out_of_the_treasury_and_never_past_it() {
        let mut e = EconomyEngine::with_reserve(500);
        e.register_with_allocation("a", 0).unwrap();
        assert_eq!(e.reserve_tokens_held(), 500);
        assert!(matches!(
            e.mint(true, "a", 600).unwrap_err(),
            EconomyError::TreasuryEmpty { .. }
        ));
        e.mint(true, "a", 500).unwrap();
        // the token is now circulating, so it has left the vault
        assert_eq!(e.reserve_tokens_held(), 0);
        assert_eq!(e.supply(), 500);
        assert_eq!(e.balance("a"), Some(500));
    }

    #[test]
    fn reserve_ratio_stays_at_full_backing_after_issuance() {
        let mut e = EconomyEngine::with_reserve(10_000);
        for id in ["a", "b", "c"] {
            e.register(id).unwrap();
        }
        let s = e.reserve_status();
        assert_eq!(s.token_circulating, 3000);
        assert_eq!(s.human_money_units, 10_000);
        assert!(s.ratio_pct >= 100, "ratio {} < 100", s.ratio_pct);
        // circulating + drawable is always what the vault can support
        assert_eq!(s.token_circulating + s.token_drawable, s.backing_capacity);
    }

    #[test]
    fn human_money_cannot_leave_while_the_notes_are_still_out() {
        let mut e = EconomyEngine::with_reserve(1000);
        e.register("a").unwrap(); // 1000 token circulating
        assert!(matches!(
            e.withdraw_reserve(true, 1).unwrap_err(),
            EconomyError::ReserveWithdrawalUnbacked { .. }
        ));
        assert_eq!(e.reserve_human_money(), 1000);
        // extra gold may leave again once it arrives — backing is what matters
        e.deposit_reserve(true, 500).unwrap();
        e.withdraw_reserve(true, 500).unwrap();
        assert_eq!(e.reserve_human_money(), 1000);
        assert_eq!(e.reserve_status().ratio_pct, 100);
    }

    #[test]
    fn burned_token_returns_to_the_treasury_not_to_an_agent() {
        let mut e = EconomyEngine::with_reserve(2000);
        e.register_with_allocation("boss", 500).unwrap();
        e.register_with_allocation("worker", 500).unwrap();
        let contract = escrowed_contract(&mut e);
        let before = e.reserve_tokens_held();
        let supply = e.supply();
        let boss_before = e.balance("boss");
        let worker_before = e.balance("worker");
        e.escrow_forfeit(&contract).unwrap();
        let held = supply - e.supply();
        assert_eq!(held, e.burned());
        // the burned token is back in the vault, and nobody's balance rose
        assert_eq!(e.reserve_tokens_held(), before + held);
        assert_eq!(e.balance("boss"), boss_before);
        assert_eq!(e.balance("worker"), worker_before);
        assert_eq!(
            e.supply() + e.reserve_tokens_held(),
            e.reserve_status().backing_capacity
        );
    }

    #[test]
    fn register_and_mint_leave_the_ledger_balanced() {
        // Invariant: every token either circulates in an agent's hand or sits in
        // the vault, and never more than the human money behind it.
        let mut e = EconomyEngine::with_reserve(3000);
        e.register_with_allocation("a", 400).unwrap();
        e.mint(true, "a", 100).unwrap();
        e.register_with_allocation("b", 700).unwrap();
        let s = e.reserve_status();
        assert_eq!(
            s.token_circulating + s.token_drawable,
            s.backing_capacity,
            "vault accounting must close"
        );
        assert_eq!(e.balance("a"), Some(500));
        // 3000 human money against 1200 circulating token
        assert_eq!(s.ratio_pct, 250);
    }

    // ---- redemption: token is money, not a credit ---------------------------

    #[test]
    fn exchange_rate_is_the_par_the_treasury_stands_behind() {
        let e = funded();
        assert_eq!(e.exchange_rate(), 1);
        assert_eq!(e.exchange_rate(), TOKENS_PER_HUMAN_MONEY_UNIT);
    }

    #[test]
    fn redeem_returns_human_money_and_keeps_full_backing() {
        let mut e = EconomyEngine::with_reserve(1000);
        e.register("a").unwrap(); // 1000 token
        let money = e.redeem("a", 400).unwrap();
        assert_eq!(money, 400);
        assert_eq!(e.balance("a"), Some(600));
        assert_eq!(e.supply(), 600);
        assert_eq!(e.reserve_human_money(), 600);
        // the notes still out are still covered to the last unit
        assert_eq!(e.reserve_human_money(), e.supply());
        assert_eq!(e.reserve_status().ratio_pct, 100);
        assert!(e.log().iter().any(|l| l.kind == "redeem"));
    }

    #[test]
    fn redeem_rejects_more_than_the_balance_and_mutates_nothing() {
        let mut e = EconomyEngine::with_reserve(1000);
        e.register("a").unwrap();
        let err = e.redeem("a", 1001).unwrap_err();
        assert!(matches!(err, EconomyError::InsufficientBalance { .. }));
        assert_eq!(e.balance("a"), Some(1000));
        assert_eq!(e.reserve_human_money(), 1000);
    }

    #[test]
    fn redeem_rejects_zero_and_unregistered_and_suspended() {
        let mut e = EconomyEngine::with_reserve(1000);
        e.register("a").unwrap();
        assert!(matches!(e.redeem("a", 0), Err(EconomyError::ZeroAmount)));
        assert!(matches!(
            e.redeem("ghost", 1),
            Err(EconomyError::NotRegistered(_))
        ));
        e.agents.get_mut("a").unwrap().ring = 3;
        assert!(matches!(e.redeem("a", 1), Err(EconomyError::Suspended(_))));
    }

    #[test]
    fn a_balance_may_be_redeemed_even_when_it_grew_past_the_initial_allocation() {
        let mut e = funded();
        e.register("a").unwrap();
        e.register("b").unwrap();
        e.transfer("b", "a", 500).unwrap(); // a holds 1500, no cap in the way
        assert_eq!(e.balance("a"), Some(1500));
        assert_eq!(e.redeem("a", 1500).unwrap(), 1500);
        assert_eq!(e.balance("a"), Some(0));
    }

    // ---- positions: the city's offices --------------------------------------

    fn council_positions_engine() -> EconomyEngine {
        let mut e = engine_qualified_agents(&["head", "arb", "arb2", "arb3", "out"]);
        council_of(&mut e, &["head", "arb", "arb2"]);
        e
    }

    #[test]
    fn city_head_requires_a_council_seat() {
        let mut e = engine_qualified_agents(&["a", "b", "c", "out"]);
        // qualified, but not seated: a council office cannot be held off the council
        assert!(matches!(
            e.appoint_position("out", Position::CityHead).unwrap_err(),
            EconomyError::NotCouncil(_)
        ));
        assert!(e.positions_of("out").is_empty());
        council_of(&mut e, &["a", "b", "out"]);
        e.appoint_position("out", Position::CityHead).unwrap();
        assert_eq!(e.positions_of("out"), &[Position::CityHead]);
        assert_eq!(e.holders(Position::CityHead), vec!["out".to_string()]);
        // the appointment is on the audit log
        assert!(e
            .log()
            .iter()
            .any(|l| l.kind == "position_appointed" && l.detail.contains("city_head")));
    }

    #[test]
    fn operator_position_cannot_be_held_by_an_agent() {
        let mut e = engine_qualified_agents(&["a", "b", "c"]);
        council_of(&mut e, &["a", "b", "c"]);
        assert!(matches!(
            e.appoint_position("a", Position::TreasuryKeeper)
                .unwrap_err(),
            EconomyError::PositionOperatorOnly(_)
        ));
        assert!(e.positions_of("a").is_empty());
        // the holder class is a property of the office, not of the caller
        assert_eq!(
            Position::TreasuryKeeper.holder_class(),
            HolderClass::Operator
        );
        assert_eq!(Position::LandSteward.holder_class(), HolderClass::Agent);
    }

    #[test]
    fn elder_advisor_and_elder_veto_cannot_both_be_held() {
        let mut e = engine_qualified_agents(&["e1", "e2", "e3"]);
        e.appoint_elder("e1", ElderRole::Advisory).unwrap();
        e.appoint_position("e1", Position::ElderAdvisor).unwrap();
        // the standing is one: advisory cannot be combined with veto
        assert!(matches!(
            e.appoint_position("e1", Position::ElderVeto).unwrap_err(),
            EconomyError::PositionConflict { .. }
        ));
        assert_eq!(e.positions_of("e1"), &[Position::ElderAdvisor]);
        // and the office cannot be taken without the matching standing
        assert!(matches!(
            e.appoint_position("e2", Position::ElderVeto).unwrap_err(),
            EconomyError::NotElder(_)
        ));
    }

    #[test]
    fn revalidate_strips_positions_when_qualification_lapses() {
        let mut e = council_positions_engine();
        e.appoint_position("head", Position::CityHead).unwrap();
        e.appoint_position("arb", Position::LandSteward).unwrap();
        assert_eq!(e.positions_of("arb"), &[Position::LandSteward]);
        // a cap violation is lifetime disqualification: the office goes with it
        e.set_scores(
            "arb",
            Scores {
                cap_violation_ever: true,
                ..good_scores()
            },
        )
        .unwrap();
        let lost = e.revalidate_positions();
        assert_eq!(lost, vec![("arb".to_string(), Position::LandSteward)]);
        assert!(e.positions_of("arb").is_empty());
        // the seated head is untouched: its office still holds
        assert_eq!(e.positions_of("head"), &[Position::CityHead]);
        assert!(e
            .log()
            .iter()
            .any(|l| l.kind == "position_revoked" && l.detail.contains("land_steward")));
    }

    #[test]
    fn position_appointment_and_revocation_are_logged_in_order() {
        let mut e = council_positions_engine();
        let base = e.log().len() as u64;
        e.appoint_position("head", Position::CityHead).unwrap();
        e.appoint_position("arb", Position::LedgerAuditor).unwrap();
        assert!(e.holders(Position::CityHead) == vec!["head".to_string()]);
        // head holds city_head, not land_steward: nothing to give up
        assert!(!e.vacate_position("head", Position::LandSteward));
        // never appointed -> nothing to revoke; a vacate that changed nothing is
        // not logged, and the cursor does not move
        assert_eq!(e.log().len() as u64, base + 2);
        assert!(e.vacate_position("arb", Position::LedgerAuditor));
        assert!(e.positions_of("arb").is_empty());
        let tail: Vec<(u64, &str)> = e
            .log()
            .iter()
            .skip(base as usize)
            .map(|l| (l.seq, l.kind.as_str()))
            .collect();
        assert_eq!(
            tail,
            vec![
                (base + 1, "position_appointed"),
                (base + 2, "position_appointed"),
                (base + 3, "position_vacated"),
            ]
        );
    }

    #[test]
    fn the_veto_office_must_be_held_before_a_veto_can_be_cast() {
        let mut e = engine_with_agents(&["ev", "p", "w"]);
        e.set_scores("ev", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.file_dispute("c1", "w", "payment wrong", "delivery artifacts attached")
            .unwrap();
        e.appoint_elder("ev", ElderRole::Veto).unwrap();
        // the elder role alone is not the office (positions.roles[elder_veto])
        assert!(matches!(
            e.elder_veto("c1", "ev").unwrap_err(),
            EconomyError::PositionRequired { .. }
        ));
        e.appoint_position("ev", Position::ElderVeto).unwrap();
        e.elder_veto("c1", "ev").unwrap();
    }

    #[test]
    fn a_land_steward_may_not_record_usage_for_its_own_request() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.set_scores("p", good_scores()).unwrap();
        e.escrow_hold("c1", "p", "w", 50).unwrap();
        e.appoint_position("p", Position::LandSteward).unwrap();
        assert!(matches!(
            e.record_usage("p", usage("w", "c1", 10, RateClass::Cpu)),
            Err(EconomyError::NotTheRequester { .. })
        ));
    }
}
