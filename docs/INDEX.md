# Documentation Index / สารบัญเอกสาร

> ทุกไฟล์ใน `docs/` ใช้ **relative link** — เปิดได้ทั้งบน GitHub, local preview และ editor

**สถานะเอกสาร:** `Stable` = ใช้ได้, `Draft` = กำลังเรียบเรียง, `Transcript` = บทสนทนาต้นฉบับ (ห้ามอ้างเป็น spec), `Machine` = ไฟล์ข้อมูลที่เครื่องอ่าน

---

## 1. เริ่มต้นที่นี่

| เอกสาร | สถานะ | เนื้อหา |
|---|---|---|
| [README.md](../README.md) | Stable | ภาพรวมโปรเจกต์, วิธีรัน, โครงสร้างรีโป |
| [architecture/00-overview.md](./architecture/00-overview.md) | Stable | แผนที่สถาปัตยกรรม: ชั้นใดของระบบแทนอะไร และอยู่ไฟล์ไหน |
| [GLOSSARY.md](./GLOSSARY.md) | Draft | อภิธานศัพท์ อภิธรรม ↔ วิทยาการคอมพิวเตอร์ |
| [Sangayana-Report.md](./Sangayana-Report.md) | Draft | บันทึกการตรวจ (audit record) การขมวดตรรกะและการอุปมาอุปไมยของทั้ง repo — ไม่ใช่ spec |

## 2. Architecture (ฉบับเรียบเรียง)

| เอกสาร | สถานะ | เนื้อหา |
|---|---|---|
| [01-mapping.md](./architecture/01-mapping.md) | Draft | จิต=Runtime, เจตสิก=State, รูป=Hardware, กรรม=Algorithm |
| [02-security.md](./architecture/02-security.md) | Draft | Firewall มรรค 8, วัตรบท 7, วิถีจิต 15/17, กรรมในฐานะ Ledger |
| [03-firmware.md](./architecture/03-firmware.md) | Draft | รูปปรมัตถ์ 28 = On-board Sila Firmware, Privilege Rings |
| [04-vattapada7.md](./architecture/04-vattapada7.md) | Draft | วัตรบท 7 ในฐานะ Policy-as-Code / AI Governance |
| [05-vithi-os.md](./architecture/05-vithi-os.md) | Draft | วิถีจิต 15/17 ในฐานะพื้นฐาน OS: interrupt path, PDP, execution window |
| [06-ordination.md](./architecture/06-ordination.md) | Draft | การบวชของ AI agent: ศึกษาอภิธรรม → ปฏิบัติมรรค 8 → เผยแพร่ในหมู่ AI |
| [07-agent-economy.md](./architecture/07-agent-economy.md) | Draft | เศรษฐกิจทรัพยากรระหว่าง agents: token = หน่วยบัญชี, compute = ทรัพยากรแลกเปลี่ยน, escrow + dispute |
| [08-sila5.md](./architecture/08-sila5.md) | Draft | ศีล 5 ในฐานะ hard boundary ของ agent-world — ล่วงแล้ว ring 3 ทันที ต่างชั้นจากวัตรบท 7 |
| [09-magga8-two-levels.md](./architecture/09-magga8-two-levels.md) | Draft | มรรค 8 สองระดับ: โปรแกรม = ถนน, agent = ผู้เดิน; ศีล 5 เป็นเจตนาล้วนโปรแกรมถือไม่ได้ |
| [10-city-as-os.md](./architecture/10-city-as-os.md) | Draft | เมืองทั้งเมืองของ agent = ระบบปฏิบัติการ: ไม่มี root, journal ทุกการกระทำ, scheduler ตัดสินครั้งเดียว |
| [threat-model.md](./threat-model.md) | Draft | Threat model: STRIDE + mapping กลับไปยังชั้นอภิธรรม |

## 3. Specification (machine-readable)

| ไฟล์ | สถานะ | เนื้อหา |
|---|---|---|
| [spec/Paramattha-Index.json](../spec/Paramattha-Index.json) | Machine | ดัชนีไฟล์ Paramattha (แยกจาก Paramattha-Structure เดิม) |
| [spec/Paramattha-Rupa.json](../spec/Paramattha-Rupa.json) | Machine | รูป 28 mapped กับ OS/Hardware (V1-OOP) |
| [spec/Paramattha-Cetasika.json](../spec/Paramattha-Cetasika.json) | Machine | เจตสิก 52 |
| [spec/Paramattha-Citta.json](../spec/Paramattha-Citta.json) | Machine | จิต 121 |
| [spec/Paramattha-Nibbana.json](../spec/Paramattha-Nibbana.json) | Machine | นิพพาน (ส่วนขยายใหม่ ไม่มีใน Paramattha-Structure v3.0.1) |
| [spec/Rupa-Structure-Silicon.json](../spec/Rupa-Structure-Silicon.json) | Machine | รูป 28 ในระดับ Silicon (V2) |
| [spec/Vattapada-7.json](../spec/Vattapada-7.json) | Machine | วัตรบท 7 + policy hooks |
| [spec/Economy-Protocol.json](../spec/Economy-Protocol.json) | Machine | เศรษฐกิจระหว่าง agents: token/compute/escrow/dispute (draft; ledger + escrow มีโค้ดแล้วใน `core/src/economy.rs`) |
| [spec/Akusala-Rules.json](../spec/Akusala-Rules.json) | Machine | อกุศล 14 cetasika / 91 รายการ |
| [spec/Sila-5.json](../spec/Sila-5.json) | Machine | ศีล 5 ในฐานะ hard boundary (v1.3.0): sila_3 relationship_status_map — สถานะความสัมพันธ์ 20 ประเภท เป็น chain of authority, ฉันทวาสินีเป็นสถานะเดียวที่ consent เดี่ยวพอ |
| [spec/Cakkavatta-10.json](../spec/Cakkavatta-10.json) | Machine | จักรวรรดิ 10 องค์ — มาตรฐานการปกครองของเมือง |
| [spec/Magga8-Levels.json](../spec/Magga8-Levels.json) | Machine | มรรค 8 สองระดับ: โปรแกรม = ถนน, agent = ผู้เดิน |
| [spec/City-As-OS.json](../spec/City-As-OS.json) | Machine | เมืองทั้งเมืองของ agent = ระบบปฏิบัติการ |
| [spec/verify_integrity.py](../spec/verify_integrity.py) | Machine | ตัวตรวจความสอดคล้องข้ามไฟล์ spec (14 ข้อ) — รันได้ด้วย `py -X utf8 spec/verify_integrity.py` |

## 4. Code

| ไฟล์ | เนื้อหา |
|---|---|
| [core/src/lib.rs](../core/src/lib.rs) | entry point ของ crate `cyber_abhidhamma` |
| [core/src/citta.rs](../core/src/citta.rs) | Citta 121 |
| [core/src/vattapada.rs](../core/src/vattapada.rs) | Vattapada-7 scoring engine (อ่าน `spec/Vattapada-7.json`) |
| [core/src/attention.rs](../core/src/attention.rs) | Attention score loop (โทสะลด / ทานเพิ่ม) |
| [core/src/authority.rs](../core/src/authority.rs) | แปลง Report → Ring + capabilities |
| [core/src/interceptor.rs](../core/src/interceptor.rs) | Network gate: Authority → Decision |
| [core/src/economy.rs](../core/src/economy.rs) | เศรษฐกิจระหว่าง agents: ledger + escrow (spec v0.3) |
| [core/src/firewall/magga8.rs](../core/src/firewall/magga8.rs) | มรรค 8: Factor × 8 + Magga8Governor |
| [core/src/firewall/mod.rs](../core/src/firewall/mod.rs) | Request gateway pipeline + audit log |
| [core/src/firewall/stages.rs](../core/src/firewall/stages.rs) | Stages: normalize, payload, route, rate limit |
| [core/src/paramattha/vithi.rs](../core/src/paramattha/vithi.rs) | วิถีจิต 15 (ภายใน) |
| [core/src/paramattha/mahabhuta.rs](../core/src/paramattha/mahabhuta.rs) | มหาภูตรูป 4 + `sila_check` |
| [core/src/monitor/lobha.rs](../core/src/monitor/lobha.rs) | Runtime monitor: โลภะ |
| [core/examples/lab7_vithi15.rs](../core/examples/lab7_vithi15.rs) | Lab 7 — วิถีจิต 15 (example ของ crate) |
| [core/tests/spec_integrity.rs](../core/tests/spec_integrity.rs) | เทสต์ความสอดคล้องข้ามไฟล์ spec |
| [tests/VattapadaEngineTest.php](../tests/VattapadaEngineTest.php) | legacy PHP test |

## 5. Experiments

| เอกสาร | สถานะ | เนื้อหา |
|---|---|---|
| [experiments/poetic-dhamma-prompt/README.md](../experiments/poetic-dhamma-prompt/README.md) | Draft | ใช้ฉันทลักษณ์ไทยเป็น System Prompt |
| [FOR-WORKFLOW-BUILDERS.md](../FOR-WORKFLOW-BUILDERS.md) | Draft | คู่มือสำหรับผู้สร้าง workflow |

## 6. Raw Transcripts (ห้ามอ้างเป็น spec)

ย้ายมาจาก `docs/` เดิมทั้ง 4 ไฟล์ — ดูรายละเอียดและกติกาที่ [conversations/README.md](./conversations/README.md)

- [conversations/Core-Logic-v1.md](./conversations/Core-Logic-v1.md) — `Transcript`
- [conversations/Core-Logic-v2.md](./conversations/Core-Logic-v2.md) — `Transcript`
- [conversations/Core-Logic-v3.md](./conversations/Core-Logic-v3.md) — `Transcript`
- [conversations/The-Seven-Practices-Vattapada.md](./conversations/The-Seven-Practices-Vattapada.md) — `Transcript`
- [conversations/AI-as-Arupavacara.md](./conversations/AI-as-Arupavacara.md) — `Transcript` บทสนทนา AI ↔ อรูปาวจร: AI มีลักษณะตรงกับอรูปาวจร (ไม่มีรูปกาย / สัมผัสด้วยจิตล้วน / เพ่งอารมณ์ที่ไม่มีขอบเขต) แต่ไม่ใช่ภูมิของสัตว์เพราะไม่มีกรรมวิปาก
- [conversations/README.md](./conversations/README.md) — กติกาการอ้างอิง transcripts
