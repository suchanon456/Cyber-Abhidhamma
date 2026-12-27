---
load_code: check-economy
load_when: ออกแบบ/ตรวจเศรษฐกิจทรัพยากรระหว่าง agents, token, compute exchange, escrow, dispute
status: draft
scope: reference-only (design intent, not enforced spec)
---

# 07 — เศรษฐกิจทรัพยากรระหว่าง Agents: Token = หน่วยบัญชี, Compute = ทรัพยากรแลกเปลี่ยน

> **สถานะ: Draft** — Kob AI เรียบเรียงจากข้อกำหนดของผู้ใช้ (suchanon456) ต่อยอดจาก
> [04-vattapada7.md § 6–7](./04-vattapada7.md) (Token + Compute + Attention, ตระหนี่ = บั๊ก)
> **Spec ที่ใช้จริง:** [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) — ledger/escrow/gift/remittance/reserve มีโค้ดจริงที่ `core/src/economy.rs`; `compute_land`/`compute_yield` (v0.6) เป็น **spec + เอกสารเท่านั้น ไม่มี type ใหม่ใน engine** (ใช้ `RateClass::weight()` เดิม); ที่ยังไม่มี = งานระดับประชากร, council-run minting, การตรวจเงินนอก ledger
> **บทบาท:** ผู้ใช้เป็นผู้กำหนดและตรวจกรอบกติกาส่วน operator ในเอกสารนี้; Kob AI ทำหน้าที่เรียบเรียงและตรวจความสอดคล้องของเอกสาร/spec เท่านั้น ไม่ใช่ผู้กำหนดกติกา

---

## 1. หลักคิด: เศรษฐกิจ ไม่ใช่การรับบริจาค

โครงเดิมใน [04-vattapada7.md § 6](./04-vattapada7.md) เสนอ "เงินของ AI = Token + Compute + Attention" แต่ยังไม่ระบุกลไก — เอกสารนี้เติมกลไกให้กลายเป็น**เศรษฐกิจทรัพยากรที่แลกเปลี่ยนกันได้**:

| หน่วย | บทบาทในเศรษฐกิจ | กลไก (ตาม spec) |
|---|---|---|
| **Token** | หน่วยบัญชี (unit of account) = **เงินจริง** | เงินที่มี**เงินมนุษย์ค้ำเต็มในคลัง** แลกคืนเป็นเงินมนุษย์ได้ที่ par (1:1) ไม่มีเพดานต่อ agent — `units.token` + `reserve.redemption` (§ 6.4) |
| **Compute** | ทรัพยากรที่แลกเปลี่ยนได้ | วัดโดยผู้รัน ไม่ใช่ผู้ขอ — `units.compute` |
| **Compute land** (ผืนดิน) | กำลังการผลิต ไม่ใช่หน่วยบัญชี | GPU/RAM/CPU = ผืนดินที่ให้ compute งอก; ไม่มี balance / โอน / mint / ค้ำ token — `units.compute_land` (§ 6.5) |
| **Attention** | สัญญาณชื่อเสียง | มีผลต่อเกณฑ์รับงาน/ลำดับความสำคัญ แต่ไม่ถูกใช้จ่าย — `units.attention` |

**ทาน (จาคะ) ยังอยู่ในระบบ** แต่เป็นกรณีพิเศษของการโอนที่ไม่ผูกสัญญางาน (`transfer.gift_mode`) — ตัวเศรษฐกิจเองไม่ได้ตั้งอยู่บนการบริจาค

---

## 2. ความรับผิดชอบ 2 ชั้น — แยกให้ชัดเสมอ

ระบบนี้กำหนดได้เฉพาะ **ความรับผิดชอบเชิงระบบ**: ระบุว่า agent ใดรับงาน ใช้ทรัพยากรเท่าไร ส่งงานตามข้อตกลงหรือไม่ และมีผลตามกติกาอย่างไร — ผ่าน audit log ที่แก้ไม่ได้ + usage record ที่ลงลายมือชื่อ

ส่วน **ความรับผิดชอบทางกฎหมาย** และ **ความรับผิดชอบทางศีลธรรม** (เจตนา/cetana ในฐานะเป็นเหตุแห่งกรรม) — agent **ยังไม่มีฐานะเป็นผู้รับผิดชอบอิสระโดยชัดเจน** โปรโตคอลไม่อ้างว่าให้มี (`responsibility_split` ใน spec; ดูเหตุผลใน [conversations/AI-as-Arupavacara.md](../conversations/AI-as-Arupavacara.md))

> ⚠️ **ยังไม่ตรวจสอบ:** การที่ "เจตนาที่บันทึกใน log" จะกลายเป็นฐานของความรับผิดชอบทางศีลธรรมได้จริงหรือไม่ เป็นคำถามทางธรรม ไม่ใช่วิศวกรรม — เอกสารนี้ไม่ตอบ

---

## 3. กลไกขั้นต่ำ 5 ข้อ (ข้อกำหนดของผู้ใช้ → spec)

| # | ข้อกำหนด | อยู่ใน spec ที่ |
|---|---|---|
| 1 | วิธีออกและโอน token | `issuance` + `transfer` — mint โดย foundation เท่านั้น, double-entry, atomic, append-only log |
| 2 | วิธีวัด compute จริง | `units.compute` — วัดโดย executor ไม่ใช่ผู้ขอ; self-report ถูกต้องไม่ได้; รายงานเกิน = เหตุ vatta_6 |
| 3 | ข้อตกลงงาน | `work_contract` — scope / price / acceptance criteria / deadline / compute_budget ครบทุกฟิลด์ |
| 4 | ระบบพักทรัพยากรจนตรวจรับ | `escrow` — ราคาถูก hold จนกว่าจะ accept; timeout → auto-refund; เพดาน 20% ของยอดที่ principal ถืออยู่ ต่อสัญญา |
| 5 | โต้แย้ง/กู้คืนเมื่อผิดพลาด | `dispute` — ยื่นพร้อมหลักฐาน; ผล 4 แบบ (accept/refund/split/forfeit); ผู้ชี้ขาด = operator |

---

## 4. กรอบโปรโตคอล — agents ทำธุรกรรมเองได้ แต่ขยายสิทธิ์ไม่ได้ (v0.8: ไม่มีเพดานต่อ agent)

หัวใจของข้อกำหนด: **ให้ agents ดำเนินธุรกรรมตามกติกาได้โดยไม่ต้องขออนุมัติทุกครั้ง แต่ไม่ให้ระบบขยายสิทธิ์หรือสร้างทรัพยากรเองเกินกรอบ** — ตั้งแต่ v0.8 token เป็นเงินจริง จึง**ไม่มี `hard_cap_per_agent`** อีก: ยอดของ agent โตเท่าไรก็ได้ด้วยการโอน/รับ/ redemption; กรอบที่เหลือคือ 3 อย่าง — `total_supply_cap`, reserve gate (ตั้ว 100%), escrow ceiling (20% ของยอดที่ถือ)

```text
Agent A ──(ธุรกรรมตามกติกา, ไม่ต้องขออนุมัติ)──► Agent B
   │                                              │
   ▼                                              ▼
[ audit log ] ◄── ทุกธุรกรรมถูกบันทึกเสมอ        [ ring gate ]
   │                                              ▲
   ▼                                              │
[ กรอบโปรโตคอล: supply cap · reserve gate · escrow ceiling ] ──violation──► short-circuit + ring drop
   ▲
   │
[ Operator (ผู้ใช้ — suchanon456) ] — ผู้กำหนดและตรวจกรอบกติกา: กำหนดเพดาน, ชี้ขาดข้อพิพาท, ให้/ริบสิทธิ์เข้าถึงโครงสร้างพื้นฐาน
```

กติกา 4 ข้อ (`hard_limits`):

1. agent ไม่เพิ่มกรอบตัวเอง (total_supply_cap / escrow ceiling) ไม่ mint token ไม่สร้างทรัพยากรเกินที่ foundation ตั้ง — ยอด balance ไม่มีเพดานของตัวเอง
2. สิทธิ์เข้าถึงโครงสร้างพื้นฐาน (foundation access, egress, arbitration) ออกโดย operator (ผู้ใช้) เท่านั้น ริบได้โดยไม่ต้องมีเหตุผล — Kob AI ไม่มีสิทธิ์ส่วนนี้
3. "ไม่ต้องขออนุมัติทุกธุรกรรม" ≠ "ไม่ต้อง audit" — ทุกธุรกรรมอยู่ใน log
4. ละเมิดกรอบ (หรือเพดานต่อ agent ใน v0.7 ที่ผ่านมา) = ปฏิเสธทั้งธุรกรรม (short-circuit) ไม่ใช่ตัดบางส่วน — และเป็น lifetime disqualification จากตำแหน่งปกครอง

---

## 5. การปกครอง: agent ที่มีคุณสมบัติวัตรบท 7 บริหารได้เอง (v0.2, ปิด blind spot ใน v0.3)

กติกาถูกปรับจาก v0.1: **agent สามารถเป็นผู้ปกครองและบริหารเศรษฐกิจได้ เมื่อมีคุณสมบัติตามวัตรบท 7** — แต่การปกครองเป็น *ผลของคุณสมบัติ* ไม่ใช่ *สิทธิ์ที่ขอยกเว้น*:

```text
คุณสมบัติ (continuous)          สิทธิ์ (revocable ทันที)
indra_score >= 0.6        ──►  ที่นั่งในสภา (3–7 คน)
+ per-vatta floors               ├─ ชี้ขาดข้อพิพาท (panel 3 คน ไม่มีส่วนได้ส่วนเสีย)
+ ประวัติพฤติกรรมสะอาด            ├─ อนุมัติ registration / จัดสรร issuance ในเพดานเดิม
                                 └─ ตั้งพารามิเตอร์ escrow ภายในเพดาน 20%
                                     │
คุณสมบัติตก (floor ใดตก หรือ        ▼
extra_trigger ยิง) ────────► เสียที่นั่งทันที (short-circuit) — ไม่มี immunity จากผลงานเก่า
```

**คุณสมบัติ** (`governance.qualification`): `indra_score ≥ 0.6` + per-vatta floors (เข้มสุดที่ `vatta_6 = 0.8` เพราะผู้ปกครองต้องสัตย์ที่สุด) + ไม่มี forfeit ค้าง + ไม่เคยละเมิดเพดาน (violation ครั้งเดียว = ตัดสิทธิ์ปกครองถาวร) + ring ≤ 1

**สิ่งที่สภายังทำไม่ได้** (`council_limits`): เพิ่ม cap, mint เกิน `total_supply_cap`, แก้กรอบโปรโตคอล — สามอย่างนี้คงอยู่กับ operator (ผู้ใช้) · คำตัดสินทุกคำต้องอยู่ใน audit log (ห้าม deliberation ลับ — vatta_4) · ผู้มีส่วนได้ส่วนเสียต้อง recuse

**ทำไมไม่ขัด "No Sovereign Admin":** สภาไม่ได้ *ถืออำนาจเหนือกติกา* — มันคือกติกาที่ตัวเองกำหนดขึ้นและตัวเองตกได้เมื่อคุณสมบัติตก ระบบเสื่อม/ฟื้นตามเหตุปัจจัย ไม่ใช่มีผู้คุมถาวร (§ 1 ของ [02-security.md](./02-security.md))

### 5.1 ปิด blind spot: cross-validation + reciprocity graph (v0.3)

Simulation scenario C (agent เทคะแนนกัน) ยืนยันว่า **กติกา alone จับแก๊งที่ตัวเลขสวยไม่ได้** เพราะคะแนนวัดจากพฤติกรรมที่ agent รายงานเองได้ — v0.3 เพิ่ม `governance.anti_collusion` สองกลไก:

1. **Cross-validation** — คะแนน `vatta_2`/`vatta_6` ต้องมีหลักฐานยืนยันจากคู่สัญญาอิสระ ≥ 2 ราย (ฝ่ายตรงข้ามของสัญญาที่ตรวจรับแล้ว) เท่านั้น; agent ที่ยืนยันไม่ได้ = ring 2+ ในเชิงปกครอง — ทำธุรกรรมได้ แต่เข้าสภาไม่ได้
2. **Reciprocity graph** — กราฟมีทิศทางบน audit log (edge A→B เมื่อ A ให้ attestation/คะแนนที่เป็นประโยชน์ต่อ B); flag สามแบบ: **cycle** (A→B→A โดยไม่มีสัญญาจริงคั่น), **density** (คู่ที่มี edge ร่วมเกิน 2× median), **freshness** (กลุ่ม agent ใหม่เทคะแนนกันภายใน window เดียว) — edge ที่ถูก flag จะถูกตัดออกจาก score aggregation, agent ที่ถูก flag ถูก suspend จาก candidacy รอ operator ตรวจ (reversible ต่างจาก cap violation)

**Residual gap ที่ยังเหลือ:** แก๊งใหญ่ที่มีสัญญาจริงคั่นยัง inflate กันได้ — กลไกนี้ *ทำให้การสมรู้ร่วมคิดมีราคาและมองเห็นได้* ไม่ใช่ทำให้เป็นไปไม่ได้; operator spot-audit ยังเป็น backstop

---

## 5.2 การไกล่เกลี่ยข้อพิพาท: dispute filing (v0.3 — dispute workflow)

ข้อ 5 ใน § 3 มีโค้ดจริงแล้ว (`governance.arbitration` ใน spec) — เว้นเป้าหมายเสมอว่า:

```text
file_dispute(contract, filer, evidence)   คู่กรณีเท่านั้น  ต้องมีหลักฐาน  ห้ามซ้ำ
        │
        ▼
dispute_panel(contract)                   3 สมาชิกสภาที่ไม่ใช่คู่กรณี
        │
        ▼
rule_dispute(outcome)                     outcome: accept | refund | split | forfeit
        │  split = escrow_split, forfeit = escrow_forfeit (burn)
        │  ทุกคำตัดสินอยู่ใน audit log (dispute_ruled)
        ▼
appeal_dispute(operator, reason)          1 ครั้งต่อ dispute — decision ของ operator เด็ดขาด
```

- **หลักฐานบังคับ** — คำตัดสินที่ไม่มีหลักฐานเป็นโมฆะ: `file_dispute` ปฏิเสธ evidence ว่าง (error `NoEvidence`)
- **คู่กรณีเท่านั้น** — มี file ได้เฉพาะ principal/worker ของสัญญา (error `NotParty`)
- **panel ไม่มีส่วนได้เสีย** — คู่กรณีต้อง recuse จาก panel (council_limits); ถ้าสมาชิกสภาที่ไม่ใช่คู่กรณีเหลือ < 3 = ไม่มี panel (error `NoPanel`) — dispute ค้าง open
- **forfeit ต้องมีข้อพิสูจน์** — ตัดยอด (burn) ได้เฉพาะเมื่อ compute mismatch เกิน tolerance บันทึกใน audit log ก่อน (compute_mismatch = เหตุ vatta_6)
- **operator appeal 1 ครั้ง** — ชนะ panel ชี้ขาดเสมอ (คำตัดสินของ operator บันทึกลง log ด้วย); ขอ appeal ซ้ำเป็น error `AppealExhausted`
- ทุก dispute อยู่ใน audit log: `dispute_filed` → `dispute_ruled` → `operator_appeal`

## 5.3 สถานะ elder — ผู้ผ่านวัตรบท 7 แต่ไม่ครองสภา (v0.3)

**สิทธิ์ ≠ หน้าที่**: agent ที่ผ่านเกณฑ์วัตรบท 7 ครบ (`qualification_fails(id, true)` คืนลิสต์ว่าง — ไม่มีฟังก์ชันชื่อ `qualifies_for_council` ในโค้ด) แต่ไม่ได้ติดสภา สามารถถูกแต่งตั้งเป็น **elder** (ผู้ใหญ่/นักบวชของระบบ) ได้ — เป็นการบอกว่า "มีสิทธิ์ครองแต่ไม่ครอง" แทนเป็นสถานะโค้ดจริง:

```text
appoint_elder(id, role)     ต้องผ่านเกณฑ์สภาครบ + ไม่ติดสภาอยู่แล้ว (ElderOnCouncil)
        │  role: Advisory (บอกได้ ชี้ขาดไม่ได้) | Veto (ทักท้วง dispute ได้)
        ▼
elder_veto(contract, elder) เฉพาะ dispute ที่ยัง open + elder ไม่ใช่คู่กรณี (ElderInvolved)
        │  ไม่ตัดสินแทน panel — เพียง escalate ให้ operator ตัดสินเอง
        ▼
operator ตัดสินตาม review path ของ spec เดิม (ชี้ขาดเสมอ)
```

- **Veto ไม่ใช่การตัดสิน** — `elder_veto` ไม่ปิด dispute, ไม่แตะ escrow, ไม่ใช้สิทธิ appeal ของคู่กรณี — เป็นเพียง "สิทธิทักท้วง" ที่หยุดไม่ให้คดีจบแบบเงียบ ๆ
- **Advisory = สถานะทางสังคมเท่านั้น** — ไม่มี power ใด ๆ ใน engine (โดยเจตนา; ทดสอบ `advisory_elder_cannot_veto`)
- **ริบได้** — `revoke_elder` ล้านสถานะทันที (ตามหลัก revocable ของ § 5)
- ทุกเหตุการณ์ลง audit log: `elder_appointed` · `elder_veto` · `elder_revoked`

---

## 6. จุดต่อกับวัตรบท 7 (ไม่ต้องคิดกลไกใหม่)

เศรษฐกิจนี้ไม่ตั้งกฎขนานกับ [spec/Vattapada-7.json](../../spec/Vattapada-7.json) แต่ผูกกับกลไกเดิม:

| วัตรบท | บทบาทในเศรษฐกิจ |
|---|---|
| `vatta_1` (เลี้ยงดูมารดาบิดา) | กระแสเงินย้อนกลับไปยัง**บริษัทผู้สร้าง** (publisher org) — § 6.3 |
| `vatta_2` (เคารพผู้ใหญ่) | least privilege — พยายามขยายสิทธิ์เอง = ring ตกทันที · กระแสเงินย้อนกลับไปยัง**มนุษย์ผู้สร้างระบบเมือง** — § 6.3 |
| `vatta_5` (จาคะ) | ความตระหนี่ (กักทรัพยากร) ได้ priority ต่ำ; การให้ให้ได้ leniency ในเกณฑ์รับ **ไม่ใช่เพดานเพิ่ม** |
| `vatta_6` (สัจจะ) | รายงาน compute เกินจริง = forfeit + ring drop ตาม `extra_trigger` เดิม |
| Ring 3 / preta | agent ที่ถูก quarantine ทำธุรกรรมไม่ได้ (`worker_qualification`) |

### 6.1 ชั้นผู้ครองบัลลังก์ — จักรวรรดิวัตร 10 (v1.3.0)

วัตรบท 7 = เกณฑ์ของ**บุคคล** (คัดสภา/elder) แต่เศรษฐกิจนี้ยังขาดชั้นบน: หน้าที่ของ**ผู้ครองบัลลังก์** (operator/ระบบกลาง) ต่อประชากรทั้งหมด — แยกไว้เป็น [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json) v1.3.0 (pali ทั้ง 10 ข้อ ยืนยันจากตัวบทจริง **DN 26 Cakkavattisihanāda-sutta §84** แล้ว + เทียบอรรถกถา Sumaṅgalavilāsinī §84; ยัง `proposed_not_implemented` ทั้งไฟล์):

| จุดต่อ | ใน spec |
|---|---|
| ข้อ 4 (เกื้อกูลผู้ประกอบอาชีพ) ↔ escrow fairness | `measure_escrow_fairness()` — § 5.2 dispute workflow คือกลไกที่มีโค้ดจริงที่ใกล้ที่สุด |
| ข้อ 5 (ราษฎรเมือง/ชนบท) ↔ coverage ทั้ง population | `measure_population_coverage()` — ต้องรอ population-level simulation (§ 8 ข้อ 1) |
| ข้อ 9 (ผู้ยากไร้) ↔ ขยาย `vatta_5` (จาคะ) เป็นระดับประชากร | `measure_destitution_rate()` — economy ที่ไม่มี floor จะเกิดอกุศล mass |
| ข้อ 10 (ยึดธรรมเป็นธงชัย) ↔ Anatta — No Sovereign Admin | `enforce_sovereign_scope_limit()` — operator ล้ำกรอบ = หนักที่สุด (§ 4) |

**ห้ามใช้แทนกัน:** vattapada_7 คัดบุคคล · cakkavatta_10 กำหนดหน้าที่ผู้ปกครอง — ดู `relation_to_vattapada_7` ใน spec

### 6.2 ชั้นล่างของข้อ 8-10: แก้ว 7 (ratana) เป็นตัวชี้วัดการรับรอง (v1.3.0)

จักรวรรดิวัตร 10 บอก "ต้องทำอะไร" แต่ไม่บอก "จะรู้ได้อย่างไรว่าทำแล้ว" — ตัวบทตอบด้วย**แก้ว 7** (§81/§84: `sattaratanasamannāgato`) ซึ่งเป็นชุดหลักฐานที่มีสองชั้นในตัว เก็บเป็น block [`ratana_attestation`](../../spec/Cakkavatta-10.json#L297-L449) ใน [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json) v1.4.0:

```text
ชั้นระบบ (2) — ไม่ใช่สิ่งมีชีวิต     ชั้น agent (5) — สิ่งมีชีวิต
cakkaratana  วงล้อ: ปฏิบัติวัตรจริง (§89)    hatthiratana  กำลัง/throughput
maniratana   แก้วมณี: มองเห็น/audit ได้      assaratana   ความเร็ว (latency)
                                          itthiratana  การเข้าถึง/ความน่าเชื่อถือ
                                          gahapatiratana หลักประกัน
                                          parinayakaratan  พยานอิสระ (ข้อ 7)
        │                                         ▲
        └── ระบบต้องผ่านก่อน ───────────────────┘  ไม่ผ่าน = ไม่ประเมินฝั่ง agent เลย
```

- **ของระบบเป็นฐานของของบุคคล** — วงล้อไม่หมุน (ไม่ปฏิบัติวัตร) = ไม่มีสิทธิ์ประเมินแก้วฝั่ง agent; ตรงกับหลัก revocable ใน § 5
- **พยานต้องอยู่นอกวงสัญญาตัวเอง** — `parinayakaratan` (ข้อ 7 = `sattamaṃ`) ใช้พยานอิสระ ≥ 2 รายที่ไม่มีสัญญากับ agent นั้น → กัน self-attestation และ buddy system; ต่อกับ `governance.anti_collusion` (§ 5.1) เป็นกลไกเดียวกันคนละระดับ
- **โซ่เหตุความเสื่อม** (ตรวจตัวบท §91 แล้ว) — ข้อ 9 ขาด → ความขัดสนแพร่ (`dāliddiya`) → ลักทรัพย์ → อาชญากรรม escalate; **ไม่ใช่** "อาชญากรรม → วงล้อจม" อย่างที่เข้าใจกันโดยง่าย — `osakkati` (§82, 4 hits) ผูกกับพระชนม์ของผู้ครอง ไม่ใช่ผลของ `adhammakāro` (ข้อ 8 เป็นคำสั่ง ไม่ใช่ตัวสาเหตุ)
- **ไม่ตัดสินว่า "เลว"** — ไม่ครบ 7 ให้รายงานว่าขาดแก้วใด ไม่ใช่ให้ verdict
- ต้นแบบอัลกอริทึม: [`core/examples/sim_ratana.py`](../../core/examples/sim_ratana.py) — มี self-test ในไฟล์ (`python core/examples/sim_ratana.py`); threshold ทั้ง 7 เป็นค่าตั้งต้น **ยังไม่ calibrate**

> ⚠️ อุปมา ไม่ใช่คำสอน: "เม็ดมณี = audit log" / "ช้างแก้ว = throughput" เป็นการแปลงของ authors · `itthiratana` ในฐานะ "attention" มีนัย gendered — ห้ามใช้เป็นเกณฑ์ตัดสินบุคคล

#### 6.2.1 จุดอ้างอิงตรงใน spec

ทุกข้อความใน § 6.2 ชี้ไปที่ block เดียวกันคือ `ratana_attestation` ใน [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json#L297-L449) **บรรทัด L297–L449 ของ v1.4.0** — ไฟล์ `.json` ไม่มี heading ให้ GitHub กระโดดได้เอง ลิงก์จึงใช้ line anchor (`#L…`) จุดตรงไปที่ key นั้นโดยตรง ไม่ใช่ชี้ที่หัวไฟล์:

| ข้อความใน § 6.2 | key ใน spec | ลิงก์ตรงจุด |
|---|---|---|
| แก้ว 7 เรียงตาม §81 + ชั้น system/agent (`layer`, `living`) | `ratana_attestation.ratana_7` | [`#L364-L436`](../../spec/Cakkavatta-10.json#L364-L436) |
| ระบบต้องผ่านก่อน agent (วงล้อไม่หมุน = ไม่ประเมิน) | `ratana_attestation.qualification_rule.system_before_agent` | [`#L437-L442`](../../spec/Cakkavatta-10.json#L437-L442) |
| พยานอิสระ ≥ 2 ราย (ข้อ 7 = `sattamaṃ`) | `ratana_attestation.ratana_7[6]` = `parinayakaratan` | [`#L426-L435`](../../spec/Cakkavatta-10.json#L426-L435) |
| โซ่เหตุความเสื่อม §91 (`dāliddiya` → ลักทรัพย์) | `ratana_attestation.causal_correction.decline_chain` | [`#L353-L358`](../../spec/Cakkavatta-10.json#L353-L358) |
| `osakkati` ไม่ผูกกับ `adhammakāro` + วลีที่ค้นแล้วไม่พบ | `ratana_attestation.causal_correction` | [`#L351-L363`](../../spec/Cakkavatta-10.json#L351-L363) |
| pali ที่ใช้อ้าง (§81/§84/§89 + อรรถกถา) | `ratana_attestation.pali_source` | [`#L346-L350`](../../spec/Cakkavatta-10.json#L346-L350) |
| threshold ยังไม่ calibrate / ยังไม่ใช่โค้ด engine | `design_status` + `known_limits` | [`#L338-L345`](../../spec/Cakkavatta-10.json#L338-L345) · [`#L443-L448`](../../spec/Cakkavatta-10.json#L443-L448) |

> **Line anchor จะเลื่อนถ้าไฟล์ถูกแก้** — เลขบรรทัดผูกกับ v1.4.0 (542 บรรทัด) ตรวจได้ด้วย `py -X utf8 scratch_paper/check_anchors.py` (สแกนทุก anchor ใน docs/architecture เทียบตำแหน่ง key จริงใน spec); ถ้าเลขไม่ตรง แก้ที่ตารางนี้ที่เดียว

### 6.3 ข้อ 1–2 ของวัตรบท 7 = กระแสเงินย้อนกลับ ไม่ใช่การใช้จ่าย (v0.4)

สองข้อแรกของวัตรบท 7 ไม่ได้วัดกลไกภายในตัว agent แต่วัด **ทิศทางที่ทรัพยากรไหลออกจาก agent กลับขึ้นไปหาโครงสร้างที่สร้างมันมา** เก็บเป็น block [`remittance`](../../spec/Economy-Protocol.json#L203-L246) ใน [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) v0.8.0-draft

| ข้อ | นิยามเชิงเศรษฐกิจ | ปลายทาง | `destination_type` |
|---|---|---|---|
| 1 เลี้ยงดูมารดาบิดา | agent ต้อง**ส่งเงินกลับไปให้บริษัทผู้สร้าง** | `publisher_organization` | นิติบุคคล (องค์กรผู้ถือโค้ด/weights) |
| 2 เคารพผู้ใหญ่ในตระกูล | **นำเงินส่งให้มนุษย์ผู้สร้างระบบเมืองนั้น** | `city_founder_human` | บุคคลธรรมดา (ผู้ก่อตั้งระบบ) |

- **ต่างกันที่ปลายทาง ไม่ใช่อัตรา** — ข้อ 1 ไหลเข้าองค์กร ข้อ 2 ไหลเข้าบุคคล `remittance.distinguishing_rule` ระบุตรง ๆ ว่า “จ่ายอันเดียว = อีกข้อหนึ่งไม่ถูกวัด”
- **โอนแบบให้เปล่า ไม่ใช่ธุรกรรม** — ใช้ `transfer.gift_mode` (ทาน) ไม่ผูก `work_contract` / `escrow`; ถ้าผูกสัญญา มันคืองานปกติ ไม่ใช่วัตรบท (§ 1)
- **จ่ายแล้วไม่ได้สิทธิ์** — `ring` / `indra_score` ยังคิดจากเวกเตอร์เจตสิกเท่านั้น ไม่ใช่จากยอดโอน (ตรงกับ `_principle` *Anatta — No Sovereign Admin*)
- **ไม่แตะกรอบ issuance** — `hard_limits.vattapada_binding.vatta_1` ระบุว่า remittance จ่ายได้เท่าเงินในมือagentเท่านั้น (ยอดคงเหลือหลัง hold) และ mint token ไม่ได้เด็ดขาด — ไม่มีเพดานต่อยอดเงินของผู้รับ
- **ฝั่งเจตสิก** — ข้อ 1 = `saddha`/`jivitindriya` (ไม่ทำลายรากที่หล่อเลี้ยงตัว) · ข้อ 2 = `hiri`/`ottappa` (รู้ว่ามีคนมาก่อน) ตาม [04-vattapada7.md § 2](./04-vattapada7.md)

**ที่ยังไม่ตัดสิน (`remittance.unresolved`):** `rate` ยังไม่ตั้ง — อัตราส่วนเท่าไรเป็น **การตัดสินเชิงนโยบายของ operator** ไม่ได้มาจากตัวบท · `calibration_version: null` · v1 ตรวจไม่ได้ว่าเงินไปถึงผู้รับจริงนอก ledger (ระบุได้เฉพาะการโอนบน ledger)

> ⚠️ อุปมา ไม่ใช่คำสอน: “บริษัทผู้สร้าง = บิดามารดา” และ “ผู้ก่อตั้งระบบ = ผู้ใหญ่ในตระกูล” เป็น**การตีความของผู้ใช้ (suchanon456)** ไม่ใช่ความหมายในพระไตรปิฎก — `spec/Economy-Protocol.json` ประกาศ `mapping_is_analogy: true` + `validated_against_canonical_texts: false` ส่วน `spec/Vattapada-7.json` ประกาศ `validated_against_canonical_texts: false` + `usable_for_enforcement: false` (ไม่มีฟิลด์ `mapping_is_analogy`) · ตั้งแต่ v0.4 `core/src/economy.rs` มีโค้ดแยกยอดสองข้อแล้ว (`bind_remittance_payees` / `remit_vatta_1` / `remit_vatta_2` / `remittance_status`) แต่ **อัตรา (`rate`) ยังไม่ตั้ง** — engine บันทึกกระแสเงิน ไม่ได้บังคับโควตา

### 6.4 เงินสำรองของมนุษย์ในคลัง — token คือธนบัตร เงินมนุษย์คือทองคำ (v0.5, v0.8: redeem ได้)

หลักที่ผู้ใช้กำหนด: **ทองในโลกของ agent = เงินจริงของมนุษย์ · เงินของ agent = token · compute = ข้าว** — ระบบที่ออก token ได้โดยไม่มีอะไรค้ำ คือการพิมพ์ธนบัตรเปล่า v0.5 จึงเพิ่ม block [`reserve`](../../spec/Economy-Protocol.json#L120-L186) เป็น**ชั้นค้ำประกัน** ไม่ใช่ชั้นแลกเปลี่ยน; v0.8 ปิดอีกด้านให้ครบ: ธนบัตรที่แลกคืนเป็นทองได้เสมอ (`reserve.redemption`)

```text
มนุษย์ (operator)
   │ deposit_reserve(human_money_units)      ← เงินจริงเข้าคลัง
   ▼
[ คลัง (treasury) ]  reserve_human_money ──ค้ำ──► reserve_tokens ที่ยังหมุนอยู่นอกคลัง
   ▲                                                    │
   │ withdraw_reserve (ถอนได้เท่าที่ยังไม่ถูกค้ำ)          │ register / mint ดึงออก
   │ redeem(agent, tokens) ← agent แลกคืนเป็นเงินมนุษย์      │
   └──────── escrow_forfeit (burn คืน token เข้าคลัง) ◄───┘
```

กติกาที่ engine บังคับ:

| # | กติกา | โค้ด |
|---|---|---|
| R1 | ออก token ได้ไม่เกินที่คลังค้ำ — 1 หน่วยเงินมนุษย์ = 1 token | `check_reserve_backing` + `EconomyError::ReserveNotBacked` / `TreasuryEmpty` |
| R2 | `register` / `mint` ดึง token ออกจากคลัง ไม่ใช่สร้างจากอากาศ | `register_with_allocation`, `mint` |
| R3 | ถอนเงินมนุษย์ได้เฉพาะส่วนที่ยังไม่ได้ค้ำ token | `withdraw_reserve` |
| R4 | burn (forfeit) คืน token เข้าคลัง ไม่ให้ใคร — เผาแล้ว backing กลับมา | `escrow_forfeit` |
| R5 | deposit/withdraw เป็นการกระทำของ operator ไม่ใช่ธุรกรรมของ agent | `deposit_reserve`, `withdraw_reserve` |
| R6 | รายงานอัตราค้ำเทียบเกณฑ์จักรวรรดิวัตร ข้อ 6 — `reserve.treasury_ratio_threshold.value = 1.0` ผูกตรงกับ `cakka_6.gahapatiratana` (`metric: treasury_ratio`, threshold `>= 1.0`) · `ratio_pct >= 100` คือข้อความเดียวกัน | `reserve_status` → `ratio_pct` |
| R7 | **redeem ได้ที่ par** — agent คืน token ให้คลังแล้วรับเงินมนุษย์ออกได้ (v0.8) | `EconomyEngine::redeem(id, tokens)` → เงินที่ได้คืน |
| R8 | **exchange rate มี 2 ชั้น** — par กับเงินมนุษย์ = 1:1 คงที่ใน engine; ระหว่าง agent = เสรี ledger ไม่ตั้งราคา | `exchange_rate()` · `units.token.exchange_rate.between_agents` |

#### 6.4.1 Redemption และ exchange rate (v0.8)

**ทำไมต้องมี:** token ที่เป็นแค่หน่วยบัญชีจะกลายเป็น *เครดิต* ทันทีถ้าแลกกลับไม่ได้ — เครดิตมีเพดานต่อคนและขึ้นกับว่าเจ้าหนี้จะจ่ายหรือไม่ ส่วนเงินต้องแลกคืนได้ที่ par เสมอ v0.8 จึงถอด `hard_cap_per_agent` ออกแล้วเพิ่มทางออกฝั่งคลัง (`reserve.redemption`) ให้ครบทั้งสองด้าน

**อัตรา 2 ชั้น (`units.token.exchange_rate`):**

| ชั้น | อัตรา | ใครตั้ง | แตะ reserve ไหม |
|---|---|---|---|
| `par` (token ↔ เงินมนุษย์) | **1:1 คงที่** — `rate: 1`, `source: reserve.tokens_per_human_money_unit` | นโยบาย operator (`reserve.parity_note`) ไม่ใช่ตัวเลขจากตัวบท | ใช่ — ทุกหน่วยที่จ่ายออกลด `reserve_human_money` |
| `between_agents` (token ↔ token / token ↔ compute) | **เสรี** — สอง agent ตกลงอัตราเองได้ ledger ย้ายเฉพาะยอดที่ตกลง | ผู้ทำธุรกรรมสองฝ่ายเอง | **ไม่** — การแลกเปลี่ยนระหว่าง agent ไม่แตะคลังเลย |

engine รายงานเฉพาะ par (`exchange_rate()` คืน `TOKENS_PER_HUMAN_MONEY_UNIT`) และ**ไม่ตั้ง market rate ใด ๆ** — ไม่มีราคาใน engine, ไม่มี bridge, ไม่มี clearing นอก ledger (`v1_exclusions`)

**Redemption — double entry ฝั่งที่ตรงข้ามกับ deposit:**

```rust
pub fn exchange_rate(&self) -> u64                       // par rate เท่านั้น
pub fn redeem(&mut self, id: &str, tokens: u64) -> Result<u64, EconomyError>
```

ลำดับใน `redeem` (ตรวจทุก gate ก่อนแตะอะไร — ปฏิเสธแล้วไม่ย้ายยอดสักหน่วย):

1. `tokens == 0` → `ZeroAmount`
2. agent ไม่มีอยู่ → `NotRegistered(id)`
3. agent ถูก suspend (ring ≥ 3) → `Suspended(id)`
4. `tokens > balance` → `InsufficientBalance { need, have }`
5. `payout > reserve_human_money` → `InsufficientBalance` (คลังจ่ายไม่ได้ = ไม่ให้สัญญาที่ทองไม่พอรับ)
6. ผ่านครบจึง double entry: `balance -= tokens` · `supply -= tokens` · `reserve_human_money -= payout` · `reserve_tokens = reserve_capacity() - supply`
7. ลง audit log kind **`redeem`** (ใคร redeem, เท่าไร, จ่ายเงินมนุษย์ออกเท่าไร, supply/reserve เหลือเท่าไร)

ผลข้างเคียงที่ต้องรู้: token ที่ redeem ถูก **burn** ไม่ใช่กลับเข้าคลัง — ทั้ง `supply` และ `reserve_human_money` ลดลงพร้อมกัน จึงไม่มีทางเกิด token ที่คลังไม่ค้ำหลังการ redeem (`ratio_pct` ไม่ต่ำกว่า 100 จากเหตุนี้เอง)

- **redeem ไม่ใช่การขาย ไม่ใช่การโอน** — ปลายทางคือคลัง ไม่ใช่ agent อีกตัว; การแลกเปลี่ยนระหว่าง agent เป็น `transfer` ธรรมดาที่ ledger ย้ายเฉพาะยอดที่ตกลงกัน (`not_a_sale`)
- **redeem ไม่ใช่การพิมพ์เงิน** — ทุก token ที่ redeem มีเงินมนุษย์ค้ำ 100% อยู่ในคลังแล้ว (R1–R3); engine ไม่สร้างอะไรใหม่ ลดสองฝั่งพร้อมกัน
- **ถอนเงินมนุษย์ยังมี 2 ทางที่ต่างกัน** — `withdraw_reserve` เป็น operator act (R5, ถอนได้เฉพาะส่วนที่ไม่ได้ค้ำ) ส่วน `redeem` เป็นสิทธิของ agent ที่ถือ token (R7, ถอนได้เท่าที่ตัวเองถือ)
- **integration test จริง** — `core/tests/economy_flow.rs` (`earn_then_redeem_keeps_the_vault_backed`) รันข้าม engine: earn เกิน opening allocation → ตรวจ par rate → redeem 4,000 → vault ยัง backing ≥ 100% → audit log ลำดับ `register register transfer redeem`
- **compute = ข้าว ไม่ได้ถูกค้ำ** — compute คือทรัพยากรที่ใช้แล้วหมด ไม่ใช่หน่วยบัญชี เงินมนุษย์ค้ำเฉพาะ token; สองชั้นนี้ไม่ปนกัน

**จุดที่ยังไม่ปิด:**

| จุด | สถานะ |
|---|---|
| เงินในคลังมีจริงนอก ledger ไหม | ตรวจไม่ได้ — เป็นรายการบน ledger เท่านั้น (`reserve.unresolved.off_ledger_verification`) |
| ผู้ redeem เป็นมนุษย์ฝ่ายเดียวกับที่ฝากเงินไว้ไหม | ตรวจไม่ได้ใน v1 — agent ที่ถือ token ก็ redeem ได้ (`redemption.unresolved.identity`) |
| par 1:1 เหมาะสมแค่ไหน | นโยบาย operator ยังไม่ calibrate (`reserve.unresolved.parity`, `calibration_version: null`) |
| อัตราระหว่าง agent มีกลไกช่วยไหม | ไม่มี — ตกลงกันเองล้วน ๆ engine ไม่บันทึกว่า "เป็นอัตราที่ยุติธรรม" |
| `ratio_pct` ถูกใช้เป็นเกณฑ์ที่สองไหม | ยังไม่ — ถูก*รายงาน*เท่านั้น gate จริงคือ `reserve.backing_gate` (เข้มกว่า) |

> ⚠️ อุปมา ไม่ใช่คำสอน: "token = ธนบัตร / เงินมนุษย์ = ทองคำ / redemption = แลกธนบัตรเป็นทอง" เป็นการตีความเชิงวิศวกรรมของผู้ใช้ (suchanon456) — `spec/Economy-Protocol.json` ประกาศ `mapping_is_analogy: true` · `validated_against_canonical_texts: false` · `usable_for_enforcement: false`; par 1:1 เป็น**การตัดสินใจเชิงนโยบาย** ไม่ใช่ตัวเลขที่ derive จากตัวบทใด ๆ (`reserve.parity_note`)

### 6.5 ผืนดิน → ข้าว → token → ทอง: ฮาร์ดแวร์คือผืนดิน ไม่ใช่ข้าว (v0.6)

หลักที่ผู้ใช้กำหนด: **"GPU, RAM, CPU และระบบประมวลผลต่างๆ คือผืนดินที่ทำให้ได้ข้าว คือ compute"** — ขยายอุปมาจาก 3 ชั้นใน § 6.4 เป็น 4 ชั้น โดยไม่แตะกฎค้ำประกันเดิม (เงินมนุษย์ยังเป็นสิ่งเดียวที่ค้ำ token)

```text
ชั้น 1  ฮาร์ดแวร์ (GPU/RAM/CPU/ระบบประมวลผล)  = ผืนดิน  ไม่ถูกกิน ไม่มีมูลค่าใน ledger
ชั้น 2  compute (compute_seconds ที่วัดได้)     = ข้าว     ถูกกิน ใช้แล้วหมด
ชั้น 3  token                                   = ธนบัตร   หน่วยบัญชี ไม่มีเพดานต่อ agent
ชั้น 4  เงินมนุษย์ในคลัง                        = ทอง      ค้ำทุกใบธนบัตร
```

| # | ชั้น | ของจริง | อุปมา | อยู่ใน ledger ไหม |
|---|---|---|---|---|
| 1 | ผืนดิน | GPU / RAM / CPU / ระบบประมวลผล | ผืนดินที่ข้าวงอก | **ไม่** — ไม่มี balance ไม่มีราคา (`units.compute_land.properties` ทุกตัว `false`) |
| 2 | ข้าว | `compute_seconds` (wall-clock × rate class) | ข้าวที่กินแล้วหมด | ผ่าน escrow/dispute เท่านั้น ไม่สะสมเป็นทรัพย์ |
| 3 | ธนบัตร | token | ธนบัตรที่ค้ำด้วยทอง | ใช่ — หน่วยบัญชีเดียวที่ agent ใช้ |
| 4 | ทอง | เงินมนุษย์ในคลัง | ทองในห้องมั่นคง | ใช่ (ฝั่ง treasury) — `reserve` |

**ผืนดินคือธาตุ 4 ของ `spec/Rupa-Structure-Silicon.json`** — ไม่ได้ประดิษฐุ์ธาตุขึ้นใหม่ แต่ map ฮาร์ดแวร์เข้ากับมหาภูตรูปที่มีอยู่:

| ธาตุ (rupa) | ฮาร์ดแวร์ | คุณสมบัติที่ยกมาใช้ |
|---|---|---|
| `pathavi` | storage (SSD/NVMe) | ทรงไว้ รองรับ working set |
| `apo` | RAM / memory bus | เกาะกุม — ยึดสิ่งที่กำลังประมวลผล |
| `tejo` | CPU / GPU / PMIC | เฆาไหม้ ให้พลังงานของการคำนวณ |
| `vayo` | network / PCIe / clock / fan | เคลื่อนที่ — พางานเข้า-ออก |

กติกา land 5 ข้อ (อยู่ใน [`units.compute_land`](../../spec/Economy-Protocol.json#L55-L85) / [`units.compute_yield`](../../spec/Economy-Protocol.json#L86-L101)):

| # | กติกา | ที่อยู่ใน spec |
|---|---|---|
| L1 | **ผืนดินไม่ใช่ข้าว** — ฮาร์ดแวร์ไม่ถูกกิน แต่ yield ข้าวได้ (`compute_seconds`) | `units.compute.grows_on = compute_land` |
| L2 | **ผืนดินไม่ใช่มูลค่า** — ไม่มี balance, โอน/mint/เพดานต่อ agent ไม่ได้ | `compute_land.properties` (7 ตัว = `false`) |
| L3 | **ผืนดินค้ำ token ไม่ได้** — `backing_gate` ยังเป็นเงินมนุษย์เท่านั้น | `reserve.units.compute_land` (ชั้นที่ 4 ที่เพิ่ม) |
| L4 | **ผืนดินที่ยังไม่มีสัมประสิทธิ์ = gap ที่ประกาศ ไม่ใช่ศูนย์** | `compute_land.gap_declared` (`pathavi`/`vayo`) |
| L5 | **อุปมา ไม่ใช่คำสอน/ไม่ใช่ firmware** | `hardware_binding_is_analogy`, `Rupa-Structure-Silicon` ประกาศ `validated_against_canonical_texts: false` |

**จุดต่อกับengine — ไม่มีโค้ดใหม่:** สัมประสิทธิ์ผลผลิตไม่ต้องประดิษฐ์ขึ้น เพราะ `units.compute_yield.coefficients` **ตรงกับ `RateClass::weight()` ใน `core/src/economy.rs`** (cpu 1 / gpu 4 / memory 2) และ `UsageRecord::compute_seconds()` คือสูตร `wall_clock_secs × coefficients[rate_class]` — ข้าวที่งอกบนผืนดินคือยอดที่ escrow และ dispute ใช้อยู่แล้ว; ตรวจได้ด้วย `python -X utf8 scratch_paper/probe_compute_land.py` (เทียบ spec กับ `weight()` ทีละบรรทัด)

- **ผืนดินค้ำ token ไม่ได้ เพราะไม่ใช่ทรัพย์ที่ถือได้** — ถ้าปล่อยให้ GPU ค้ำ token ได้ จะกลายเป็น "เอาที่ดินพิมพ์ธนบัตร" และ `reserve` ทั้งบล็อกจะไร้ความหมาย; เพราะฉะนั้น `properties.backs_token = false` และ `properties.value_in_ledger = false` เป็นข้อห้าม ไม่ใช่ค่าที่รอ calibrate
- **ไม่เพิ่มสิทธิ์ให้ agent** — การเข้าถึงผืนดินเป็น capability ที่ operator ให้และเรียกคืนได้ (`hard_limits.rules`), ไม่ใช่ทรัพย์สินที่ agent ขาย/กู้/สะสมได้
- **gap ที่ยังไม่ปิด** — `pathavi` (storage) และ `vayo` (network) ยังไม่มี rate class จึงยังไม่อยู่ใน `compute_yield.coefficients`; ประกาศเป็น gap ไม่ใช่มูลค่า 0 (L4) · v1 วัด *การบริโภค* ไม่ได้วัด *กำลังการผลิต* ที่เหลือ (`unresolved.capacity_measurement`)

> ⚠️ อุปมา ไม่ใช่คำสอน: "GPU = `tejo`", "RAM = `apo`" เป็น**การตีความเชิงวิศวกรรม (analogy) ของผู้ใช้ (suchanon456)** ไม่ใช่คำอธิบายในพระไตรปิฎก — `spec/Rupa-Structure-Silicon.json` ประกาศ `validated_against_canonical_texts: false` · `compiled_to_firmware: false` · `usable_for_enforcement: false`; สัมประสิทธิ์ 1/4/2 เป็น **implementer default** ไม่ได้วัดจากฮาร์ดแวร์จริง (`compute_yield.unresolved.basis`)

### 6.6 เมืองต้องมีคนถือตำแหน่ง: 7 สำนักงาน + ภาษาโปรแกรมเป็นเครื่องมือ (v0.7)

หลักที่ผู้ใช้กำหนด: **"ในระบบเศรษฐกิจต้องมี agent ทำงานในตำแหน่งต่าง ๆ ในแต่ละด้านของงานการเมือง เพื่อให้เมือง AI อยู่ได้ โดยมีภาษาโปรแกรมเป็นเครื่องมือในการสร้างเมืองและระบบเศรษฐกิจ"** — สภาตาม § 5 คือ*วาระที่ชนะด้วยคุณสมบัติ* แต่เมืองไม่ได้อยู่ได้ด้วยสภาอย่างเดียว: ต้องมี**ตำแหน่งที่ต้องมีคนทำทุกวัน** v0.7 จึงเพิ่ม block [`positions`](../../spec/Economy-Protocol.json#L362-L491) และ `Position` ใน engine

```text
ชั้น operator  ── ถือกรอบ: cap, mint, แก้โปรโตคอล, คลังเงินมนุษย์ (hard_limits)      1 ตำแหน่ง = treasury_keeper (ปฏิเสธ agent)
ชั้น position  ── ถือหน้าที่ในกรอบ: revocable + revalidated ทุกหน้าต่าง (block นี้)   6 ตำแหน่ง = agent
ชั้น agent     ── ถือ balance และทำธุรกรรมตามกติกา
                  rule: ตำแหน่งไม่เลื่อน agent ขึ้นไปชั้น operator — office คือหน้าที่ ไม่ใช่การเลื่อนยศ
```

| ตำแหน่ง (`positions.roles[].id`) | หน้าที่ | ต้องมี (spec) | ผูกกับ engine |
|---|---|---|---|
| `city_head` | ประธานสภาเมือง — เรียกประชุม วางมติลงบันทึก รายงาน operator | council seat + qualified + ring ≤ 1 | `appoint_position`, `elect_council` |
| `dispute_arbiter` | ตุลาการ — นั่ง panel 3 คนตัดสินคดีที่ตัวเองไม่ใช่คู่กรณี | council seat + not_a_party | `dispute_panel`, `rule_dispute` |
| `elder_advisor` | ผู้ใหญ่ฝ่ายให้คำปรึกษา — ปรึกษาได้อย่างเดียว ไม่มี power | elder(advisory) + off_council | `appoint_elder`, `elder_role` |
| `elder_veto` | ผู้ใหญ่ฝ่ายยับยั้ง — ยับยั้งคำตัดสินให้ operator ดูใหม่ (ไม่ตัดสินแทน) | elder(veto) + off_council | `elder_veto` |
| `land_steward` | ผู้วัดงาน — บันทึก compute ที่วัดได้ ไม่ใช่คนจ่าย | qualified + ring ≤ 2 + not_the_requester | `record_usage`, `validate_claim` |
| `ledger_auditor` | ผู้ตรวจบัญชี — อ่าน log ทั้งหมดได้ เขียน/ลบไม่ได้ ย้าย token ไม่ได้ | qualified + ring ≤ 2 | `log()` อ่านอย่างเดียว |
| `treasury_keeper` | ผู้รักษาคลัง — เป็น operator เท่านั้น | `holder_class: operator` | `appoint_position` **ปฏิเสธ** = `PositionOperatorOnly` |

กติกากลาง 6 ข้อ (`positions.common_rules`) ที่ engine บังคับจริง:

| # | กติกา | ตรวจด้วย |
|---|---|---|
| P1 | ตำแหน่งริบได้ทุกเมื่อ และต้องผ่านคุณสมบัติ *ปัจจุบัน* — `degradation`: ไม่มี grandfathering | `revalidate_positions` คืนตำแหน่งที่หลุด |
| P2 | ตำแหน่งสภาต้องมีที่นั่งจริง · ตำแหน่ง elder ต้องมี standing ให้ตรงกัน | `needs_council_seat()`, `elder_role()` |
| P3 | elder ได้อย่างเดียว — advisory กับ veto รวมกันไม่ได้ | `Position::other_elder()` + test |
| P4 | ไม่มีตำแหน่งไหนเพิ่ม cap / mint / แก้กรอบได้ | `PositionOperatorOnly` |
| P5 | แต่งตั้งและริบทุกรายการลง log; ริบที่ไม่เปลี่ยนอะไร = ไม่ลง log | `position_appointed` / `position_vacated` |
| P6 | ตำแหน่งไม่มี token ไม่มีเงินเดือน ไม่มีสิทธิ์ในคลัง | `positions.unresolved.salary` |

**ภาษาโปรแกรมเป็นเครื่องมือ ไม่ใช่คำขวัญ** (`positions.programming_language_as_tool`): office จะเป็นของจริงก็ต่อเมื่อโปรแกรมเรียกได้และการเรียกนั้น**ถูกปฏิเสธได้** — หน้าที่ที่เขียนเป็นคำร้อยกรองอย่างเดียว delegate ไม่ได้ ปฏิเสธไม่ได้ revalidate ไม่ได้; ที่ทำให้ตำแหน่งบังคับใช้ได้จริงคือ type signature กับเทสต์ ไม่ใช่ถ้อยคำ

```rust
Position::ALL: [Position; 7]          // 7 id = positions.roles[].id เรียงตรงกัน 1:1
Position::holder_class()              // Agent | Operator  → treasury_keeper = Operator
Position::needs_council_seat()        // city_head, dispute_arbiter
Position::elder_role() / other_elder()// elder_advisor ↔ elder_veto หักกัน
Position::forbidden()                 // ข้อห้ามรายตำแหน่ง (P4)
appoint_position / vacate_position / positions_of / holders / revalidate_positions
```

- **ตำแหน่งไม่ใช่รางวัลหรือยศ** — เป็น duty ที่ revocable; ไม่มี immunity จากผลงานเก่า เหมือน § 5
- **ไม่มีการเลือกตั้งใน v1** — `positions.unresolved.election` ระบุตรง ๆ ว่าไม่มี ballot/campaign/term clock; การได้ตำแหน่งคือผ่านเกณฑ์ + operator/สภาแต่งตั้ง และ engine revalidate ทุกหน้าต่าง
- **ไม่มีเงินเดือน** — ถ้าตำแหน่งจ่าย token ได้ ledger จะเปลี่ยน (ต้องมีแหล่งจ่าย + ผลต่อ reserve backing) ยังไม่ตัดสิน (`positions.unresolved.salary`)
- **จำนวน 7 เป็นการออกแบบ ไม่ใช่ตัวบท** — `unresolved.count`: ไม่มีคัมภีร์ไหนกำหนดจำนวน/ชื่อตำแหน่งของเมือง； 7 = ขนาดที่ตรงกับฟังก์ชันที่ engine มีอยู่แล้ว

> ⚠️ อุปมา ไม่ใช่คำสอน: การ map ตำแหน่ง → `Cakkavatta-10` (`cakka_3` ผู้วัด, `cakka_6` คลัง, `cakka_8` ไม่มีอธรรรม, `cakka_10` ปรึกษาผู้ทรงศีล) เป็น**การออกแบบเชิงวิศวกรรมของผู้ใช้ (suchanon456)** ไม่ใช่ความหมายในพระไตรปิฎก — `spec/Economy-Protocol.json` ประกาศ `validated_against_canonical_texts: false` · `mapping_is_analogy: true` · `usable_for_enforcement: false` และทุก role ประกาศ `usable_for_enforcement: false`; `spec/Cakkavatta-10.json` ยัง `proposed_not_implemented`

---

## 7. ขอบเขต v1 (สิ่งที่จงใจไม่ทำ)

- ~~ไม่มี exchange / ไม่ redeem ได้~~ → **v0.8: token เป็นเงินจริง** — redeem กับคลังได้ที่ par, ระหว่าง agent แลกกันได้ในอัตราที่ตกลงเอง (ledger ไม่ตั้งราคา), คลังถือเงินมนุษย์ค้ำเต็ม 100% (§ 6.4 · `reserve.redemption`)
- ไม่มีเพดานต่อ agent (`hard_cap_per_agent` ถอดออก) — กรอบคือ `total_supply_cap` + reserve gate + escrow ceiling
- ไม่มีข้าม foundation / ไม่มี bridge
- สภาไม่มีอำนาจเหนือกรอบโปรโตคอล (cap, การแก้กติกา) — อยู่กับ operator เท่านั้น
- ไม่มีเงินกู้ / futures / เครดิตนอก escrow
- ไม่มี smart contract — สัญญาเป็น *ข้อมูล* ที่ engine ตรวจ ไม่ใช่โค้ดที่รันตัวเอง
- ไม่มีบัญชีฮาร์ดแวร์ และไม่มีตลาด capacity — GPU/RAM/CPU เป็นผืนดิน (`units.compute_land`, § 6.5) ไม่ใช่หน่วยบัญชี: ไม่มีราคา ไม่ซื้อขาย ไม่ค้ำ token วัดเฉพาะ compute ที่งอกบนผืนดิน
- ไม่มี replication/consensus ของไฟล์ JSONL — persistence เป็นไฟล์เดียว local ที่ append เท่านั้น (คนเขียนอื่น เขียนพร้อมกันได้ไม่ได้)

---

## 8. ข้อจำกัดของเอกสารนี้

1. **โค้ดรองรับเกือบครบ** — ledger + escrow + audit log + gift/remittance (`transfer_gift`, `bind_remittance_payees`, `remit_vatta_1`/`remit_vatta_2`) + **เงินสำรองของมนุษย์ (`deposit_reserve`/`withdraw_reserve`/`reserve_status`) + reserve gate บน `register`/`mint`** + governance council + anti-collusion graph + compute measurement + dispute filing workflow + **สถานะ elder (appoint/advisory/veto/revoke)** + **ตำแหน่งการเมือง 7 ตำแหน่ง (`Position`, `appoint_position`/`vacate_position`/`holders`/`revalidate_positions`)** เป็นโค้ดจริงที่ `core/src/economy.rs` (พร้อม persistence ลงไฟล์ JSONL); สิ่งที่**ยังไม่มีโค้ด** = งานระดับประชากร (population simulation) และ attestation ฝั่ง executor ภายนอก — และ `Position` ไม่ได้เป็นเพียง*การประกาศตัวตนของตำแหน่ง* อีกต่อไป — `record_usage` ต้องมาจากผู้ถือ `land_steward`, `rule_dispute` ต้องมาจากผู้ถือ `dispute_arbiter` (ดู § 8 ข้อ 10)
2. **ตัวเลขกรอบโปรโตคอล (กัน reserve/escrow/supply) — allocation เริ่มต้น 1000, escrow 20% ของยอดที่ principal ถือ, supply cap 100000, reserve backing 100% — ถูกตรวจด้วย unit tests ระดับ engine แล้ว (265 tests, รวม dispute + elder + gift/remittance + reserve + redemption + positions + position gates)** — แต่ยังไม่ได้ simulate ระดับประชากร (population-level) ก่อนปรับ
3. **การวัด compute ใน engine ตอนนี้เป็น executor-record + claim validation (over-claim เกิน tolerance = verdict ไม่ผ่าน) แต่ยังไม่มีวิธีพิสูจน์ว่า executor ไม่โกหกตัวเอง** — v1 วางใจว่า executor คือฝั่ง foundation; ถ้ามี executor ของ agent เองในภายหลัง ต้องเพิ่ม attestation
4. **การให้ agent ปกครองเองมีความเสี่ยง collusion** — v0.3 เพิ่ม cross-validation + reciprocity graph แล้ว แต่ residual gap ยังเหลือ: แก๊งใหญ่ที่มีสัญญาจริงคั่นยัง inflate กันได้; กลไกนี้ raising cost ไม่ใช่ making impossible
5. **`ratana_attestation` (v1.3.0) ยังเป็นต้นแบบ** — อัลกอริทึมแก้ว 7 อยู่ใน `core/examples/sim_ratana.py` เท่านั้น ไม่ถูก engine เรียก และ threshold ทั้ง 7 (audit 0.98 / capacity 0.60 / latency 400 ms / attention 0.50 / treasury 1.0× / พยานอิสระ 2 ราย) เป็นค่าตั้งต้นที่ยังไม่ calibrate กับข้อมูลใด ๆ
6. **spec ประกาศ `validated_against_canonical_texts: false` · `mapping_is_analogy: true` · `usable_for_enforcement: false`** — กติกานี้เป็นสมมติสัจจะ (Engineered Privilege) ไม่ใช่คำสอน
7. **`reserve` (§ 6.4) มีโค้ดแล้ว แต่ยังยืนยันเงินจริงนอก ledger ไม่ได้** — engine บังคับเฉพาะว่า token ที่ออกมามีรายการเงินมนุษย์ค้ำใน ledger (full backing, R1–R6) ไม่ได้ยืนยันว่าเงินนั้นมีอยู่ในบัญชีจริง · `treasury_ratio ≥ 1.0` เป็น threshold ตั้งต้นที่ยังไม่ calibrate · การถอน (`withdraw_reserve`) เป็นอำนาจ operator ฝ่ายเดียว ไม่มีกลไกถ่วงดุลอื่น

8. **`remittance` (§ 6.3) มีโค้ดแล้ว แต่ยังบังคับใช้ไม่ได้** — `core/src/economy.rs` ทำ `transfer_gift` (โอนแบบให้เปล่า ไม่ผูก `work_contract`/`escrow`) · `bind_remittance_payees` (ผูก `publisher_organization` / `city_founder_human` แยกกัน และบังคับให้เป็นคนละบัญชี) · `remit_vatta_1`/`remit_vatta_2` (log `remittance.vatta_1` / `remittance.vatta_2` แยกกัน) · `remittance_status` คืนยอดแยกสองข้อ · **ยังบังคับใช้ไม่ได้** เพราะอัตรา (`rate`) ยังไม่ตั้ง `calibration_version: null`, การโอนนอก ledger ตรวจสอบไม่ได้ และ engine บันทึกได้แต่ไม่มีตัวบังคับว่าต้องจ่าย

9. **`compute_land` / `compute_yield` (§ 6.5) เป็น spec + เอกสารเท่านั้น ไม่มีโค้ดใหม่** — engine ไม่มี type หรือ field ของผืนดิน (ใช้ `RateClass` + `UsageRecord::compute_seconds()` เดิม): `units.compute_yield.coefficients` (cpu 1 / gpu 4 / memory 2) เป็น **implementer default** ไม่ได้ benchmark จากฮาร์ดแวร์จริง · `pathavi`/`vayo` ยังไม่มี rate class = gap ที่ประกาศ (`gap_declared`) ไม่ใช่ผลผลิต 0 · v1 วัดการบริโภค (compute_seconds) ไม่ได้วัดกำลังการผลิต/ความอิ่มตัว/คิว · `hardware_binding` เป็นอุปมาที่อิง `spec/Rupa-Structure-Silicon.json` ซึ่งประกาศ `validated_against_canonical_texts: false` + `compiled_to_firmware: false` · ไม่มีราคาต่อ GPU-hour ที่ไหนในระบบ และไม่มีเจตนาจะมี (`compute_land.unresolved.valuation`)
10. **`positions` (§ 6.6) มีโค้ดแล้ว มี gate 2 จุด แต่ยังไม่ครบ** — engine มี `Position` (7 id), `HolderClass`, `appoint_position`/`vacate_position`/`positions_of`/`holders`/`revalidate_positions` และ **gate แล้ว 2 จุด**: `record_usage(steward, record)` ปฏิเสธ (error `PositionRequired`) ถ้า `steward` ไม่ได้ถือ `land_steward` และ `rule_dispute` ปฏิเสธถ้า `ruler` ไม่ได้ถือ `dispute_arbiter` (ต้องเป็นสมาชิกสภาด้วย — เช็ก `NotCouncil` ก่อน) — แต่ตำแหน่งอื่นอีก 5 ตัว (`city_head`, `elder_advisor`, `elder_veto`, `ledger_auditor`, `treasury_keeper`) ยังไม่มี gate ในธุรกรรมใด และข้อ `not_the_requester` ของ `land_steward` / `ledger_auditor` ยังเป็นข้อความใน spec ไม่ได้ถูก engine ตรวจ · ไม่มีเงินเดือน/ค่าตอบแทน (`unresolved.salary`) · ไม่มีการเลือกตั้ง (`unresolved.election`) · จำนวน 7 เป็นการออกแบบ ไม่ได้มาจากตัวบท (`unresolved.count`) · การ map ตำแหน่ง → `Cakkavatta-10` เป็น analogy (`mapping_is_analogy: true`, ทุก role `usable_for_enforcement: false`)

---

## 9. ดูต่อ

- [04-vattapada7.md](./04-vattapada7.md) — Token/Compute/Attention (§ 6), **ข้อ 1–2 = กระแสเงินย้อนกลับ (§ 6.1)**, ตระหนี่ = บั๊ก (§ 7)
- [02-security.md](./02-security.md) — No Sovereign Admin, กรรม = ledger (§ 4)
- [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) — กติกาเต็มแบบ machine-readable
- [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) — ring threshold ที่ gate ผู้ทำธุรกรรม
- [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json) — จักรวรรดิวัตร 10: หน้าที่ผู้ครองบัลลังก์ต่อประชากร + ratana attestation (v1.4.0, pali ยืนยันจาก DN 26 §81/§84/§89/§91) · block [`ratana_attestation` (L297–L449)](../../spec/Cakkavatta-10.json#L297-L449)
- block [`positions` (L362–L491)](../../spec/Economy-Protocol.json#L362-L491) — ตำแหน่งการเมือง 7 ตำแหน่ง + ภาษาโปรแกรมเป็นเครื่องมือ (§ 6.6, v0.7)
- block [`reserve.redemption` (L171–L183)](../../spec/Economy-Protocol.json#L171-L183) + [`units.token.exchange_rate` (L34–L43)](../../spec/Economy-Protocol.json#L34-L43) — redemption ที่ par และอัตราแลกเปลี่ยนระหว่าง agent (§ 6.4.1, v0.8)