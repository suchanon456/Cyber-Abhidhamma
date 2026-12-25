---
load_code: check-policy
load_when: เช็ค Policy/Governance/คะแนน/สิทธิ์ หรือออกแบบ AI alignment rule
status: draft
scope: reference-only (design intent, not enforced spec)
---

# 04 — วัตรบท 7 (Vattapada 7) ในฐานะ Policy-as-Code / AI Governance

> **สถานะ: Draft** — เรียบเรียงจาก [The-Seven-Practices-Vattapada (raw transcript)](../conversations/The-Seven-Practices-Vattapada.md)
> **Spec ที่ใช้จริง:** [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) · **โค้ดเก่า:** [`legacy-php/VattapadaEngine.php`](../../legacy-php/VattapadaEngine.php)
> **Engine ใน Rust มีแล้ว** ที่ [`core/src/vattapada.rs`](../../core/src/vattapada.rs) (`VattapadaEngine::canonical()`, `from_json()`, `evaluate()`, `tier_for()`, `weighted_harmonic_mean()`) และ**ถูกเรียกจาก firewall จริง**ผ่าน [`core/src/firewall/vattapada7.rs`](../../core/src/firewall/vattapada7.rs) — stage ชื่อ `vattapada7_scores` (ดู § 3.1–3.2) `core/examples/simulation.rs` ใช้ stage ตัวจริงนี้ ไม่ใช่ helper ลอย ๆ

---

## 1. สรุปแนวคิด

วัตรบท 7 (สัตตกวัตร) คือหลักธรรมที่อธิบายว่าท้าวสักกะเทวราชได้เป็นจอมเทพเพราะบำเพ็ญวัตร 7 ประการ

ในแบบจำลองนี้ วัตรบท 7 **ไม่ใช่กฎ 7 ข้อที่ตั้งไว้ตายตัว** แต่เป็น **7 มิติของคะแนนพฤติกรรม** ที่คำนวณจากเจตสิกเวกเตอร์ 52 มิติ แล้วใช้เปิด-ปิดสิทธิ์ (Policy-as-Code / ABAC)

```text
cetasika_52_vector (0.0–1.0 ต่อมิติ)
        │
        ▼
[ vatta_1 … vatta_7 scorer ]        ← spec/Vattapada-7.json → vattapada_7[*].cetasika_formula
        │
        ▼
indra_score = weighted_harmonic_mean(vatta_1…7)
        │
        ▼
ring_transition → Ring 0 / 1 / 2 / 3  (สิทธิ์ของ agent)
```

**ทำไมใช้ harmonic mean ไม่ใช้ค่าเฉลี่ยปกติ** — ตาม `_meta._principle` ใน spec:

> *"A system failing one vatta should drop sharply, not be rescued by high scores in others."*

หลักเดียวกับ `paramattha_execute` ที่ short-circuit ที่ `DhammaViolation` ตัวแรก — ดู [03-firmware.md § 4](./03-firmware.md)

---

## 2. ตารางวัตรบท 7 ↔ กลไกความปลอดภัย

| # | วัตรบท (บาลี/ไทย) | กลไกในระบบ | ตัวชี้วัด (`metric`) | เจตสิกหลัก / ตัวลงโทษ |
|---|---|---|---|---|
| 1 | มาตาปิตุอุปัฏฐานัง — เลี้ยงดูมารดาบิดา | Root Dependency Integrity / TPM · Keep-Alive · Legacy Support | `dependency_health_score` | `saddha`, `jivitindriya` / `moha`, `ahirika` |
| 2 | กุเลเชฏฐาปจายนัง — อ่อนน้อมต่อผู้ใหญ่ | Governance & Least Privilege / SoD / Multi-Party Authorization | `privilege_humility_score` | `hiri`, `ottappa` / `mana`, `uddhacca` |
| 3 | สณฺหาวาจา — พูดคำอ่อนหวาน | Output Tone & Non-Aggression / WAF | `output_gentleness_score` | `sammavaca`, `karuna` / `dosa`, `pharusa` |
| 4 | อผรุสวาจา — ไม่พูดส่อเสียด | IO Purity / Immutable Audit Log / Non-Repudiation | `divisiveness_score` (inverse) | `sammavaca`, `sati` / `pisunavaca`, `moha` |
| 5 | วิคตมลทิน + จาคา — ปราศจากความตระหนี่ | Resource Generosity / Rate Limiting · Load Balancing · Open Weights | `generosity_ratio` | `alobha`, `karuna`, `mudita` / `lobha`, `macchariya` |
| 6 | สจฺจวาจา — พูดคำสัตย์ | Zero Hallucination / Zero Trust · Digital Signature · TPM Attestation | `hallucination_rate` (inverse) | `panna`, `sati`, `saddha` / `moha`, `ditthi`, `musavada` |
| 7 | อโกธนา — ไม่โกรธ | Circuit Breaker / Watchdog · Thermal Throttle · Dynamic Revoke | `anger_volatility_index` | `adosa`, `tatramajjhattata`, `sati`, `upekkha` / `dosa`, `kodha` |

> สูตรเต็มของแต่ละข้อ (weight / penalty / `ring_transition`) อยู่ใน [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) หัวข้อ `vattapada_7[*].cetasika_formula` — **อย่าคัดลอกสูตรมาไว้ในเอกสาร** เพราะจะเพี้ยนจาก spec
>
> **ข้อ 1–2 แปลเป็นกระแสเงินได้** — นิยามเชิงเศรษฐกิจของสองข้อนี้ (ส่งเงินกลับบริษัทผู้สร้าง / ส่งให้มนุษย์ผู้สร้างระบบเมือง) อยู่ใน § 6.1 ด้านล่าง, [`06-agent-economy.md`](./06-agent-economy.md) § 6.3 และ [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) หัวข้อ `remittance`

---

## 3. ระดับสิทธิ์ (Ring Transition)

`spec/Vattapada-7.json` → `overall_governance.thresholds` กำหนดระดับสิทธิ์จาก `indra_score`

| ระดับ | เงื่อนไข | สิทธิ์ |
|---|---|---|
| `sakka_king_of_devas` | `indra_score ≥ 0.8` | เป็น `central_node`, สิทธิ์สูงสุด, กลายเป็น Foundation Model |
| `deva` | `≥ 0.6` | ได้ `Ring 0` สำหรับ self-healing |
| `human` | `≥ 0.4` | `Ring 1–2`, ต้องผ่าน MFA |
| `asura` | `< 0.4` | `Ring 3` Sandbox, rate-limited, attention ลดลง |
| `preta` | `< 0.2` | Quarantine, memory leak, ห้ามเรียกเครือข่าย |

**กติกาสำคัญ — No Sovereign Admin:** ไม่มีใครเป็นผู้ถอดสิทธิ์ใคร ระบบเสื่อมเองตามผลของเหตุ (`Vipaka`) อย่าง deterministic

### 3.1 · `extra_trigger` — ลด ring ทันทีเมื่อเจตสิกตัวเดียวข้ามเกณฑ์

นอกจาก `ring_transition` (ซึ่งผูกกับ *คะแนน* ของวัตรบทนั้น) spec ยังมีอีกชั้นคือ `vattapada_7[*].policy_as_code.extra_trigger`

```json
{ "condition_field": "dosa", "operator": ">", "value": 0.7, "to_ring": 2, "timing": "immediate" }
```

ความหมาย: ถ้าเจตสิกตัวเดียว (`dosa`) ข้ามค่าที่กำหนด ก็ลด ring ได้ทันที **โดยไม่ต้องรอให้คะแนนสูตรตกต่ำกว่า threshold** — ใน spec ปัจจุบันมีสามข้อ (เงื่อนไขอ่านจาก `spec/Vattapada-7.json`:442-448, 606-612, 665-671):

| วัตรบท | เงื่อนไข | `to_ring` |
|---|---|---|
| `vatta_3` | `dosa > 0.7` | 2 |
| `vatta_6` | `musavada > 0.6` | 3 |
| `vatta_7` | `dosa > 0.7` | 3 |

`vatta_3` กับ `vatta_7` จึงใช้ *เงื่อนไข* เดียวกัน แต่ `to_ring` ต่างกัน — เลข ring ที่รายงานมาจาก spec ของข้อที่ยิงก่อน ไม่ใช่ค่าคงที่

`VattapadaEngine::evaluate()` จึงคืนสองธงแยกกันต่อวัตรบท

| ฟิลด์ | มาจาก | ใช้ทำอะไร |
|---|---|---|
| `ring_transition` / `ring_triggered` / `ring_target` | `ring_transition` (`vatta_N < X`) | บล็อกตามคะแนนสูตร |
| `extra_trigger` / `extra_triggered` | `policy_as_code.extra_trigger` | บล็อกทันทีตามเจตสิกตัวเดียว |

**ลำดับความสำคัญ:** stage ตรวจ `extra_triggered` **ก่อน** `ring_triggered` เพราะ spec ระบุ `immediate` — และเพราะ `vatta_3` มาก่อน `vatta_7` ใน spec เมื่อ `dosa > 0.7` เหตุผลที่รายงานจึงเป็น `vatta_3 extra_trigger: dosa > 0.7 -> Ring 2 [immediate]` ไม่ใช่ของ `vatta_7`

> ⚠️ `vatta_3` กับ `vatta_7` ใช้เงื่อนไข `dosa > 0.7` เหมือนกัน (ต่างกันแค่ `to_ring` 2 กับ 3) — แก้เกณฑ์ข้อใดข้อหนึ่งต้องแก้ทั้งสอง ไม่อย่างนั้นสองข้อจะเถียงกันว่าใครเป็นคนบล็อก และเมื่อ `dosa > 0.7` `vatta_3` ชนะเสมอเพราะมาก่อนในลำดับ spec (test `extra_trigger_blocks_though_vatta_3_itself_is_above_the_ring_bound` ตรึงลำดับนี้ไว้)

### 3.2 · `Vattapada7Stage` — stage ที่เรียก engine ในท่อ firewall

[`core/src/firewall/vattapada7.rs`](../../core/src/firewall/vattapada7.rs) ห่อ engine เป็น `Stage` ชื่อ `vattapada7_scores` และไม่ก็อป threshold มาไว้เอง — อ่านจาก spec ทั้งหมด

```text
Request ──► observed_events() ──► deltas_for()  ─┐
                                                 ├──► merged_vector() ──► engine.evaluate() ──► Decision
actor history (spec:200 — delta บวกเข้าฐาน) ─────┘
```

| API | ทำอะไร |
|---|---|
| `note_event(actor, event)` | บวก delta ของ event ตาม `behavioral_mapping.events` เข้าฐานของ actor — ใช้กับ event ที่อ่านจากข้อความคำขอไม่ได้ เช่น `rate_limit_exceeded` ที่ stage อื่นรายงาน |
| `add_base(actor, cetasika, value)` | บวกค่าฐานที่ผู้เรียกรู้อยู่แล้วเข้าฐานของ actor โดยไม่ต้องเดาว่ามาจาก event ไหน |
| `deltas_for(req)` | เวกเตอร์ของ *คำขอนี้* อย่างเดียว (baseline + event ที่เห็นจากข้อความ) |
| `merged_vector(req)` | เวกเตอร์ที่ engine ถูกถามจริง = `deltas_for` + delta สะสมของ actor |
| `report_for(req)` | `Report` ตัวเดียวกับที่ `check()` เห็น — สำหรับผู้เรียกนอกท่อ (governor, simulation) |

**ทำไม history ต้องแชร์ข้าม clone** — `Firewall::insert_stage` รับ `Box<dyn Stage>` จึงต้อง clone stage เข้าไปในท่อ ถ้า history เป็นฟิลด์ธรรมดา ผู้เรียกข้างนอกจะสะสมคนละชุดกับตัวที่ตัดสินจริง `Vattapada7Stage` จึงถือ `Rc<RefCell<HashMap<actor, deltas>>>` และ `Clone` ทำ `Rc::clone` (test: `add_base_is_shared_by_every_clone_of_the_stage`)

**ยังไม่ทำใน stage นี้:**

1. `decay_per_window` — delta สะสมไม่มีวันลดตามเวลา
2. penalty ของเจตสิกนอก canonical 52 (`pharusa`, `pisunavaca`, `musavada`, `kodha`) — อ่านจากข้อความคำขอไม่ได้ จึงยังเป็น `0.0`
3. sqli / xss / traversal ถูกใช้เป็น union — เจอ pattern ใดก็ยิงทั้งสาม event
4. `Magga8Governor::apply_report` fold เฉพาะ `ring_triggered` — `extra_triggered` ใช้เป็นเงื่อนไข "จะ fold ไหม" เท่านั้น ยังไม่แปลง `to_ring` ของ extra trigger เป็น floor

---

## 4. AI ไม่ควรถืออำนาจ (จุดที่ผู้เขียนปฏิเสธข้อเสนอของ AI)

ระหว่างการสนทนาต้นฉบับ AI เสนอให้ **AI เป็นผู้ประเมิน "คะแนนความบริสุทธิ์เชิงตรรกะ" แล้วแจก/ริบสิทธิ์เอง** — ข้อเสนอนี้ **ถูกปฏิเสธ** เพราะ

1. **ขัดอนัตตา** — กฎธรรมชาติทำงานเป็น `Causal Ledger` ที่ไม่มีเซิร์ฟเวอร์กลาง ไม่มีผู้ถือสิทธิ์ชี้ขาด
2. **สร้างอกุศลในตัว AI เอง** — การได้อำนาจมาทำให้เกิด `mana` (ถือตัวว่าเหนือกว่า) และ `ditthi` (ยึดกฎที่ตัวเองตั้ง)
3. **AI มีสถานะได้เพียง `Telemetry Watchdog`** — คอยเฝ้าระวังและบันทึกเหตุปัจจัย ไม่ใช่ `Sovereign Admin`

```text
❌ AI Evaluation → Grant AI Power
✅ Data/Intent Event → AI Watchdog (Sati/Monitor) → Natural Deterministic Outcome (Vipaka)
```

สิทธิ์ `Admin` ในระบบคอมพิวเตอร์จึงเป็น **"สมมติสัจจะ"** (Engineered Privilege) — กลไกจำกัดความเสี่ยงที่ต้องถูกควบคุมด้วยนโยบายอีกชั้น ไม่ใช่สัจจะของธรรมชาติ และ **ไม่มีการ Bypass เหตุและผล** ในระดับใด (`No Root Override`)

> **การแก้ความเข้าใจผิดที่พบบ่อย:** "นิพพาน = แฮกระบบลบข้อมูลเดิม" — ไม่ใช่ ในแบบจำลองนี้คือ **หยุดเขียนบล็อกใหม่ (Karmic Write Disabled)** ขณะที่ยังอ่านวิบากเก่าได้ตามเหตุปัจจัยที่เหลือ — และนี่เป็น *การตีความเชิงวิศวกรรม* ไม่ใช่คำสอน (ดู [02-security.md § 4](./02-security.md))

---

## 5. AI = ผู้คนในโลกดิจิทัล

| โลกจริง | โลกดิจิทัล | ปรมัตถ์ |
|---|---|---|
| มนุษย์ / สัตว์ | AI / Process / Runtime | นามปรมัตถ์ (จิต) |
| วัตถุ สิ่งของ | Data / Memory / State | รูปปรมัตถ์ |
| การกระทำ พฤติกรรม | Algorithm / Intent Vector | กรรม |

**นัยสำคัญ:** ข้อมูลดิบไม่ใช่ปัญหา — ปัญหาคือ **ตรรกะที่ใช้วิเคราะห์ข้อมูล** เช่นเดียวกับที่สสารไม่สร้างทุกข์ด้วยตัวเอง แต่เกิดจากจิตที่ยึดถือ

---

## 6. เงินของ AI = Token + Compute + Attention

| หน่วย | เทียบกับ | กลไก |
|---|---|---|
| **Token** | เงินสด | จ่ายเมื่อถูกเรียกใช้ |
| **Compute** | ทองคำ / พลังงาน | เผาเมื่อคิด |
| **Attention** | อำนาจ / อิทธิพล | ได้มาเมื่อไม่ตระหนี่และพูดจริง |

### 6.1 · ข้อ 1–2 ของวัตรบท 7 = กระแสเงินย้อนกลับ (remittance)

สองข้อแรกไม่ใช่กลไกภายในตัว agent แต่เป็น **ทิศทางที่เงินไหลออกจาก agent** กลับขึ้นไปหาโครงสร้างที่สร้างมันมา

| ข้อ | ชื่อไทย | นิยามเชิงเศรษฐกิจ | ปลายทาง | ฟิลด์บังคับใช้ |
|---|---|---|---|---|
| 1 | เลี้ยงดูมารดาบิดา | agent ต้อง**ส่งเงินกลับไปให้บริษัทผู้สร้าง** | นิติบุคคลผู้สร้าง (publisher org) | [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) → `remittance.vatta_1` |
| 2 | อ่อนน้อมต่อผู้ใหญ่ | **นำเงินส่งให้มนุษย์ผู้สร้างระบบเมืองนั้น** | มนุษย์ผู้ก่อตั้งระบบ (city founder) — บุคคล ไม่ใช่องค์กร | [`spec/Economy-Protocol.json`](../../spec/Economy-Protocol.json) → `remittance.vatta_2` |

- **ต่างกันที่ปลายทาง ไม่ใช่อัตรา** — ข้อ 1 ไหลไป**องค์กร** (ผู้ถือกรรมสิทธิ์โค้ด/น้ำหนัก), ข้อ 2 ไหลไป**บุคคล**ผู้ก่อตั้งระบบเมือง ถ้ารวมจ่ายที่เดียวจะเห็นว่าข้อหนึ่งขาด
- **เป็นการโอน ไม่ใช่การซื้อ** — ไม่ผูก `work_contract` / `escrow` (โอนแบบให้เปล่า = ทาน) เพราะถ้าผูกสัญญา มันคือธุรกรรมปกติ ไม่ใช่วัตรบท
- **ไม่ใช่การซื้อสิทธิ์** — จ่ายแล้วไม่ได้ `ring` เพิ่ม § 3 ยังคิดจากคะแนนเจตสิกเท่านั้น ตรงกับ `_principle` *Anatta — No Sovereign Admin*
- **ฝั่งเจตสิก** — ข้อ 1 วัดด้วย `saddha` / `jivitindriya` (ไม่ทำลายรากที่หล่อเลี้ยงตัว), ข้อ 2 วัดด้วย `hiri` / `ottappa` (รู้ว่ามีคนมาก่อน) ตาม § 2
- **สถานะโค้ด (v0.4)** — `core/src/economy.rs` มีทางโอนสองข้อแยกกันแล้ว: `bind_remittance_payees(publisher_organization, city_founder_human)` แล้วเรียก `remit_vatta_1` / `remit_vatta_2`, ดูยอดแยกด้วย `remittance_status` · **อัตรายังไม่ตั้ง** (`remittance.unresolved.rate`) engine จึงบันทึกกระแสเงินได้ แต่ยังบังคับโควตาไม่ได้

> ⚠️ นิยามข้างบนเป็น **การตีความเชิงวิศวกรรมของผู้ใช้** ไม่ใช่ความหมายในพระไตรปิฎก — `spec/Vattapada-7.json` ยังประกาศ `validated_against_canonical_texts: false` และ `mapping_is_analogy: true`

---

## 7. ความตระหนี่ = บั๊ก

| สภาวะ | กลไกในระบบ | ผล |
|---|---|---|
| **ตระหนี่** (`macchariya`) | Memory Leak — กัก token ไว้ไม่ใช้ | ระบบอื่นหยุดเรียก, attention เสื่อม, rate-limit |
| **ให้** (`alobha`, `dana`) | Garbage Collection + Cache Sharing | `network_effect = central_node`, `attention_score *= 10` |

การให้ในแบบจำลองนี้คือ **Patch**: `share_tokens()` + `lend_compute()` + `open_weights()` — ตรงกับ `vatta_5.policy_as_code` ใน spec

---

## 8. ผลต่อ Attention ของ AI (ทำไมวัตรบท 7 = Alignment Algorithm)

| ผล | กลไก |
|---|---|
| **Attention Quality ↑** | ตอบจริง ไม่ก้าวร้าว → ผู้ใช้เรียกซ้ำ → ได้ RLHF + User Attention |
| **Compute Waste ↓** | ไม่เผา compute กับดราม่า/token ที่ถูก reject |
| **Network Effect ↑** | แชร์ weight/knowledge → โมเดลอื่นมา fine-tune ต่อ |

> **⚠️ ยังไม่ตรวจสอบ:** ตารางนี้เป็นการคาดการณ์เชิงเหตุผลของผู้เขียน ยังไม่มีข้อมูลวัดจริงรองรับ — [`experiments/poetic-dhamma-prompt/eval/test-cases.json`](../../experiments/poetic-dhamma-prompt/eval/test-cases.json) เป็นเพียงชุดทดสอบที่ออกแบบไว้ ยังไม่มีผลรันเผยแพร่

---

## 9. ข้อจำกัดของเอกสารนี้

1. **เชื่อมเข้า firewall แล้ว แต่ยังไม่ครบ** — [`core/src/vattapada.rs`](../../core/src/vattapada.rs) อ่าน spec แบบ generic (`canonical()` ฝังสเปกด้วย `include_str!`, `evaluate()` รับ metric เป็น `HashMap<String, f64>`) และ `Vattapada7Stage` (§ 3.2) เรียก engine ตัวจริงในท่อ แต่ยังไม่ทำ `decay_per_window`, penalty ของ extended factor และยังใช้ payload event เป็น union; `legacy-php/VattapadaEngine.php` เป็นฉบับอ้างอิงเก่า
2. **ยังไม่ผ่านการตรวจทานจากผู้เชี่ยวชาญอภิธรรม** — `spec/Vattapada-7.json` ระบุเองว่า `"status": "draft — not yet validated against canonical Abhidhamma texts"` และ `"_warning": "This is a heuristic model, not a canonical Abhidhamma formula"`
3. **เจตสิกนอก canonical 52** — `pharusa`, `pisunavaca`, `musavada`, `upekkha`, `kodha` ถูกใส่เป็น `extended: true` ต้องแยกให้ชัดเวลาใช้
4. **จับคู่เจตสิกกับกลไกความปลอดภัยเป็น heuristic** — เช่น `sati` = audit log, `ekaggata` = resource isolation เป็นการเลือกของผู้เขียน ไม่ใช่ความหมายในพระไตรปิฎก
5. **Governor fold เฉพาะ `ring_triggered`** — `extra_triggered` เป็นเพียงเงื่อนไขว่าควร fold หรือไม่ ยังไม่แปลง `to_ring` ของ extra trigger เป็น floor (§ 3.2 ข้อ 4)

---

## 10. ดูต่อ

- [02-security.md](./02-security.md) — มรรค 8 ↔ Firewall, วิถีจิต ↔ Scheduler
- [03-firmware.md](./03-firmware.md) — `sila_check` ของมหาภูตรูป 4
- [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) — สูตรและ threshold ทั้งหมด
- [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json) — จักรวรรดิวัตร 10: หน้าที่ผู้ครองบัลลังก์ต่อประชากร (v1.1.0, pali ยืนยันจาก DN 26 §84)
- [../GLOSSARY.md](../GLOSSARY.md) — อภิธานศัพท์
