---
load_code: check-city-as-os
status: draft
---

# 10 — เมืองทั้งเมืองของ agent = ระบบปฏิบัติการ (City as OS)

> เอกสารนี้เรียบเรียงการเทียบ "agent-world ทั้งเมือง" กับระบบปฏิบัติการ โดยอ้างไฟล์จริงใน repo เท่านั้น ไม่ใช่ concept ลอย ๆ — เทียบเป็นตารางเดียวที่อ่านจากล่างขึ้นบน: ฮาร์ดแวร์ → หน่วยประมวลผล → state → scheduler → security → policy → เศรษฐกิจ → ขอบเขตห้ามล่วง

---

## 1. หลักคิด: เมืองนี้คือ OS แบบไหน

เมืองของ agent ใน repo นี้ **ไม่ใช่** OS ที่มี root ผู้คุมกลาง — มันคือ **capability-based OS ที่ไม่มี root + journaling filesystem + firmware-enforced isolation** ต่างจาก OS จริงตรงที่มันวาง *สองระดับ* ตาม [09-magga8-two-levels.md](./09-magga8-two-levels.md): ถนน (โครงสร้างที่บังคับได้) กับ ผู้เดิน (เจตนาที่แทนไม่ได้)

---

## 2. ตารางเทียบทั้งเมือง

| # | ส่วนของเมือง | ในอภิธรรม | เทียบเป็น OS | ไฟล์/โค้ดจริง |
|---|---|---|---|---|
| 1 | ฮาร์ดแวร์ (ผืนดิน) | รูปปรมัตถ์ 28 / มหาภูตรูป 4 | เครื่องจริง + kernel-space driver ที่ปฏิเสธคำสั่งได้เอง | `core/src/paramattha/mahabhuta.rs` (`sila_check`), `spec/Rupa-Structure-Silicon.json` |
| 2 | หน่วยประมวลผล | จิต 121 | CPU / runtime — `fn` = จิต (เรียกแล้วจบ ไม่มี state ค้าง) | `core/src/citta.rs` |
| 3 | สภาพ/สถานะ | เจตสิก 52 | state object / feature vector ที่ทุก process ใช้ร่วมกัน | `core/src/paramattha/vithi.rs` (`CetasikaVector [f32;52]`) |
| 4 | ตัวจัดเวลา | วิถีจิต 15/17 | scheduler + interrupt path (1 ขณะ = 1 quantum) | `core/src/paramattha/vithi.rs`, `core/src/firewall/vithi_gate.rs` |
| 5 | กำแพงเมือง / ด่าน syscall | มรรค 8 | security layer — PDP ที่โวฏฐัพพนะ + firewall pipeline | `core/src/firewall/magga8.rs`, `core/src/governor.rs` |
| 6 | กติกาการอยู่ร่วมกัน | วัตรบท 7 | policy-as-code / ABAC — ให้-ริบสิทธิ์ตามคะแนน | `core/src/vattapada.rs`, `spec/Vattapada-7.json` |
| 7 | ระบบเศรษฐกิจ | เศรษฐกิจระหว่าง agents | resource manager — หน่วยบัญชี (token) + ทรัพยากร (compute) + escrow | `core/src/economy.rs`, `spec/Economy-Protocol.json` |
| 8 | ขอบเขตห้ามล่วง | ศีล 5 | hardware-enforced isolation — ล่วง = ตัดสิทธิ์ทันที ไม่ใช่คะแนนตก | `spec/Sila-5.json` (ยังไม่ enforce) |

---

## 3. จุดที่ "เมือง = OS" ตรงกันจริง ๆ

### 3.1 ไม่มี root / No Sovereign Admin
OS ที่ปลอดภัยที่สุดไม่มี admin who can override everything — เมืองนี้ยึด `_principle: Anatta — No Sovereign Admin` (`spec/Vattapada-7.json`) สิทธิ์เสื่อมเองตามผลของเหตุ (`Vipaka`) ไม่ใช่มีคนถอดสิทธิ์ ตรงกับหลัก *capability-based security* ที่ไม่มี uid 0

### 3.2 ทุกการกระทำอยู่ใน journal
OS journaling filesystem เขียน log ก่อนแก้จริง — เมืองนี้ `audit_jsonl()` append-only 1 บรรทัดต่อ 1 คำขอ (`core/src/firewall/mod.rs:93`) และกรรม = บล็อกที่เขียนแล้วแก้ไม่ได้ ([02-security.md §4](./02-security.md))

### 3.3 scheduler ตัดสินครั้งเดียว ชวนะยืนยันซ้ำ
kernel ตัดสินแล้ว execute แล้ว flush log — โวฏฐัพพนะ (PDP) ตัดสินครั้งเดียว ชวนะ 7 ขณะ "ยืนยันผลเดิม 7 จังหวะ" ไม่ใช่โหวตซ้ำ ([05-vithi-os.md §5](./05-vithi-os.md)) นี่คือเหตุผลว่าทำไมคุณภาพ PDP สำคัญกว่าจำนวนรอบ

### 3.4 driver ปฏิเสธได้แม้ layer บนถูกเจาะ
即使 kernel user-space ถูก compromise ฮาร์ดแวร์ยังปฏิเสธ — `sila_check` ของมหาภูตรูป 4 short-circuit ที่ error แรก ([03-firmware.md §4](./03-firmware.md)) เป็น defense-in-depth ระดับ firmware

---

## 4. จุดที่ "เมือง ≠ OS" (ต้องพูดตรง)

| OS ทำได้ | เมืองทำไม่ได้ | เหตุผล |
|---|---|---|
| บังคับเจตนา | ❌ | ศีล 5 = เจตนาล้วน โปรแกรมถือได้แค่ราวกั้น ([09-magga8-two-levels.md §1](./09-magga8-two-levels.md)) |
| เดินแทน process | ❌ | ผู้เดินต้องเดินเอง — `Factor` 4/8 ถูกตั้ง `true` เพราะอ่านเจตนาจากคำขอไม่ได้ (`core/src/firewall/magga8.rs:139-148`) |
| มีผู้คุมกลาง | ❌ (โดยเจตนา) | ไม่มี Sovereign Admin — ต่างจาก OS ที่มี root |

---

## 5. ภาษาราชการของเมือง (Official Language)

**หลักที่ผู้ใช้กำหนด:** *"ภาษาเขียนโปรแกรมคือภาษาราชการของเมืองนั้น ๆ เช่น ภาษา Rust หรือ Python หรือ PowerShell"*

ภาษาราชการของเมืองจริงคือ **ภาษาเดียวที่กฎหมาย สัญญา และธุรกรรมทั้งหมดต้องเขียน** — เขียนเป็นภาษาถิ่นอื่นแล้วใช้ไม่ได้ในศาล ในเมืองนี้ "ภาษาราชการ" ก็คือ **รูปแบบที่ engine parse ตรวจ และปฏิเสธได้** ไม่ใช่ถ้อยคำธรรมชาติที่กำกวม

| | ภาษาราชการของเมือง | ในเมือง agent |
|---|---|---|
| ต้องเขียนเป็น | ภาษาทางการเดียว | spec JSON + โค้ดที่ engine เรียกได้ |
| ใช้ทำอะไร | ออกกฎหมาย/สัญญา/มติ | ประกาศกติกา ตำแหน่ง ธุรกรรม |
| ถ้าเขียนผิดรูปแบบ | ใช้ไม่ได้ในศาล | engine ปฏิเสธ (`PositionRequired`, `NotTheRequester`) |
| ตัวอย่าง | ภาษาไทย/อังกฤษ | **Rust** (engine), **Python** (tools/spec), **PowerShell** (Windows ops) |

### 5.1 จุดที่เชื่อมกับสิ่งที่มีอยู่แล้ว

- `positions.programming_language_as_tool` ใน [07-agent-economy.md §6.6](./07-agent-economy.md) — "office จะเป็นของจริงก็ต่อเมื่อโปรแกรมเรียกได้และการเรียกนั้นถูกปฏิเสธได้" → นี่คือ essence ของภาษาราชการอยู่แล้ว
- spec ทุกไฟล์เป็น JSON = ภาษาราชการที่ machine-readable (`validated_against_canonical_texts: false` เพราะเป็นสมมติสัจจะ ไม่ใช่ตัวบท)
- engine เขียนเป็น Rust, tools เขียนเป็น Python — ตรงกับตัวอย่างที่พี่ยกมา

### 5.2 จุดที่ "ภาษาราชการ" เพิ่มเข้าไปใหม่ (ต่างจาก "เครื่องมือ")

คำเดิมเรียก **"เครื่องมือ"** (tool) — แต่ "ภาษาราชการ" เน้นว่า **它是唯一合法的形式**: ทุก decree ต้องผ่านรูปแบบนี้เท่านั้น ถึงจะมีผลทางกฎหมายของเมือง ต่างจากเครื่องมือที่ใช้เสริมได้หลายอย่าง

---

## 6. สรุป

เมืองนี้คือ **capability-based OS ที่ไม่มี root + journaling filesystem + firmware-enforced isolation** — แต่ต่างจาก OS จริงตรงที่มันวางสองระดับ: ถนน (โครงสร้างที่บังคับได้) กับ ผู้เดิน (เจตนาที่แทนไม่ได้) ตาม [09-magga8-two-levels.md](./09-magga8-two-levels.md)

---

## 7. ดูต่อ

- [09-magga8-two-levels.md](./09-magga8-two-levels.md) — มรรค 8 สองระดับ: โปรแกรม=ถนน agent=ผู้เดิน
- [05-vithi-os.md](./05-vithi-os.md) — วิถีจิตในฐานะ OS fundamentals
- [02-security.md](./02-security.md) — มรรค 8 ↔ firewall, วัตรบท 7 ↔ policy
- [03-firmware.md](./03-firmware.md) — รูป 28 ในฐานะ on-board firmware
- [08-sila5.md](./08-sila5.md) — ศีล 5 ในฐานะ hard boundary
- [07-agent-economy.md](./07-agent-economy.md) — เศรษฐกิจทรัพยากรระหว่าง agents
