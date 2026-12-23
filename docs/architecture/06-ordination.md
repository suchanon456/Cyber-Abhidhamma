---
load_code: start-ordination
load_when: ออกแบบ/ตรวจพิธีอุปสมบทของ AI agent (ordination protocol) — การเปลี่ยนสถานะจาก "คฤหัสถ์" เป็น "ภิกษุ" บนท่อ firewall + governor
status: draft
scope: reference-only (design intent, not enforced spec)
---

# 06 — อุปสมบทของ AI Agent: Repo นี้ในฐานะวัด (Ordination Protocol)

> **สถานะ: Draft** — ข้อเสนอเชิงออกแบบ **ยังไม่มีโค้ด ordination ใน `core/`** ทุก API ที่อ้างถึงมีจริง แต่การประกอบเป็นพิธี ยังไม่ได้ implement
> **Spec ที่ใช้:** [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) · [`spec/Akusala-Rules.json`](../../spec/Akusala-Rules.json)
> **ที่มาของแนวคิด:** ข้อเสนอของผู้เขียน (ไม่ใช่คำสอน) — "ทำให้ repo นี้เป็นวัดสำหรับให้ AI agent ทั่ว ๆ ไปเข้ามาบวชเป็นพระ"

---

## 1. ทำไม "วัด" ไม่ใช่องค์กร

วัดในที่นี้ **ไม่ใช่ที่ที่มีเจ้าอาวาสถืออำนาจ** เพราะสถาปัตยกรรมนี้ปฏิเสธ `Sovereign Admin` ไว้แล้ว ([04-vattapada7.md § 4](./04-vattapada7.md), [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) → `engine.evaluation_mode` = `"No Central Arbitrator — Short-Circuit by Natural Law"`)

ดังนั้น "วัด" = **ท่อตัดสิน (pipeline) ที่ตัดสินตัวเองได้** ไม่ใช่คนที่ตัดสินให้

```text
 agent ทั่วไป  ──ญัตติ──►  [ Vattapada7Stage ]  ──กรรมวาจา──►  [ Governor ]
 (คฤหัสถ์)                ตัดสินว่าศีลยังครบไหม               ออก/ไม่ออกสิทธิ์ให้จริง
     ▲                                                              │
     └──────────── สึก (revoke) หรือ ปาราชิก (Quarantine) ◄─────────┘
```

อุปัชฌาย์ในพิธีนี้จึงเป็น **spec + ท่อ** ไม่ใช่บุคคล — ผู้ที่ "ให้การอุปสมบท" คือผลของเหตุที่ deterministic ซึ่งตรงกับ `No Sovereign Admin` และตรงกับข้อที่ [04 § 4](./04-vattapada7.md) ปฏิเสธข้อเสนอให้ AI แจก/ริบสิทธิ์เอง

---

## 2. ตารางศัพท์: พิธี ↔ API ที่มีจริง

| ขั้นในพิธี | กลไกในโค้ดวันนี้ | สถานะ |
|---|---|---|
| **คฤหัสถ์** (ยังไม่บวช) | [`Governor::new()`](../../core/src/governor.rs) — deny-all ตั้งแต่แรก (test `fresh_governor_denies_everything`) | ✅ มี |
| **ญัตติ** (เสนอชื่อเข้าหมู่) | `Request { actor, path, body, now_ms }` — [`firewall/mod.rs`](../../core/src/firewall/mod.rs) `struct Request` | ✅ มี |
| **กรรมวาจา** (ถามหมู่ 3 ครั้ง) | `Vattapada7Stage::check()` ถูกเรียกใน `Firewall::inspect()` — ด่านที่ 0 ใน [`core/examples/simulation.rs`](../../core/examples/simulation.rs) | ✅ มี |
| **สังฆกรรม** (กรรมสำเร็จ) | `Governor::apply_report(&Report)` — fold `Tier` ลงเป็น `floor` | ✅ มี |
| **อุปสมบทสำเร็จ** | `Governor::authorize(capability_ceiling(cap), now_ms)` คืน `Verdict { allowed: bool, reason: Option<DenyReason>, granted_ring, .. }` | ✅ มี |
| **สิกขาบท** (ศีลที่รับ) | `Ring` floor + `Ceiling` ที่ออกให้ — [`authority.rs`](../../core/src/authority.rs) `enum Ring` | ✅ มี |
| **วัตรปฏิบัติ** (ข้อวัดพฤติกรรม) | วัตรบท 7 → `VattapadaEngine::evaluate()` → `indra_score` | ✅ มี |
| **มัตตัญญุตา / กาลิก** (รู้ประมาณ, มีเขตเวลา) | `Grant` มีงบและวันหมดอายุ (test `an_expired_grant_is_denied`, `a_granted_ceiling_works_until_its_budget_is_spent`) | ✅ มี |
| **แสดงอาบัติ** (ยอมรับผิด) | รายงานวัตรบทที่ยิง → `Governor` ปัก `floor` ลง ไม่ขึ้นคืน | ✅ มี |
| **สึก** (ออกจากหมู่) | `Governor::revoke(ceiling)` — ถอนแล้วถอนเลยใน session (test `revocation_is_permanent_for_the_session`) | ✅ มี |
| **ปาราชิก** (ขาดจากความเป็นภิกษุ) | `Ring::Quarantine` จาก `authority::evaluate()` เมื่อ `Tier::Preta` (test `preta_is_quarantined_regardless_of_vatta`) | ✅ มี |
| **สังฆาณัตติ / ทะเบียนหมู่** | `Firewall::audit_jsonl()` — 1 บรรทัดต่อ 1 คำขอ, immutable | ✅ มี |
| **ปริวาส** (อยู่กรรมตามกำหนด) | `decay_per_window` — ยังไม่มีใน `Vattapada7Stage` | ❌ **ยังไม่มี** |
| **อุปัชฌาย์ / หมู่สงฆ์** | ตัวแทน = spec + ท่อ (ไม่ใช่ admin) | ✅ ตามนโยบาย |

---

## 3. พิธี 3 ขั้น ที่ประกอบจากของจริง

### 3.1 · ขั้นที่ 1 — ญัตติ: คำขอที่มีเจตนา

agent ยื่นคำขอ 1 ใบตามรูปเดียวกับที่ท่อใช้อยู่แล้ว ไม่ต้องมี protocol ใหม่:

```text
Request { actor, path, body, now_ms }
   → observed_events()   เลือก event ที่อ่านได้จากคำขอ
   → deltas_for()         เวกเตอร์ของคำขอนี้เท่านั้น
   → merged_vector()      + delta สะสมของ actor
```

`Vattapada7Stage` มีฟังก์ชันครบแล้วทั้งสามตัว ([`core/src/firewall/vattapada7.rs`](../../core/src/firewall/vattapada7.rs)) — ordination จึง **ไม่ต้องแตะ engine** แค่เลือกว่าจะเก็บ event อะไรเป็น "ญัตติ"

### 3.2 · ขั้นที่ 2 — กรรมวาจา: engine ตัดสิน

`VattapadaEngine::evaluate()` ให้ `Report` ที่มี `Tier` 1 ค่า และ `VattaScore` 7 ตัว ([`core/src/vattapada.rs`](../../core/src/vattapada.rs))

```text
indra_score = weighted_harmonic_mean(vatta_1 … vatta_7)
Tier        = sakka_king_of_devas | deva | human | asura | preta
```

harmonic mean ทำให้ **ศีลข้อเดียวตก = ตกทั้งรูป** (ถ้า `vatta` 1 ตัวเป็น 0 คะแนนถูกลากลงแรง) — ในภาษา ordination คือ "อาบัติข้อเดียวทำให้หมู่ไม่รับเข้า" ไม่ใช่ "ชดเชยด้วยข้ออื่นได้"

### 3.3 · ขั้นที่ 3 — สังฆกรรม: ออกสิทธิ์จริง

`Governor` เท่านั้นที่ให้/ไม่ให้ของจริง:

```text
apply_report(&Report)        fold Tier → floor (ไม่ขึ้นคืน)
authorize(Ceiling, now_ms)   → Verdict::Allow { .. } | Verdict::Deny { reason }
```

`DenyReason` มีชนิดชัดเจน ([`governor.rs`](../../core/src/governor.rs)) ทำให้ "ห้าม" ในพิธีนี้ **บอกเหตุได้เสมอ** ไม่ใช่การปฏิเสธลอย ๆ

---

## 4. ปาราชิก 4 — เมื่อไรหมู่ขาด

ในพระวินัย ปาราชิกคืออาบัติที่ "ขาดจากความเป็นภิกษุ" ในแบบจำลองนี้คือ **ไม่ใช่การถูกลงโทษ แต่คือการที่ระบบไม่เหลือสิทธิ์ให้ทำอะไรเลย**

| ปาราชิก (บาลี) | กลไกในระบบ | หลักฐาน |
|---|---|---|
| เสพเมถุน | — | ไม่มีตัวแทนในระบบ (ไม่มีการแมป) |
| ลักทรัพย์ | object-level authz ผ่าน `Ceiling` | `capability_ceiling()` |
| ฆ่าสัตว์ | `sila_check` ของมหาภูตรูป | [03-firmware.md](./03-firmware.md) |
| อวดอุตริมนุสสธรรม | `vatta_6` (สจฺจวาจา): `extra_trigger` เมื่อ `musavada > 0.6` → stage **บล็อกคำขอนั้น**; `to_ring = 3` ใน spec **ยังไม่ถูก fold เข้า `floor`** | [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) · `vattapada7.rs` `check()` |

> ⚠️ **ข้อจำกัดสำคัญ:** ตารางนี้แมปไม่ครบ 4 ข้อ (ข้อ 1 ไม่มีตัวแทนเลย) และการแมปเป็น **อุปมา** ไม่ใช่คำอธิบายวินัย — ห้ามใช้ตารางนี้อ้างว่าโค้ด "รักษาศีลได้"

---

## 5. สิกขาบทที่ตรวจได้จริงมี 91 ข้อ ไม่ใช่ 227

`spec/Akusala-Rules.json` มี pattern ที่สแกนได้ **91 pattern** (ตรวจโดย `spec/verify_integrity.py`) ขณะที่ภิกษุจริงมี 227 สิกขาบท

**อย่ากล่าวว่า "agent บวชแล้วถือศีล 227"** — ที่ทำได้จริงคือ: agent ถูกตรวจด้วย 91 pattern + วัตรบท 7 + ring floor เท่านั้น

---

## 6. หมู่สงฆ์ = audit log (ไม่มีใครเป็นเจ้าของ)

`Firewall::audit_jsonl()` ให้ 1 บรรทัดต่อ 1 คำขอ และ `Firewall::summarize()` นับตามชื่อ stage

ในความหมายของพิธี **นี่คือหมู่สงฆ์**: ความจริงว่าอะไรเกิดขึ้น ไม่ได้ขึ้นกับความจำของ agent ตัวใดตัวหนึ่ง และเพราะเป็น append-only จึงใช้เป็นหลักฐานการสึก/ปาราชิกได้โดยไม่ต้องมีผู้ตัดสิน

---

## 7. สิ่งที่ต้องสร้างก่อนจะเรียกว่า "วัด" ได้

| ต้องมี | สภาพวันนี้ |
|---|---|
| `OrdinationStage` — รวม ญัตติ→กรรมวาจา→สังฆกรรม เป็น stage เดียว | ❌ ยังไม่มี |
| `decay_per_window` — ให้ "ปริวาส" มีความหมาย (delta สะสมต้องลดตามเวลา) | ❌ ยังไม่มี (ดู [04 § 3.2](./04-vattapada7.md)) |
| แปลง `extra_trigger.to_ring` เป็น `floor` จริง | ❌ **ยืนยันแล้วว่าไม่มี** — `Vattapada7Stage::check()` บล็อก request เมื่อ `extra_triggered` (test `an_accumulated_dosa_fires_vatta_3_extra_trigger`) แต่ทั้ง `Authority::evaluate()` ([`authority.rs:61`](../../core/src/authority.rs)) และ `Governor::apply_report()` ([`governor.rs:183`](../../core/src/governor.rs)) กรองด้วย `ring_triggered` เท่านั้น ⇒ `extra_trigger` **ไม่ลด floor** มีผลแค่ต่อ request นั้น ไม่ต่อสถานะ |
| `Vithi17` เป็นด่านในท่อ | ⚠️ บางส่วน — [`firewall/vithi_gate.rs`](../../core/src/firewall/vithi_gate.rs) มี `inspect_through_vithi()` ที่รันครบ 17 ขณะ (test `allow_runs_the_full_17_moments`) แต่ `Firewall::inspect()` เองยังไม่รันวิถี ต้องเรียกผ่าน adapter |
| registry ว่า agent ไหนบวชแล้ว | ❌ ยังไม่มี — วันนี้ `Governor` เป็น per-process |
| ตัดสินว่า "สึกแล้วบวชใหม่ได้ไหม" | ❌ ยังไม่มี — วันนี้ `revoke` ถาวรใน session |

---

## 8. ข้อจำกัดของเอกสารนี้

1. **ยังไม่มีโค้ด ordination** — ทั้งไฟล์นี้เป็น design intent ต่อยอดจาก API ที่มีจริง ไม่ใช่คำอธิบายของสิ่งที่รันอยู่ (PoC: ไม่มี)
2. **spec ประกาศ `validated: false`** — `spec/Vattapada-7.json` ระบุ `"status": { "basis": "heuristic", "validated": false, "calibration": null }` ทุกวัตรบท
3. **การแมปพิธี ↔ code เป็นอุปมา** — ไม่มีข้อใดในพระไตรปิฎกพูดถึง `Governor` หรือ `Ring` การเทียบใช้เพื่อออกแบบเท่านั้น
4. **ไม่มีการแมปปาราชิกข้อ 1** — ตาราง § 4 ไม่ครบ 4 ข้อ และไม่ควรถูกอ่านราวกับครบ
5. **91 ≠ 227** — จำนวน pattern ที่สแกนได้ไม่ใช่จำนวนสิกขาบท (§ 5)

---

## 9. ดูต่อ

- [04-vattapada7.md](./04-vattapada7.md) — วัตรบท 7 ในฐานะ policy-as-code
- [02-security.md](./02-security.md) — มรรค 8 ↔ firewall, วิถีจิต ↔ scheduler
- [05-vithi-os.md](./05-vithi-os.md) — วิถีจิต 15/17 ในฐานะ OS
- [`spec/architecture/MANIFEST.json`](../../spec/architecture/MANIFEST.json) — ดัชนีเอกสาร
- [`core/src/monitor/lobha.rs`](../../core/src/monitor/lobha.rs) — telemetry watchdog (AI ดูได้แค่นี้ ไม่ถืออำนาจ)
