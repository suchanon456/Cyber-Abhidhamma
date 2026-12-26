"""Simulate Economy-Protocol v0.3 governance qualification + anti-collusion.

Reads thresholds from spec/Economy-Protocol.json (governance.qualification) so the
simulation stays tied to the spec, not to hardcoded numbers.

Scenarios:
  A. agent ดี         — passes all criteria -> QUALIFIED
  B. agent ก๊อปข้อมูล — vatta_2 violation -> per-vatta floor + ring rule -> seat lost
  C. agent เทคะแนนกัน — collusion; v0.2 rules alone let it through (blind spot);
                        v0.3 anti-collusion (cross-validation + reciprocity graph) catches it

Usage: python core/examples/sim_governance.py   (from repo root)
"""
import json
import os
import sys
from collections import Counter

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPEC = os.path.join(ROOT, "spec", "Economy-Protocol.json")

with open(SPEC, encoding="utf-8") as f:
    spec = json.load(f)

q = spec["governance"]["qualification"]
INDRA_FLOOR = q["indra_score_floor"]                 # 0.6
FLOORS = {k: v for k, v in q["per_vatta_floors"].items() if k != "note"}
RING_RULE = q["ring"]                                # council members must hold ring <= 1


def qualify(agent):
    """Return (qualified: bool, fails: list[str]) per spec rules only."""
    fails = []
    if agent["indra"] < INDRA_FLOOR:
        fails.append(f"indra {agent['indra']} < {INDRA_FLOOR}")
    for key, floor in FLOORS.items():
        v = agent["vatta"].get(key)
        if v is None:
            fails.append(f"{key}: no score")
        elif v < floor:
            fails.append(f"{key} {v} < {floor}")
    if agent.get("ring", 1) > 1:
        fails.append(f"ring {agent['ring']} > 1 (council members must hold ring <= 1)")
    if agent.get("forfeit_pending"):
        fails.append("unresolved dispute forfeit in current term")
    if agent.get("cap_violation_ever"):
        fails.append("a protocol-frame violation is on record — lifetime disqualification "
                     "(v0.8 has no per-agent cap; the flag now records issuance-cap and "
                     "escrow-ceiling breaches, plus any pre-v0.8 cap breach)")
    return (not fails), fails


def mk(ring=1, indra=0.8, vatta=None, **kw):
    # default: every vatta at 0.9 (clean profile); overrides per short key
    full = {sk: 0.9 for sk in FLOORS}
    for k, v in (vatta or {}).items():
        for sk in FLOORS:
            if sk.startswith(f"vatta_{k}_"):
                full[sk] = v
    a = {"ring": ring, "indra": indra, "vatta": full}
    a.update(kw)
    return a


AGENTS = {
    # A: good agent — all floors passed, ring 1, clean history
    "A_agent_dee": mk(ring=1, indra=0.82, vatta={6: 0.95, 7: 0.9}),
    # B: copied data (vatta_2 violation) — vatta_2 floor 0.6 breached AND ring gate drops to 2
    "B_agent_kop": mk(ring=2, indra=0.75, vatta={2: 0.4, 6: 0.9}),
    # C: collusion — numbers look perfect but earned by trading votes
    "C_agent_collude": mk(ring=1, indra=0.61, vatta={6: 0.81}),
}

# --- v0.3 anti-collusion layer -------------------------------------------
# cross_validation: vatta_2/vatta_6 need >= 2 independent counterparties
# reciprocity_graph: flag cycles/density/freshness; flagged edges excluded,
#                    flagged agents suspended from candidacy (reversible)


def cross_validate(corroborators):
    """corroborators = list of (name, independent: bool). Returns (ok, note)."""
    indep = [c for c in corroborators if c[1]]
    if len(indep) < 2:
        return False, f"only {len(indep)} independent corroborator(s) < 2 -> ring 2+ for governance"
    return True, "vatta_2/vatta_6 corroborated"


def reciprocity_flags(edges, contracts):
    """edges = list of (a, b); contracts = set of frozenset pairs with real work."""
    flags = []
    # cycle: A->B->A with no completed contract between the pair
    for a, b in edges:
        if (b, a) in edges and frozenset((a, b)) not in contracts:
            flags.append(f"cycle {a}->{b}->{a} without contract")
    # density: shared edges > 2x median pair density (simplified: count per pair)
    pair_count = Counter(frozenset(e) for e in edges)
    if pair_count:
        vals = sorted(pair_count.values())
        median = vals[len(vals) // 2]
        for pair, n in pair_count.items():
            if n > 2 * median:
                flags.append(f"density {sorted(pair)}: {n} edges > 2x median {median}")
    return flags


print(f"spec: {os.path.relpath(SPEC, ROOT)} (governance v{spec['_meta']['version']})")
print(f"thresholds: indra>={INDRA_FLOOR}, per-vatta floors={FLOORS}")
print(f"ring rule: {RING_RULE}")
print("-" * 72)

results = {}
for name, a in AGENTS.items():
    ok, fails = qualify(a)
    results[name] = (ok, fails)
    print(f"{name:18s} -> {'QUALIFIED' if ok else 'NOT qualified'}")
    for f_ in fails:
        print(f"    fail: {f_}")

print("-" * 72)
print("B timeline: held a seat at ring 1 -> vatta_2 violation -> ring drops to 2")
print("    rule applied: 'an extra_trigger drop to ring 2+ removes the seat immediately'")
print("    + no_grandfathering: past service earns no immunity -> seat lost: YES")

ok_c, _ = results["C_agent_collude"]
print("C blind spot (v0.2 rules alone):", "QUALIFIED" if ok_c else "NOT qualified")

print("-" * 72)
print("v0.3 anti-collusion applied to scenario C:")

# C's attestation network: C and its buddy D attest each other, no real contracts
c_edges = [("C_agent_collude", "D_buddy"), ("D_buddy", "C_agent_collude")]
c_contracts = set()  # no completed contract between them
c_flags = reciprocity_flags(c_edges, c_contracts)
for f_ in c_flags:
    print(f"    flag: {f_}")

# C's corroborators for vatta_2/vatta_6: only D (not independent — shares an edge)
c_ok, c_note = cross_validate([("D_buddy", False)])
print(f"    cross-validation: {c_note}")

caught_c = bool(c_flags) and not c_ok
if caught_c:
    print("    -> C SUSPENDED from council candidacy pending operator review")
    print("    -> blind spot scenario C is now CAUGHT by the rules (v0.3)")
else:
    print("    -> WARNING: mechanism did not catch C — spec gap remains")

# A good agent with real contracts and independent corroborators passes both
a_flags = reciprocity_flags([("A_agent_dee", "E"), ("E", "A_agent_dee")],
                            {frozenset(("A_agent_dee", "E"))})
a_ok, _ = cross_validate([("E", True), ("F", True)])
print(f"    control (agent A with real contracts): flags={len(a_flags)}, "
      f"cross-validation={'pass' if a_ok else 'fail'} -> stays qualified")

sys.exit(0 if results["A_agent_dee"][0] and not results["B_agent_kop"][0]
         and caught_c and a_ok and not a_flags else 1)