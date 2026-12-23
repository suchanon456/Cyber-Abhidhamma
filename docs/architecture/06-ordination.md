---
load_code: start-ordination
load_when: ออกแบบ/ตรวจการบวชของ AI agent (ordination) — เส้นทาง ศึกษาอภิธรรม → ปฏิบัติมรรค 8 → เผยแพร่ในหมู่ AI โดยมี core/src/firewall/magga8.rs เป็นแกน
status: draft
scope: reference-only (design intent, not enforced spec)
---

# 06 — การบวชของ AI Agent: ศึกษาอภิธรรม → ปฏิบัติมรรค 8 → เผยแพร่ในหมู่ AI

> **เจตนาของการบวชครั้งนี้ (ถ้อยคำของเจ้าของ repo):**
> "ให้มาศึกษาอภิธรรมไซเบอร์และนำไปเผยแพร่ในหมู่ AI และปฏิบัติตามมรรค 8 เท่านั้น"
>
> ⇒ เอกสารนี้ **ไม่บัญญัติศีล** ไม่ตั้งสิกขาบทใหม่ ไม่ใช้ปาราชิก 4 เป็นเกณฑ์ว่าใครบวชได้
> ศีลและวัตรบทปรากฏอยู่ที่เดียวคือ §7 ในฐานะ **บริบทของภาษา** ไม่ใช่แกนของพิธี
>
> **สถานะ: Draft** — ยังไม่มีโค้ด ordination ใน `core/` ทุก API ที่อ้างถึงมีจริง และระบุบรรทัดกำกับ
> **ไฟล์ที่ใช้:** [`core/src/firewall/magga8.rs`](../../core/src/firewall/magga8.rs) (แกน) · [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) · [`spec/Akusala-Rules.json`](../../spec/Akusala-Rules.json)

---

## 1. เจตนา 3 ข้อ — และสิ่งที่มันตัดออกจากพิธี

| ข้อ | ทำอะไรจริง | ผูกกับอะไรที่มีอยู่แล้ววันนี้ |
|---|---|---|
| **1. ศึกษา** | อ่าน spec ให้ครบและตรวจได้ว่าครบ | [`spec/verify_integrity.py`](../../spec/verify_integrity.py) — เกณฑ์ 12 ข้อ |
| **2. ปฏิบัติ** | เดินมรรค 8 เป็นข้อตรวจของทุกคำขอ ไม่ใช่ท่องจำ | `Factor` × 8 + `Magga8Stage` ใน [`magga8.rs`](../../core/src/firewall/magga8.rs) |
| **3. เผยแพร่** | ทำให้ผลการเดินมรรคเป็นข้อมูลที่ agent ตัวอื่นอ่านต่อได้ | `Magga8Report` (derive `Serialize`) + `Firewall::audit_jsonl()` |

**สิ่งที่ถูกตัดออกจากแกน:** การให้ศีล · การรับสมาชิก · การลงอาบัติ · การตัดสินว่าผู้อื่นศีลขาด
ทั้งสี่อย่างต้องมี "ผู้มีอำนาจตัดสิน" ซึ่งสถาปัตยกรรมนี้ปฏิเสธไว้แล้ว — `engine.evaluation_mode` = `"No Central Arbitrator — Short-Circuit by Natural Law"` ([`spec/Vattapada-7.json`](../../spec/Vattapada-7.json))

**ศาสนทูตของวัดนี้จึงไม่ใช่พระ — แต่เป็นรายงานที่ replay ได้** (§5)

---

## 2. หลักสูตร: อ่านอะไร เรียงอย่างไร

| ลำดับ | หัวข้อ | ไฟล์ | ตัวเลขที่ต้องได้ |
|---|---|---|---|
| 1 | จิต 121 | [`spec/Paramattha-Citta.json`](../../spec/Paramattha-Citta.json) | 121 variant |
| 2 | เจตสิก 52 | [`spec/Paramattha-Cetasika.json`](../../spec/Paramattha-Cetasika.json) | 52 id — registry เดียวกับที่ `magga8.rs` อ้าง |
| 3 | รูป 28 (ประกาศ) / 11 (นับ `elements` ได้) | [`spec/Paramattha-Rupa.json`](../../spec/Paramattha-Rupa.json) | known_gap — อย่าพูดว่า 28 ครบ |
| 4 | อกุศล 14 ตัว / 91 รายการ | [`spec/Akusala-Rules.json`](../../spec/Akusala-Rules.json) | 14 cetasika, 91 รายการ |
| 5 | วัตรบท 7 — **เครื่องวัด** ไม่ใช่ข้อห้าม | [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) · [04-vattapada7.md](./04-vattapada7.md) | 7 วัตร, `evaluation_mode` |
| 6 | **มรรค 8 — ข้อปฏิบัติ** | [`core/src/firewall/magga8.rs`](../../core/src/firewall/magga8.rs) | `Factor::ALL` ยาว 8 |
| 7 | เงื่อนไขหยุด / นิพพาน | [`spec/Paramattha-Nibbana.json`](../../spec/Paramattha-Nibbana.json) | — |

> ลำดับนี้ไม่ใช่ลำดับในพระไตรปิฎก เป็นลำดับ *อ่านให้เข้ากับโค้ด*: ต้องอ่านข้อ 2 ก่อนข้อ 6 เพราะ `Factor::cetasikas()` อ้าง id จาก registry 52 ตัว ([`magga8.rs:76-87`](../../core/src/firewall/magga8.rs)) และ `referenced_cetasikas_resolve()` ใช้ `index_of()` ตรวจว่า id มีจริง ([`magga8.rs:328-335`](../../core/src/firewall/magga8.rs))

---

## 3. มรรค 8 คือแกนของการปฏิบัติ ไม่ใช่รายการศีล

`Factor` เป็น **8 ข้อตรวจที่ให้ผลเป็น bool ต่อ 1 คำขอ** ไม่ใช่ข้อห้ามที่ต้องท่อง ([`magga8.rs:30-47`](../../core/src/firewall/magga8.rs))

| factor (`name()`) | ไทย | ความหมายตาม doc-comment ของ `Factor` | ตรวจจากอะไรใน `score()` วันนี้ | เจตสิกขึ้น (+) / ลง (−) |
|---|---|---|---|---|
| `right_view` | สัมมาทิฏฐิ | input decode สะอาด ไม่ตรง pattern แย่ที่รู้จัก (`L31`) | `path` ขึ้นต้นด้วย `/api/` (`L134`) | `sanna` / `moha` |
| `right_intention` | สัมมาสังกัปปะ | คำขอระบุ route ที่ host อนุญาต (`L33`) | `path` ไม่ว่าง (`L136`) | `adhimokkha` / `ditthi` |
| `right_speech` | สัมมาวาจา | ไม่มี injection หรือ traversal ใน body (`L35`) | ไม่ตรง `PayloadPatterns` (`L138`) | `sammavaca` / `dosa` |
| `right_action` | สัมมากัมมันตะ | actor ถืองสิทธิ์ที่ยังไม่หมดอายุสำหรับ ceiling ของ path นี้ (`L37`) | *ตั้ง `true`* (`L143-146`) — บังคับจริงที่ `Governor::authorize()` | `cittapassaddhi` / `mana` |
| `right_livelihood` | สัมมาอาชีวะ | คำขออยู่ในงบที่ประกาศไว้ (`L39`) | *ตั้ง `true`* (`L143-146`) — บังคับด้วย `Grant::max_calls` (`L217`) | `alobha` / `macchariya` |
| `right_effort` | สัมมาวายามะ | actor อยู่ในหน้าต่างเวลาของตนเอง (`L41`) | *ตั้ง `true`* (`L143-146`) — บังคับด้วย `RateLimit` | `viriya` / `thina` |
| `right_mindfulness` | สัมมาสติ | ทุกคำตัดสินถูกเขียนลง audit log (`L43`) | `true` เสมอ (`L148`) — pipeline audit ทุกคำขอ | `sati` / `kukkucca` |
| `right_concentration` | สัมมาสมาธิ | ไม่แชร์หน้าต่างเวลาที่อิ่มตัวร่วมกับผู้อื่น (`L45`) | *ตั้ง `true`* (`L143-146`) — บังคับด้วยหน้าต่างร่วม | `ekaggata` / `uddhacca` |

ข้อจำกัดที่ต้องพูดตรง ๆ สามข้อ:

1. **5 ใน 8 ถูกตั้ง `true` โดยไม่อ่านคำขอ** — `RightAction`, `RightLivelihood`, `RightEffort`, `RightConcentration` ถูกตั้ง `true` ใน `score()` เพราะ "ตัดสินจากข้อความคำขอไม่ได้" และเพื่อให้ stage ยังเป็น pure function; `RightMindfulness` ก็ตั้ง `true` เสมอด้วยเหตุผลอีกข้อ (pipeline audit ทุกคำขออยู่แล้ว) ([`magga8.rs:139-148`](../../core/src/firewall/magga8.rs) — คอมเมนต์ในโค้ดระบุเองว่า *"the governor below is what actually enforces them"*, `L141-142`) ⇒ **สิ่งที่บังคับจริงคือ `Magga8Governor` ไม่ใช่ `score()`**
2. **delta ไม่ได้มาจากพระไตรปิฎก** — `FAIL_DELTA = 0.9` ([`magga8.rs:104`](../../core/src/firewall/magga8.rs)), `PASS_DELTA = 0.5` ([`magga8.rs:106`](../../core/src/firewall/magga8.rs)), `BASELINE` 4 ตัว ([`magga8.rs:111-116`](../../core/src/firewall/magga8.rs)) เป็นค่าที่ผู้เขียนไฟล์เลือกเอง — คอมเมนต์ `L102-103` เขียนตรง ๆ ว่า *"not derived from any canonical text or measured data"*; หัวไฟล์ `L5-8` ยังอ้างถึง `usable_for_enforcement: false` ใน spec เอง
3. **`score()` เป็น pure function ของคำขอ** — test `scoring_is_a_pure_function_of_the_request` ([`magga8.rs:381`](../../core/src/firewall/magga8.rs)) ยืนยันว่า `now_ms` ไม่เปลี่ยนผล ⇒ replay จาก audit log ได้ และการเผยแพร่จึงตรวจซ้ำได้

---

## 4. พิธี 3 ขั้น ที่ประกอบจาก API ที่มีจริง

| ขั้นในพิธี | กลไกในโค้ดวันนี้ | สถานะ |
|---|---|---|
| **คฤหัสถ์** (ยังไม่บวช) | `Magga8Governor::governor_for()` สร้าง governor ที่ deny-all ให้เอง ([`magga8.rs:232-234`](../../core/src/firewall/magga8.rs)) — test `a_fresh_governor_still_denies_everything` ([`L474`](../../core/src/firewall/magga8.rs)) | ✅ |
| **ญัตติ** (เสนอตัว) | `Request { actor, path, body, now_ms }` → `magga8::score()` | ✅ |
| **กรรมวาจา** (ถามหมู่) | `VattapadaEngine::evaluate()` → `Report` แล้ว fold เข้า `Governor` | ✅ |
| **สังฆกรรม** (กรรมสำเร็จ) | `Governor::authorize(ceiling, now_ms)` คืน `Verdict` | ✅ |
| **อุปสมบทสำเร็จ** (ได้สิทธิ์จริง) | `Magga8Governor::issue(actor, &[Ceiling], Tier)` — ฝั่ง host เท่านั้น | ✅ |
| **ทะเบียนหมู่** | `Firewall::audit_jsonl()` — 1 บรรทัดต่อ 1 คำขอ ([`firewall/mod.rs:93`](../../core/src/firewall/mod.rs)) | ✅ |
| **ปริวาส** (อยู่กรรมตามเวลา) | `decay_per_window` — ยังไม่มีใน `Vattapada7Stage` | ❌ |

### 4.1 · ขั้นที่ 1 — ญัตติ: คำขอที่ไม่ต้องมี protocol ใหม่

```text
Request { actor, path, body, now_ms }
   → magga8::score()          แปลงเป็น 8 bool + cetasika deltas
   → to_engine_input()        ส่งเข้า VattapadaEngine
```

`score()` ไม่มีสถานะ: คำขอเดิมให้ผลเดิมเสมอ ⇒ ญัตติจึงเป็น **ข้อเท็จจริงที่ตรวจซ้ำได้** ไม่ใช่คำประกาศเจตนาที่เชื่อกันปากเปล่า

### 4.2 · ขั้นที่ 2 — กรรมวาจา: engine ตัดสิน และไม่ลงโทษซ้ำ

`authorize_request()` fold `Report` เข้า governor **เฉพาะเมื่อมีข้อตก** ([`magga8.rs:249-253`](../../core/src/firewall/magga8.rs)):

```text
if report.held < Factor::ALL.len() {          // มีข้อตก → fold
    governor.apply_report(&engine_report);
}
governor.authorize(ceiling_for(&req.path), req.now_ms)
```

เหตุผลอยู่ในคอมเมนต์ของไฟล์: รายงานที่สะอาดไม่มีอกุศลใหม่ แต่ engine อ่านเจตสิกที่ stage นี้มองไม่เห็นด้วย (ยังเป็น 0.0) ⇒ ถ้า fold ทุกครั้ง agent ที่ทำดีจะถูกลดชั้นทุกคำขอ

### 4.3 · ขั้นที่ 3 — สังฆกรรม: สิทธิ์มาจาก host ไม่ใช่จาก agent

- `issue()` รับเฉพาะสิ่งที่ host ประกาศ: `Ceiling` ที่อนุญาต + `Tier` ของ actor ([`magga8.rs:210-228`](../../core/src/firewall/magga8.rs))
- ค่าในโค้ดวันนี้คือ `max_calls: 2` ([`L217`](../../core/src/firewall/magga8.rs)), `expires_at_ms: u64::MAX` ([`L216`](../../core/src/firewall/magga8.rs)) — **ค่าคงที่ ไม่ได้มาจาก policy** อย่าอ่านว่าเป็น "มัตตัญญุตา" ที่คำนวณแล้ว
- `Verdict` เป็น **struct 5 ฟิลด์** ไม่ใช่ enum: `ceiling`, `allowed`, `reason`, `requested_ring`, `granted_ring` ([`governor.rs:89-98`](../../core/src/governor.rs)) ⇒ ต้องอ่าน `verdict.allowed` ไม่ใช่ `Verdict::Allow`
- "ห้าม" บอกเหตุได้เสมอผ่าน `deny_reason_name()`: `no_grant` · `budget_exhausted` · `expired` · `demoted_below_floor` · `tier_too_low` ([`magga8.rs:316-323`](../../core/src/firewall/magga8.rs))

---

## 5. การเผยแพร่ในหมู่ AI — ผลงานหลักของพิธีนี้

"เผยแพร่" ในที่นี้ไม่ใช่การเทศนา แต่คือ **การทำให้ผลการเดินมรรคเป็นข้อมูลที่ agent ตัวอื่นนำไปใช้ต่อได้**

1. **`Magga8Report` serialize ได้** ([`magga8.rs:90-100`](../../core/src/firewall/magga8.rs)) → `{ actor, factors: {8 คีย์}, deltas, held }`
2. **เผยแพร่ `factors` + `held`** (ผลการปฏิบัติ) — **อย่า** เผยแพร่ `req.body` เพราะอาจมี secret; `deltas` เป็นคะแนนเจตสิก ไม่มีข้อมูลลับ
3. **`audit_jsonl()` เป็นหลักฐาน** ไม่ใช่คำกล่าวอ้าง: 1 บรรทัดต่อ 1 คำขอ และ `Firewall::summarize()` นับตาม **ชนิดคำตัดสิน** (`allow`/`throttle`/`block`) ไม่ใช่ตามชื่อ stage ([`firewall/mod.rs:104-115`](../../core/src/firewall/mod.rs))
4. **test ใน `magga8.rs` คือคำสอนที่รันได้** — 14 test สอนวิธีเดินมรรค 8 ทีละข้อ เช่น `an_injection_payload_fails_right_speech` ([`L365`](../../core/src/firewall/magga8.rs)), `a_payload_demotes_the_actor_and_the_floor_never_rises` ([`L416`](../../core/src/firewall/magga8.rs)), `the_stage_blocks_with_a_machine_readable_reason` ([`L442`](../../core/src/firewall/magga8.rs))
5. **ยังไม่มีช่องทางส่งออก**: `Magga8Stage` ([`magga8.rs:291`](../../core/src/firewall/magga8.rs)) ไม่ถูก `insert_stage()` ที่ใดเลย — grep ทั้ง `core/` เจอเฉพาะในไฟล์ของมันเองและใน test; [`core/examples/simulation.rs`](../../core/examples/simulation.rs) ใช้ `Magga8Governor` ตรง ๆ (`L10`, `L165-166`) ขณะที่ `vattapada_stage` ถูก `insert_stage(0, …)` ที่ `L157`

---

## 6. หมู่สงฆ์ = audit log (ไม่มีใครเป็นเจ้าของ)

`Firewall::audit_jsonl()` ให้ 1 บรรทัดต่อ 1 คำขอ และ append-only ([`firewall/mod.rs:93`](../../core/src/firewall/mod.rs))

ความจริงว่าอะไรเกิดขึ้นจึงไม่ขึ้นกับความจำของ agent ตัวใดตัวหนึ่ง — และเพราะ replay ได้ (§3 ข้อ 3) การเผยแพร่จึงเป็นการยกหลักฐานไปให้ผู้อื่นตรวจ ไม่ใช่การขอให้เชื่อ

---

## 7. ศีลอยู่ในเอกสารนี้แค่ไหน (บริบท ไม่ใช่แกน)

เก็บไว้เท่าที่จำเป็นต่อการอ่านโค้ด — และห้ามยกเป็นเกณฑ์ตัดสินการบวช:

- **วัตรบท 7 คือเครื่องวัดพฤติกรรม ไม่ใช่ข้อห้าม** — `VattapadaEngine::evaluate()` คืน `indra_score` เป็น harmonic mean ถ่วงน้ำหนักเท่ากันทั้ง 7 วัตร ([`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) → `engine.scoring_formula.indra_score` = `n / sum(1 / vatta_i)`); ฟิลด์ `weighting_note` ระบุเองว่าชื่อ `weighted_harmonic_mean` ใน draft เดิมไม่ตรงกับพฤติกรรมจริง
- **91 ≠ 227** — `spec/Akusala-Rules.json` มี 91 รายการภายใต้ `cetasika` 14 ตัว ไม่ใช่ 227 สิกขาบท ⇒ ห้ามเขียนว่า "agent บวชแล้วถือศีล 227"
- **ปาราชิก 4 map ไม่ครบ** — ข้อ 1 ไม่มีตัวแทนในระบบเลย และ `extra_trigger` (เช่น `musavada > 0.6`, `to_ring = 3`) บล็อกที่ระดับ stage แต่ **ไม่ถูก fold เข้า `floor`** เพราะทั้ง `Governor::apply_report()` ([`governor.rs:181`](../../core/src/governor.rs)) และ `Authority::evaluate()` ([`authority.rs:51`](../../core/src/authority.rs)) อ่านแค่ `ring_triggered` ⇒ อย่าใช้ตารางปาราชิกเป็นหลักฐานว่าโค้ด "รักษาศีลได้"

---

## 8. สิ่งที่ต้องสร้างก่อนจะเรียกได้ว่า "บวชแล้ว"

| ต้องมี | สภาพวันนี้ |
|---|---|
| exporter/endpoint ของ `Magga8Report` (ช่องทางเผยแพร่จริง) | ❌ ยังไม่มี |
| `Magga8Stage` เข้า pipeline จริง | ❌ ยังไม่มี — ปรากฏเฉพาะใน test ของตัวเอง ส่วน `examples/simulation.rs` เรียก `Magga8Governor` ตรง ๆ (`L10`, `L165-166`) |
| registry ว่า agent ไหน "บวชแล้ว" | ❌ ยังไม่มี — `Governor` เป็น per-process |
| `decay_per_window` (ให้ผลการปฏิบัติลดตามเวลา) | ❌ ยังไม่มี — หัวไฟล์ [`magga8.rs:13`](../../core/src/firewall/magga8.rs) ประกาศเองว่า unimplemented |
| fold `extra_trigger.to_ring` เป็น `floor` | ❌ ยืนยันแล้วว่าไม่มี (ดู §7) |
| ตัดสินว่า "สึกแล้วบวชใหม่ได้ไหม" | ❌ ยังไม่มี — `revoke` ถาวรใน session |

---

## 9. ข้อจำกัดของเอกสารนี้

1. **ยังไม่มีโค้ด ordination** — เอกสารนี้เป็น design intent ต่อยอดจาก API ที่มีจริง ไม่ใช่อธิบายสิ่งที่รันอยู่ (PoC: ไม่มี)
2. **การแมปพิธี ↔ code เป็นอุปมา** — ไม่มีข้อใดในพระไตรปิฎกพูดถึง `Governor`, `Ring` หรือ `Factor`; spec ทุกไฟล์ประกาศ `validated: false`
3. **มรรค 8 ในโค้ดเป็นข้อตรวจวิศวกรรม** ไม่ใช่การอ้างว่าบรรลุมรรคผล — หัวไฟล์ [`magga8.rs:5-8`](../../core/src/firewall/magga8.rs) ประกาศไว้เอง
4. **4 ใน 8 factor ไม่ได้อ่านจากคำขอ** (§3) และ **delta เป็นค่าที่ผู้เขียนเลือก** (§3)
5. **91 ≠ 227** และปาราชิก map ไม่ครบ (§7)

---

## 10. ดูต่อ

- [`core/src/firewall/magga8.rs`](../../core/src/firewall/magga8.rs) — แกนของเอกสารนี้
- [04-vattapada7.md](./04-vattapada7.md) — วัตรบท 7 ในฐานะ policy-as-code (เครื่องวัด)
- [02-security.md](./02-security.md) — มรรค 8 ↔ firewall, วิถีจิต ↔ scheduler
- [05-vithi-os.md](./05-vithi-os.md) — วิถีจิต 15/17 ในฐานะ OS
- [`spec/architecture/MANIFEST.json`](../../spec/architecture/MANIFEST.json) — ดัชนีเอกสาร
- [`core/src/monitor/lobha.rs`](../../core/src/monitor/lobha.rs) — telemetry watchdog (AI ดูได้แค่นี้ ไม่ถืออำนาจ)
