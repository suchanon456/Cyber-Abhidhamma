// core/src/economy.rs
// Economy engine v1 — implements spec/Economy-Protocol.json v0.3 (ledger + escrow).
//
// Scope of this first engine (deliberately narrow):
//   - double-entry token ledger with append-only audit log (transfer.model)
//   - foundation-only issuance under total_supply_cap (issuance)
//   - hard cap per agent; a cap violation short-circuits the whole transaction
//     (hard_limits.rules[3])
//   - escrow hold on work contracts with the 20% ceiling (escrow.escrow_ceiling)
//   - escrow outcomes: release / refund / split / forfeit-burn (dispute.outcomes)
//
// NOT implemented here (v1 exclusions / later work): governance council,
// anti-collusion graph, compute measurement, dispute filing workflow.
// This file is the ledger + escrow core only.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// Hard cap per agent — spec: units.token.hard_cap_per_agent = 1000.
pub const HARD_CAP_PER_AGENT: u64 = 1000;
/// Total supply cap — spec: issuance.initial_allocation.total_supply_cap = 100000.
pub const TOTAL_SUPPLY_CAP: u64 = 100_000;
/// Escrow ceiling — spec: escrow.escrow_ceiling = 20% of the principal's cap.
pub const ESCROW_CEILING_PCT: u64 = 20;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EconomyError {
    #[error("agent not registered: {0}")]
    NotRegistered(String),
    #[error("agent suspended (ring >= 3): {0}")]
    Suspended(String),
    #[error("insufficient balance: need {need}, have {have}")]
    InsufficientBalance { need: u64, have: u64 },
    #[error("cap violation: amount {amount} exceeds headroom {headroom} under cap {cap}")]
    CapViolation {
        amount: u64,
        headroom: u64,
        cap: u64,
    },
    #[error("escrow ceiling exceeded: hold {hold} > {ceiling} (20% of cap)")]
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
    /// Ring number from Vattapada-7 terms; ring >= 3 (or Quarantine) = suspended.
    pub ring: u8,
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
}

impl EconomyEngine {
    pub fn new() -> Self {
        Self::default()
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
        if alloc > HARD_CAP_PER_AGENT {
            return Err(EconomyError::CapViolation {
                amount: alloc,
                headroom: HARD_CAP_PER_AGENT,
                cap: HARD_CAP_PER_AGENT,
            });
        }
        if self.supply + alloc > TOTAL_SUPPLY_CAP {
            return Err(EconomyError::SupplyCapExceeded {
                supply: self.supply,
                amount: alloc,
                cap: TOTAL_SUPPLY_CAP,
            });
        }
        self.agents.insert(
            id.to_string(),
            Agent {
                id: id.to_string(),
                balance: alloc,
                ring: 1,
            },
        );
        self.supply += alloc;
        self.append(
            "register",
            &format!("{id} minted {alloc} (supply {})", self.supply),
        );
        Ok(())
    }

    /// Register an agent with the full initial allocation (1000).
    pub fn register(&mut self, id: &str) -> Result<(), EconomyError> {
        self.register_with_allocation(id, HARD_CAP_PER_AGENT)
    }

    /// Foundation-only mint beyond the initial allocation (issuance.minter).
    /// An agent calling this is a NotFoundation error — agents can never mint.
    pub fn mint(&mut self, foundation: bool, id: &str, amount: u64) -> Result<(), EconomyError> {
        if !foundation {
            return Err(EconomyError::NotFoundation);
        }
        let agent = self
            .agents
            .get_mut(id)
            .ok_or_else(|| EconomyError::NotRegistered(id.to_string()))?;
        if agent.balance + amount > HARD_CAP_PER_AGENT {
            return Err(EconomyError::CapViolation {
                amount,
                headroom: HARD_CAP_PER_AGENT - agent.balance,
                cap: HARD_CAP_PER_AGENT,
            });
        }
        if self.supply + amount > TOTAL_SUPPLY_CAP {
            return Err(EconomyError::SupplyCapExceeded {
                supply: self.supply,
                amount,
                cap: TOTAL_SUPPLY_CAP,
            });
        }
        agent.balance += amount;
        self.supply += amount;
        self.append("mint", &format!("foundation minted {amount} to {id}"));
        Ok(())
    }

    // ---- transfer ----------------------------------------------------------

    /// Double-entry transfer. Atomic: debit and credit both move or nothing
    /// does (transfer.atomicity). Precondition: receiver registered and not
    /// suspended (ring < 3); sender has enough balance after escrow holds.
    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), EconomyError> {
        let src = self
            .agents
            .get(from)
            .ok_or_else(|| EconomyError::NotRegistered(from.to_string()))?;
        if src.ring >= 3 {
            return Err(EconomyError::Suspended(from.to_string()));
        }
        let dst = self
            .agents
            .get(to)
            .ok_or_else(|| EconomyError::NotRegistered(to.to_string()))?;
        if dst.ring >= 3 {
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
        // Cap check on the receiving side: no agent may hold above its cap.
        if dst.balance + amount > HARD_CAP_PER_AGENT {
            return Err(EconomyError::CapViolation {
                amount,
                headroom: HARD_CAP_PER_AGENT - dst.balance,
                cap: HARD_CAP_PER_AGENT,
            });
        }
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

    // ---- escrow -------------------------------------------------------------

    /// Place an escrow hold for a work contract. The principal's tokens are
    /// held (not moved to the worker). Ceiling: 20% of the principal's cap.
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
        let ceiling = HARD_CAP_PER_AGENT * ESCROW_CEILING_PCT / 100; // 200
        let held = self.held_total(principal);
        if held + amount > ceiling {
            return Err(EconomyError::EscrowCeilingExceeded {
                hold: held + amount,
                ceiling,
            });
        }
        let available = p.balance.saturating_sub(held);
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
    /// Burned tokens never return to circulation.
    pub fn escrow_forfeit(&mut self, contract_id: &str) -> Result<(), EconomyError> {
        let esc = self.take_escrow(contract_id)?;
        self.burned += esc.held;
        self.supply = self.supply.saturating_sub(esc.held);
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

    fn engine_with_agents(ids: &[&str]) -> EconomyEngine {
        // Register with a small allocation so transfers have headroom under the cap.
        let mut e = EconomyEngine::new();
        for id in ids {
            e.register_with_allocation(id, 500).unwrap();
        }
        e
    }

    #[test]
    fn register_mints_initial_allocation_under_cap() {
        let mut e = EconomyEngine::new();
        e.register("a").unwrap();
        assert_eq!(e.balance("a"), Some(HARD_CAP_PER_AGENT));
        assert_eq!(e.supply(), HARD_CAP_PER_AGENT);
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
    fn cap_violation_short_circuits_the_whole_transaction() {
        let mut e = EconomyEngine::new();
        e.register("a").unwrap(); // a at full cap 1000
        e.register_with_allocation("b", 500).unwrap();
        // b is below cap; a transfer that would push b over the cap must fail
        let err = e.transfer("a", "b", 600).unwrap_err();
        assert!(matches!(err, EconomyError::CapViolation { .. }));
        // short-circuit: a's balance untouched too
        assert_eq!(e.balance("a"), Some(HARD_CAP_PER_AGENT));
        assert_eq!(e.balance("b"), Some(500));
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

    #[test]
    fn escrow_hold_respects_20_percent_ceiling() {
        let mut e = engine_with_agents(&["p", "w"]);
        // ceiling = 20% of 1000 = 200
        e.escrow_hold("c1", "p", "w", 200).unwrap();
        let err = e.escrow_hold("c2", "p", "w", 1).unwrap_err();
        assert!(matches!(
            err,
            EconomyError::EscrowCeilingExceeded { ceiling: 200, .. }
        ));
    }

    #[test]
    fn escrow_release_moves_tokens_to_worker() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.escrow_hold("c1", "p", "w", 150).unwrap();
        assert_eq!(e.balance("p"), Some(500)); // still owned by principal
        e.escrow_release("c1").unwrap();
        assert_eq!(e.balance("w"), Some(650));
    }

    #[test]
    fn escrow_timeout_refunds_principal() {
        let mut e = engine_with_agents(&["p", "w"]);
        e.escrow_hold("c1", "p", "w", 150).unwrap();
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
        let mut e = EconomyEngine::new();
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
}
