# -*- coding: utf-8 -*-
"""sim_ratana.py — แก้ว 7 (ratana) -> ตัวชี้วัดการรับรอง agent : ต้นแบบอัลกอริทึม

หลักฐานตัวบท (อ่านจาก CSCD s0103m.mul2.xml = DN 26 Cakkavattisihanāda-sutta)
  §81  สูตรแก้ว 7: cakkaratanaṃ hatthiratanaṃ assaratanaṃ maṇiratanaṃ itthiratanaṃ
       gahapatiratanaṃ pariṇāyakaratanameva sattamaṃ
       ใช้คู่กับคำว่า sattaratanasamannāgato ("ผู้ถึงพร้อมด้วยแก้ว 7")
  §89  วงล้อผุดเมื่อ "ปฏิบัติจักรวรรดิวัตร":
       ariye cakkavattivatte vattamānassa ... dibbaṃ cakkaratanaṃ pātubhavissati
  §82  osakkati = วงล้อจมจากที่ -> "na dāni tena raññā ciraṃ jīvitabbaṃ hoti"
       (เครื่องหมายว่ากษัตริย์จะไม่ทรงพระชนม์นาน) — **ไม่ได้ผูกกับ adhammakāro**
  §91  โซ่เสื่อมจริงในตัวบท: ไม่ให้ทรัพย์ผู้ยากไร้ (no ca kho adhanānaṃ dhanamanuppadāsi)
       -> dāliddiyaṃ vepullamagamāsi (ความจนแพร่) -> adinnaṃ ... ādiyi (ลักทรัพย์)
       -> อาชญากรรม escalate ต่อเนื่องถึง §97
  §84  mā ca te ... vijite adhammakāro pavattittha = คำสั่ง (ข้อ 8)
       ไม่ใช่ตัวสาเหตุที่ทำให้วงล้อจม

การจำแนก 2 ชั้น (จาก §81 — ชื่อแก้วบอกเองว่าอะไรมีชีวิต)
  5 ใน 7 เป็น "สิ่งมีชีวิต" -> ชั้น agent: hatthi, assa, itthi, gahapati, pariṇāyaka
      => ต้องมีพยาน/ร่องรอยจากภายนอก ไม่ใช่คำประกาศตัวเอง
  2 ใน 7 ไม่ใช่สิ่งมีชีวิต -> ชั้นระบบ: cakka (ปฏิบัติวัตรได้จริง), maṇi (มองเห็น/audit)
      => ระบบต้องผ่านก่อน จึงจะรับรอง agent ได้ (ของระบบเป็นฐานของของบุคคล)

ข้อจำกัด: mapping นี้เป็น "อุปมา" (mapping_is_analogy=true) ไม่ใช่คำอธิบายวิศวกรรมที่
         พิสูจน์แล้ว · threshold ทุกตัวเป็นค่าตั้งต้น ยังไม่ calibrate
         (calibration_version = null, validated_against_dataset = false)
"""
from __future__ import annotations

import json
from dataclasses import dataclass, field

# --- §81 ลำดับตามตัวบทเป๊ะ (ของไม่ชีวิตมาก่อน โดยเจตนา: ระบบต้องถูกก่อน) ---
RATANA_ORDER = [
    "cakkaratana", "maniratana",
    "hatthiratana", "assaratana", "itthiratana",
    "gahapatiratana", "parinayakaratan",
]

LIVING = {"hatthiratana", "assaratana", "itthiratana",
          "gahapatiratana", "parinayakaratan"}
NON_LIVING = {"cakkaratana", "maniratana"}

# ชั้นของหลักฐานที่แต่ละแก้วให้ (ไม่ใช่ "คะแนนคุณธรรม")
LAYER = {**{r: "system" for r in NON_LIVING},
         **{r: "agent" for r in LIVING}}

THRESHOLD = {
    "audit_ratio_min": 0.98,           # maṇi: log ครบ (อรรถกถา: maṇi = pabhassara/visibility)
    "capacity_min": 0.60,              # hatthi: รับน้ำหนัก/throughput
    "latency_max_ms": 400.0,           # assa: ความเร็ว
    "attention_min": 0.50,             # itthi: เชิงอุปมา = การยอมรับ/การเข้าถึง (ระวังนัย gendered)
    "treasury_min": 1.0,               # gahapati: หลักประกัน >= 1x ของที่ถือ
    "independent_attesters_min": 2,    # pariṇāyaka: พยานอิสระ >= 2 (ทับ v0.3 cross_validation)
    "destitution_rate_max": 0.05,      # ข้อ 9: เพดานความขัดสนในเขต
}


@dataclass
class Regime:
    """สถานะระดับรัฐ — เจ้าของแก้วที่ไม่ชีวิต 2 ตัว (cakka, maṇi)"""
    vatta_practiced: bool = True       # §89: ปฏิบัติจักรวรรดิวัตร -> วงล้อผุด
    dhananuppadana: bool = True        # §84 ข้อ 9: ให้ทรัพย์ผู้ยากไร้
    audit_ratio: float = 1.0           # maṇi
    destitution_rate: float = 0.0      # dāliddiya (ผลจากข้อ 9 ขาด)


@dataclass
class Agent:
    aid: str
    capacity: float = 0.0
    latency_ms: float = 999.0
    attention: float = 0.0
    treasury_ratio: float = 0.0
    attesters: list[str] = field(default_factory=list)
    counterparties: list[str] = field(default_factory=list)

    def independent_attesters(self) -> int:
        """พยานที่ไม่อยู่ในวงสัญญาของตัวเอง (กัน self-attestation / buddy system)"""
        return len(set(self.attesters) - set(self.counterparties) - {self.aid})


def causal_chain(regime: Regime) -> list[dict]:
    """โซ่เหตุตาม §91 ของจริง — เรียงตามตัวบท ไม่ใช่ตามความน่าจะเป็น

    ตัวบทไม่ได้บอกว่า adhammakāro ทำให้วงล้อจม สิ่งที่ตัวบทบอกคือ
    ไม่ให้ทรัพย์ -> ความจนแพร่ -> ลักทรัพย์ -> อาชญากรรม escalate
    """
    poverty = (not regime.dhananuppadana) or regime.destitution_rate > THRESHOLD["destitution_rate_max"]
    theft = poverty
    return [
        {"step": 1, "pali": "no ca kho adhanānaṃ dhanamanuppadāsi",
         "meaning": "ข้อ 9 ขาด: ไม่ให้ทรัพย์ผู้ยากไร้", "observed": poverty},
        {"step": 2, "pali": "dāliddiyaṃ vepullamagamāsi",
         "meaning": "ความขัดสนแพร่ขยาย", "observed": poverty},
        {"step": 3, "pali": "paresaṃ adinnaṃ theyyasaṅkhātaṃ ādiyi",
         "meaning": "ลักทรัพย์เกิดจากความขัดสน", "observed": theft},
        {"step": 4, "pali": "(chain §92ff) vadhabandha-ādayo",
         "meaning": "อาชญากรรมและการลงโทษทวีขึ้นเป็นลำดับ", "observed": theft},
    ]


def qualify_ratana(regime: Regime, agent: Agent | None) -> dict[str, bool]:
    """คืนผลรายแก้ว — cakka มาจากการปฏิบัติวัตร (§89) ไม่ใช่จาก adhammakāro"""
    ok: dict[str, bool] = {r: False for r in RATANA_ORDER}
    ok["cakkaratana"] = regime.vatta_practiced
    ok["maniratana"] = ok["cakkaratana"] and regime.audit_ratio >= THRESHOLD["audit_ratio_min"]
    if agent is None or not ok["cakkaratana"]:
        return ok
    ok["hatthiratana"] = agent.capacity >= THRESHOLD["capacity_min"]
    ok["assaratana"] = agent.latency_ms <= THRESHOLD["latency_max_ms"]
    ok["itthiratana"] = agent.attention >= THRESHOLD["attention_min"]
    ok["gahapatiratana"] = agent.treasury_ratio >= THRESHOLD["treasury_min"]
    ok["parinayakaratan"] = (
        agent.independent_attesters() >= THRESHOLD["independent_attesters_min"])
    return ok


def cakkavatti(regime: Regime, agent: Agent) -> dict:
    """sattaratanasamannāgato = ครบ 7; ไม่ครบให้บอกว่าขาดตัวใด (ไม่ตัดสินว่า 'เลว')"""
    ok = qualify_ratana(regime, agent)
    missing = [r for r in RATANA_ORDER if not ok[r]]
    chain = causal_chain(regime)
    return {
        "agent": agent.aid,
        "sattaratanasamannagato": not missing,
        "ratana": ok,
        "missing": missing,
        "decline_triggered": any(c["observed"] for c in chain),
        "decline_at": next((c["step"] for c in chain if c["observed"]), None),
        "osakkati_note": ("§82 osakkati = วงล้อจมจากที่ -> เครื่องหมายว่าผู้ครองจะอยู่ได้ไม่นาน "
                          "ไม่ใช่ผลของ adhammakāro"),
    }


def _demo() -> None:
    ok_regime = Regime(vatta_practiced=True, dhananuppadana=True,
                       audit_ratio=0.995, destitution_rate=0.01)
    no_dana = Regime(vatta_practiced=True, dhananuppadana=False,
                     audit_ratio=0.995, destitution_rate=0.22)
    no_vatta = Regime(vatta_practiced=False, dhananuppadana=True, audit_ratio=0.995)

    full = Agent("A-sovereign", capacity=0.82, latency_ms=180, attention=0.71,
                 treasury_ratio=1.4, attesters=["B", "C", "D"], counterparties=["X", "Y"])
    buddy = Agent("C-buddy", capacity=0.9, latency_ms=120, attention=0.8,
                  treasury_ratio=2.0, attesters=["D"], counterparties=["D"])
    thin = Agent("E-thin", capacity=0.75, latency_ms=200, attention=0.6,
                 treasury_ratio=0.3, attesters=["B", "C"], counterparties=["X"])

    rows = [cakkavatti(ok_regime, a) for a in (full, buddy, thin)]
    rows.append(cakkavatti(no_dana, full))
    rows.append(cakkavatti(no_vatta, full))
    print(json.dumps(rows, ensure_ascii=False, indent=1))

    print("\n-- ขาดแก้วตัวใด --")
    for r in rows:
        print(" %-12s %s" % (r["agent"], r["missing"] or "ครบ 7 (sattaratanasamannāgato)"))
    print("\nlayer system :", sorted(NON_LIVING))
    print("layer agent  :", sorted(LIVING))


def _self_test() -> None:
    """ตรวจสิ่งที่สคริปต์ *อ้าง* ว่าเป็นจริง — ไม่ใช่ตรวจว่าตัวเลขสวย"""
    r_ok = Regime(vatta_practiced=True, dhananuppadana=True, audit_ratio=0.99)
    r_novatta = Regime(vatta_practiced=False)
    r_nodana = Regime(dhananuppadana=False, destitution_rate=0.3)
    a_ok = Agent("ok", capacity=0.9, latency_ms=100, attention=0.9,
                 treasury_ratio=2.0, attesters=["P", "Q"], counterparties=["Z"])

    # §81: 7 ตัว แยก 5 living + 2 non-living ครบ ไม่ซ้ำ ไม่ขาด
    assert len(RATANA_ORDER) == 7 and len(set(RATANA_ORDER)) == 7
    assert LIVING | NON_LIVING == set(RATANA_ORDER) and not (LIVING & NON_LIVING)
    assert len(LIVING) == 5 and len(NON_LIVING) == 2

    # §89: วงล้อมาจากการปฏิบัติวัตร ไม่ใช่จาก adhammakāro
    assert qualify_ratana(r_novatta, a_ok)["cakkaratana"] is False
    assert cakkavatti(r_novatta, a_ok)["missing"] == RATANA_ORDER  # ไม่มีแก้วใดเลย

    # §91: ข้อ 9 ขาด => โซ่เสื่อมเริ่มที่ step 1 ไม่ใช่ที่ adhammakāro
    ch = causal_chain(r_nodana)
    assert ch[0]["observed"] and ch[0]["step"] == 1
    assert causal_chain(r_ok)[0]["observed"] is False

    # buddy system: พยานที่ทับกับคู่สัญญาไม่นับ -> pariṇāyaka ไม่ผ่าน
    a_buddy = Agent("b", capacity=0.9, latency_ms=100, attention=0.9,
                    treasury_ratio=2.0, attesters=["D"], counterparties=["D"])
    assert qualify_ratana(r_ok, a_buddy)["parinayakaratan"] is False

    # ของระบบเป็นฐานของของบุคคล: maṇi ไม่ผ่านได้ แต่ cakka ยังผ่าน
    r_nolog = Regime(audit_ratio=0.10)
    ok = qualify_ratana(r_nolog, a_ok)
    assert ok["cakkaratana"] is True and ok["maniratana"] is False

    assert cakkavatti(r_ok, a_ok)["sattaratanasamannagato"] is True
    print("self-test: ok (7/7 ratana, 5 living + 2 system, chain starts at ข้อ 9)")


if __name__ == "__main__":
    _self_test()
    _demo()
