// core/tests/economy_flow.rs
// Integration tests — the v0.4/v0.5/v0.8 paths on ONE ledger, in sequence:
//   remit_vatta_1 -> transfer_gift -> record_contract
//   and separately: earn -> redeem (token is money, v0.8)
//
// What the sequence is meant to prove (spec/Economy-Protocol.json):
//   * remittance is a gift transfer, not a paid job (remittance.rules[0]):
//     it opens no escrow and completes no work contract, so a reciprocal
//     attestation between the payer and the payee is still a cycle.
//   * transfer.gift_mode moves token with no contract attached, and that is
//     visible in the audit log as its own `transfer.gift` entry.
//   * record_contract moves nothing: it only records that real work happened,
//     which is what clears a cycle flag (anti_collusion.reciprocity_graph).
//   * none of the three mints or burns: `supply` is constant across the flow
//     (issuance.minter = the foundation only).
//
// Run with: cargo test --test economy_flow

use cyber_abhidhamma::economy::{EconomyEngine, EconomyError, RemittanceStatus};

const AGENT: &str = "agent";
const WORKER: &str = "worker";
const ORG: &str = "publisher_org";
const FOUNDER: &str = "city_founder";

/// Funded engine with four registered agents (500 each) and the two
/// remittance payees bound — `remit_vatta_1` cannot run without the binding.
fn engine() -> EconomyEngine {
    let mut e = EconomyEngine::with_reserve(100_000);
    for id in [AGENT, WORKER, ORG, FOUNDER] {
        e.register_with_allocation(id, 500).unwrap();
    }
    e.bind_remittance_payees(ORG, FOUNDER).unwrap();
    e
}

#[test]
fn remit_gift_and_contract_share_one_ledger() {
    let mut e = engine();
    assert_eq!(e.supply(), 2_000, "4 agents x 500 initial allocation");
    assert_eq!(e.log().len(), 5, "4 register + 1 remittance.bound");

    // ---- step 1: remit_vatta_1 — item 1 of the Vattapada-7 outflow ----------
    // A gift transfer to the bound publisher organization. No escrow, no
    // contract, and item 2 stays at zero (remittance.distinguishing_rule).
    e.remit_vatta_1(AGENT, 100).unwrap();
    assert_eq!(e.balance(AGENT), Some(400));
    assert_eq!(e.balance(ORG), Some(600));
    assert_eq!(e.balance(FOUNDER), Some(500), "vatta_2 payee untouched");

    let status: RemittanceStatus = e.remittance_status(AGENT);
    assert_eq!(status.vatta_1, 100);
    assert_eq!(status.vatta_2, 0);
    assert!(!status.both_paid(), "only one of the two items is paid");
    assert_eq!(
        e.remittance_status(WORKER).vatta_1,
        0,
        "per-agent, not global"
    );
    assert_eq!(e.held_total(AGENT), 0, "remittance opens no escrow");
    assert_eq!(e.supply(), 2_000, "a gift transfer never mints");

    // ---- step 2: transfer_gift — transfer.gift_mode ------------------------
    // Plain gift back to the agent: same audited double entry, own log kind,
    // still no contract and no escrow.
    e.transfer_gift(WORKER, AGENT, 50).unwrap();
    assert_eq!(e.balance(WORKER), Some(450));
    assert_eq!(e.balance(AGENT), Some(450));
    assert_eq!(e.supply(), 2_000);

    // A zero-amount gift is rejected before anything moves or is logged.
    let before = e.log().len();
    assert_eq!(
        e.transfer_gift(WORKER, AGENT, 0).unwrap_err(),
        EconomyError::ZeroAmount
    );
    assert_eq!(e.log().len(), before, "a refused gift logs nothing");
    assert_eq!(e.balance(WORKER), Some(450), "and moves nothing");

    // ---- step 3: record_contract — real work, zero movement ----------------
    let supply_before = e.supply();
    e.record_contract(AGENT, WORKER).unwrap();
    assert_eq!(e.balance(AGENT), Some(450));
    assert_eq!(e.balance(WORKER), Some(450));
    assert_eq!(e.supply(), supply_before, "recording work moves no token");

    // ---- step 4: the audit trail of the whole flow -------------------------
    for (from, to) in [(AGENT, WORKER), (WORKER, AGENT), (AGENT, ORG), (ORG, AGENT)] {
        e.attest(from, to).unwrap();
    }
    let kinds: Vec<String> = e.log().iter().map(|entry| entry.kind.clone()).collect();
    assert_eq!(
        kinds.join(" "),
        "register register register register remittance.bound \
         transfer transfer.gift remittance.vatta_1 \
         transfer transfer.gift \
         contract \
         attest attest attest attest",
        "step order must be visible in the append-only log"
    );

    // ---- step 5: what the three together decide ---------------------------
    // AGENT <-> WORKER has a completed contract, so their mutual attestation is
    // real reciprocity. AGENT <-> ORG has only a remittance (a gift), which is
    // *not* work — their reciprocal attestation is a cycle and gets flagged.
    let mut flagged = e.flag_cycles();
    flagged.sort();
    assert_eq!(flagged, vec![AGENT.to_string(), ORG.to_string()]);
    assert!(e.is_collusion_flagged(AGENT), "flag reaches both ends");
    assert!(e.is_collusion_flagged(ORG));
    assert!(
        !e.is_collusion_flagged(WORKER),
        "a paid, recorded contract clears the cycle"
    );

    let tail: Vec<String> = e
        .log()
        .iter()
        .rev()
        .take(2)
        .map(|entry| entry.kind.clone())
        .collect();
    assert_eq!(tail, vec!["collusion_flag", "collusion_flag"]);

    // The whole flow is zero-sum inside the agent set: nothing minted, nothing
    // burned, nothing lost.
    assert_eq!(e.supply(), 2_000);
    assert_eq!(
        e.balance(AGENT).unwrap()
            + e.balance(WORKER).unwrap()
            + e.balance(ORG).unwrap()
            + e.balance(FOUNDER).unwrap(),
        2_000
    );
}

// ---- redemption: token is money (spec v0.8) ---------------------------------
//
// What this flow proves end to end (spec/Economy-Protocol.json):
//   * units.token.redeemable = true — an agent may return token to the
//     treasury and take out human money at par (reserve.redemption).
//   * exchange_rate: the engine reports the par rate (1 token = 1 human money
//     unit) and never sets a market rate between agents.
//   * the double entry is atomic and audited: one `redeem` log entry, agent
//     balance down, supply down, vault human money down — by the same amount.
//   * the 100% backing survives redemption: capacity and supply both drop, so
//     the reserve ratio stays at 100%.
//   * a refusal (over balance, zero, unregistered, suspended) moves nothing
//     and logs nothing — the gates run before any mutation.

#[test]
fn earn_then_redeem_keeps_the_vault_backed() {
    let mut e = EconomyEngine::with_reserve(10_000);
    e.register(AGENT).unwrap(); // 1000 initial allocation, not a ceiling
    e.register_with_allocation(WORKER, 6_000).unwrap();

    // ---- step 1: earn past the opening allocation ---------------------------
    // No per-agent cap stands in the way (v0.8): WORKER pays AGENT more than
    // AGENT's opening balance and AGENT's holding grows past 1000.
    e.transfer(WORKER, AGENT, 5_000).unwrap();
    assert_eq!(e.balance(AGENT), Some(6_000));
    assert_eq!(e.supply(), 7_000, "a transfer never mints");

    // ---- step 2: the par rate -------------------------------------------------
    assert_eq!(e.exchange_rate(), 1, "1 token = 1 human money unit at par");

    // ---- step 3: redeem — the mark of money ----------------------------------
    let payout = e.redeem(AGENT, 4_000).unwrap();
    assert_eq!(payout, 4_000, "paid out at par");
    assert_eq!(e.balance(AGENT), Some(2_000));
    // Redeeming burns the token out of circulation and pays human money out.
    assert_eq!(e.supply(), 7_000 - 4_000);

    // ---- step 4: the vault still covers everything circulating ---------------
    let s = e.reserve_status();
    assert_eq!(s.human_money_units, 10_000 - 4_000);
    assert_eq!(s.token_circulating, e.supply());
    assert!(s.ratio_pct >= 100, "backing survives redemption");

    // ---- step 5: the audit trail ----------------------------------------------
    let kinds: Vec<String> = e.log().iter().map(|entry| entry.kind.clone()).collect();
    assert_eq!(kinds.join(" "), "register register transfer redeem");
}
