"""Simulate Economy-Protocol v0.2 governance qualification against 3 scenarios.

Reads thresholds from spec/Economy-Protocol.json (governance.qualification) so the
simulation stays tied to the spec, not to hardcoded numbers.

Scenarios:
  A. agent ดี         — passes all criteria -> QUALIFIED
  B. agent ก๊อปข้อมูล — vatta_2 violation -> per-vatta floor + ring rule -> seat lost
  C. agent เทคะแนนกัน — collusion: mutual score inflation; spec has no detection,
                        so the sim shows what the rules ALONE let through (blind spot)

Usage: python core/examples/sim_governance.py   (from repo root)
"""
import json
import os
import sys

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
        fails.append("cap violation ever — lifetime disqualification")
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
    # C: collusion — numbers look perfect but earned by trading votes; no detection in spec
    "C_agent_collude": mk(ring=1, indra=0.61, vatta={6: 0.81}),
}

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
print("C blind spot: rules-alone verdict =", "QUALIFIED" if ok_c else "NOT qualified")
print("    spec has NO collusion detection (recuse + audit log only) ->")
print("    mutual score inflation passes the gate. KNOWN GAP, not a pass.")

sys.exit(0 if results["A_agent_dee"][0] and not results["B_agent_kop"][0] else 1)