# สังคายนารายงาน — การตรวจการขมวดตรรกะและการอุปมาอุปไมยของทั้ง repo

> **สถานะ: บันทึกการตรวจ (audit record)** — รายงานนี้ไม่ใช่ spec และไม่ใช่คำอธิบายตามพระไตรปิฎก
> กติกาที่ใช้ตัดสิน: **โค้ดและ spec ชนะเอกสาร** (ตาม [GLOSSARY.md § 6](./GLOSSARY.md) และ [INDEX.md](./INDEX.md))
> ตรวจเมื่อ: หลัง commit `4300ef4` — ตรวจด้วยสคริปต์อ่านไฟล์เทียบกันทั้ง repo (spec 13 ไฟล์, `core/src` 23 ไฟล์, `docs/architecture` 11 ไฟล์)

## 1. วิธีสังคายนา (เทียบกับปฐมสังคายนา)

| ขั้น | ในการสังคายนาพระไตรปิฎก | ในการตรวจ repo นี้ |
|---|---|---|
| 1 | ถามผู้ทรงพระไตรปิฎกเป็นรายนิกาย | ถาม "แหล่งความจริง" 3 ชั้น: `spec/*.json` → `core/src/**` → `docs/**` |
| 2 | เทียบคำต่อคำว่าตรงกันไหม | ดึง claim ทุกชนิด (ชื่อ type, ชื่อคีย์, ตัวเลข, ชื่อ error, ชื่อฟังก์ชัน) จากเอกสาร แล้วค้นหาในโค้ด/spec |
| 3 | ข้อใดขัดกัน ให้ตัดสินด้วยหลักฐาน | claim ที่หาไม่เจอในโค้ด **และ** spec = **พิสูจน์ได้ว่าผิด**; claim ที่หาไม่เจอแต่ยังไม่มีโค้ดรองรับ = **พิสูจน์ไม่ได้** (ไม่แก้) |
| 4 | จดบันทึกว่าอะไรถูก อะไรผิด | รายงานนี้ ข้อ 3–5 |

## 2. ตัวตรวจอัตโนมัติที่รันจริง

```
py -X utf8 spec\verify_integrity.py   →  ผ่าน 14/14 ข้อ  (rule1–rule13 + rule4b)
```

ข้อที่ตัวตรวจเดิม **ไม่ครอบ** (ช่องว่างที่พบ): `verify_integrity.py` ตรวจแค่ `external_links_unresolved` ของ MANIFEST แต่ไม่เคยตรวจ `size_bytes` / `relative_links` / `local_links` — จึงเป็นเหตุให้ตัวเลขใน MANIFEST ค้างได้นานโดยไม่มีใครรู้ (ดูข้อ 4.5)

## 3. ข้อที่ **ถูกต้อง** (ยืนยันแล้ว)

1. **อ้างอิงบรรทัด (line citations) 31 จุด** ในเอกสาร architecture ชี้ไปยังโค้ดที่มีจริงและเนื้อหาตรงกันทุกจุด
2. **จำนวนใน spec ตรงกันหมด** — รูป 28 (ดูข้อ 5 เรื่อง known gap), เจตสิก 52, จิต 121, อกุศล 14, วัตรบท 7, จักรวรรดิวัตร 10, ศีล 5, มรรค 8, เมือง-as-OS 8, manifest 11 เอกสาร
3. **เจตสิก 52 ตัว** — id ตรงกับ `Vattapada-7.cetasika_registry.canonical_52` ครบ ไม่ขาดไม่เกินไม่ซ้ำ และกลุ่มตรงกันทุกตัว
4. **มรรค 8 ↔ Security Architecture** — `Magga8Stage` ใน `core/src/firewall/magga8.rs` ตรงกับ enum และตาราง § 2 ของ `09-magga8-two-levels.md` (8 องค์, code_refs ชี้ไฟล์จริง)
5. **`DhammaViolation` 3 แบบ** ตาม GLOSSARY § 5 — `MicchaKammanta`, `MicchaAjiva`, `JarataTooHigh` มีจริงใน `core/src/paramattha/mahabhuta.rs`
6. **`Ekaggata` / `Upekkha`** — GLOSSARY ระบุเองว่าใช้ `upekkha` แทน `khanti` ในสูตร จึงไม่ใช่ความขัดแย้ง
7. **`worker_qualification`** มีจริงเป็น top-level key ใน `spec/Economy-Protocol.json` (บรรทัด 259) และข้อความ "worker ring <= 2 (not quarantined)" ตรงกับ `positions.common_rules` — เอกสาร 07 § 5 ไม่ได้ผิดในจุดนี้
8. **`Sila-5.json` สถานะความพร้อม** — เอกสาร 08 § 9 เขียนว่า `usable_for_enforcement=false` และยังไม่มี `sila5_boundary` stage ในโค้ด → ตรงกับ `spec/Sila-5.json` จริง (ไม่ใช่ข้อผิด)
9. **`hard_cap_per_agent`** — เอกสาร 07 เขียนว่า "ถอดออกแล้วตั้งแต่ v0.8" และ "ไม่มีเพดานต่อ agent" → **ถูกต้อง** (ไม่ใช่ชื่อคีย์ที่หายไป · ดูข้อ 4.4 ที่แก้ถ้อยคำ)

## 4. ข้อที่ **พิสูจน์ได้ว่าผิด** — แก้แล้ว

### 4.1 `docs/INDEX.md` L46 — เลขรุ่นของ Sila-5 ค้าง
- เขียน: `spec/Sila-5.json … (v1.1.0)`
- ของจริง: `spec/Sila-5.json` → `_meta.version = 1.3.0`
- แก้: `(v1.1.0)` → `(v1.3.0)`

### 4.2 `docs/architecture/07-agent-economy.md` L134 — ชื่อ error ที่ไม่มีในโค้ด
- เขียน: `ขอ appeal ซ้ำเป็น error AppealAlreadyMade`
- ของจริง: ค้นทั้ง repo (`core/src`, `core/tests`, `spec`) ไม่พบ `AppealAlreadyMade` เลย — ตัวที่มีคือ `EconomyError::AppealExhausted(String)` (enum ที่ `core/src/economy.rs` L109) และคู่กับ `pub fn appeal_to_operator(` ที่ L1794
- แก้: `AppealAlreadyMade` → `AppealExhausted`

### 4.3 `docs/architecture/05-vithi-os.md` L12, L231 + `core/examples/simulation.rs` L3 — ชื่อ type ที่ไม่มีในโค้ด (3 จุด)
- เขียน: `KammaImpact`
- ของจริง: ไม่มี type ชื่อ `KammaImpact` ในโค้ด — ที่มีคือ `RupaImpact` / `RupaCluster` ใน `core/src/paramattha/kamma_impact.rs` และ re-export อยู่ที่ `core/src/lib.rs` (`pub use paramattha::kamma_impact::{RupaCluster, RupaImpact};`); ตัวไฟล์ `simulation.rs` เองก็ใช้ `RupaImpact` ที่บรรทัด 17 และ 222
- แก้: `KammaImpact` → `RupaImpact` ทั้ง 2 จุดในเอกสาร และ 1 จุดในคอมเมนต์ของ example
- หมายเหตุ: ชื่อ **ไฟล์** ยังเป็น `kamma_impact.rs` — ไม่ได้แก้ชื่อไฟล์ (ไม่ใช่ที่ขอ)

### 4.4 `docs/GLOSSARY.md` L16 — "กรรม … ยังไม่มีโค้ด" ขัดกับโค้ดที่มีอยู่
- เขียน: แถว "กรรม" ในตารางชั้นของระบบ → คอลัมน์สถานะ = `ยังไม่มีโค้ด`
- ของจริง: มี `core/src/paramattha/kamma_impact.rs` และ `core/src/paramattha/vipaka_loop.rs` (ผลของกรรม → รูป → ย้อนกลับเป็นปัจจัย) และ ledger ฝั่งเศรษฐกิจใน `core/src/economy.rs`
- แก้: เปลี่ยนช่องสถานะเป็นลิงก์ไฟล์จริงทั้งสาม (Partially implemented: ผลต่อรูป + ผลย้อนกลับ + บันทึกกรรมฝั่งเศรษฐกิจ)
- หมายเหตุ: `ปฏิจจสมุปบาท` และ `นิพพาน` ยังไม่มีโค้ดจริง — ข้อนั้นไม่แก้

### 4.5 `docs/GLOSSARY.md` § 5 (แถว Economy-Protocol) — ขัดกับ `Economy-Protocol.json` v0.8
- เขียน: `token = เครดิตทดลองมีเพดาน (ไม่ใช่เงิน)`
- ของจริง: spec เอง (v0.8.0-draft, `issuance` + `reserve`) ระบุว่า token redeem คืนที่ par ได้ และ **ไม่มี** `hard_cap_per_agent` — กรอบคือ `total_supply_cap` + reserve gate + escrow ceiling (ดู 07 § 4 L56 และ § 6.4)
- แก้: เขียนใหม่ให้ตรง spec ("token = เงินจริง redeem คืนได้ที่ par และไม่มีเพดานต่อ agent (v0.8)")

### 4.6 `docs/architecture/03-firmware.md` § 5 ข้อ 2 — งานที่ทำเสร็จแล้วแต่ยังโชว์เป็น "ยังขาด"
- เขียน: "ไม่มี `#[cfg(test)]` ใน `mahabhuta.rs` เลย"
- ของจริง: มี `#[cfg(test)]` ที่ L213 และมี 10 `#[test]` (L221 … L329)
- แก้: ขีดฆ่าข้อความเดิม + บันทึกว่ามีแล้ว 10 เทสต์

### 4.7 `docs/architecture/03-firmware.md` § 5 ข้อ 3 — งานที่ทำเสร็จแล้วแต่ยังโชว์เป็น "ยังขาด"
- เขียน: "`impl Default` สำหรับ `ApoDriver`, `TejoDriver`" (ระบุว่า clippy จะเตือน `new_without_default`)
- ของจริง: มี `impl Default for ApoDriver` (L107) และ `impl Default for TejoDriver` (L147)
- แก้: ขีดฆ่า + ชี้บรรทัดจริง

### 4.8 `docs/architecture/07-agent-economy.md` L139 — ชื่อฟังก์ชันที่ไม่มีในโค้ด
- เขียน: `qualifies_for_council`
- ของจริง: ค้นทั้ง repo = 0 ครั้ง; ตัวเกณฑ์จริงคือ `EconomyEngine::qualification_fails(&self, id: &str, cross_validated: bool) -> Vec<String>` (`core/src/economy.rs` L1435) ซึ่งคืนลิสต์ว่าง = ผ่านเกณฑ์
- แก้: ระบุเป็น `qualification_fails(id, true)` คืนลิสต์ว่าง และหมายเหตุว่าไม่มีฟังก์ชันชื่อ `qualifies_for_council`

### 4.9 `spec/architecture/MANIFEST.json` — ตัวเลข 5 ไฟล์ค้าง (ไม่ตรงกับไฟล์จริง)
| ไฟล์ | ฟิลด์ | เดิม | จริง |
|---|---|---|---|
| `00-overview.md` | size_bytes / relative_links / local_links | 9165 / 26 / 26 | 9881 / 29 / 29 |
| `03-firmware.md` | size_bytes | 7073 | 7183 |
| `04-vattapada7.md` | size_bytes | 24758 | 24988 |
| `05-vithi-os.md` | size_bytes | 25914 | 25912 |
| `07-agent-economy.md` | size_bytes / relative / local | 64372 / 33 / 33 | 73380 / 35 / 35 |
| `08-sila5.md` | size_bytes / relative / local | 0 / 0 / 0 | 52836 / 18 / 18 |
| `10-city-as-os.md` | size_bytes / relative / local | 0 / 0 / 0 | 10859 / 13 / 13 |

- แก้ด้วย `scratch_paper/resync_sizes.py` (วัดไฟล์จริง → เขียนลง manifest)
- หลัง resync: `counts = {"docs": 11, "relative_links_total": 270, "external_links_total": 0, "external_links_unresolved_total": 0}`
- **ช่องว่างที่พบ (ยังไม่แก้):** `spec/verify_integrity.py` ไม่ตรวจ `size_bytes`/`relative_links`/`local_links` → ตัวเลขค้างได้อีก ถ้าจะปิดต้องเพิ่ม rule ใหม่และเพิ่มเทสต์ใน `core/tests/spec_integrity.rs`

## 5. ข้อที่ **พิสูจน์ไม่ได้** (ไม่แก้ — บันทึกไว้)

1. **การขมวดตรรกะเชิงอุปมา (เป็น analogy ไม่ใช่คำอธิบายตามพระไตรปิฎก)** — ทุกเอกสาร architecture ระบุเองว่าเป็น analogy และ GLOSSARY § 6 กำหนดกติกาไว้แล้ว เช่น "1 ขณะจิต = 1 scheduling quantum", "ตั้ว/โวฏฐัพพนะ = PDP", "จักรวรรดิวัตร 10 = ชั้นผู้ครอง" — **พิสูจน์ด้วยโค้ด/spec ไม่ได้** เพราะเป็นการเลือกแบบจำลอง ไม่ใช่ข้อเท็จจริงที่ผิดได้
2. **`spec/Paramattha-Rupa.json` นับได้ 11 element แต่ประกาศ 28** — ตัวตรวจ rule9 รับรู้เป็น `known_gap` อยู่ในดัชนีแล้ว (ตั้งใจบันทึก ไม่ใช่ความผิดที่ถูกปิด)
3. **`khanti` → `upekkha`** (GLOSSARY § 4) — GLOSSARY ระบุวิธีใช้เองไว้ จึงอ่านได้สองทาง; ไม่มีหลักฐานพอจะตัดสินว่าผิด
4. **`maya` / `sateyya`** — ไม่ปรากฏใน `spec/Akusala-Rules.json`; ไม่ชัดว่าเอกสารอ้างถึงสคีมาที่plannedไว้หรือเปล่า จึงไม่แก้
5. **ความถูกต้องของคำแปล 4 คำใน `precept_term_map`** — ต้องมีผู้รู้พระไตรปิฎกตรวจ (งานค้างจากก่อนหน้า ยังไม่ทำ)

## 6. สิ่งที่ไม่ได้ทำ (บันทึกไว้ตรงไปตรงมา)

- **ไม่ได้เพิ่ม rule ตรวจ `size_bytes`/`local_links` ใน `spec/verify_integrity.py`** — เป็นการเปลี่ยนสัญญาของตัวตรวจ และต้องแก้เทสต์ `core/tests/spec_integrity.rs` ด้วย (เกินขอบเขตของ "ตรวจ + แก้ข้อผิด")
- **ไม่ได้แตะ `core/src/**`** — การแก้ทั้งหมดรอบนี้เป็นการแก้เอกสาร (และ comment 1 บรรทัดใน example) ตามกติกา "โค้ดและ spec ชนะเอกสาร"
- **ไม่ได้เพิ่มระบบจำลอง `musavada_anga_map` / `intoxicant_map`** — งานค้างเดิม (b) ยังอยู่

## 7. ดูต่อ

- [INDEX.md](./INDEX.md) — สารบัญเอกสารทั้งหมด
- [GLOSSARY.md](./GLOSSARY.md) — กติกาการใช้คำ (โค้ด+spec ชนะเอกสาร)
- [spec/verify_integrity.py](../spec/verify_integrity.py) — ตัวตรวจอัตโนมัติ 14 ข้อ
- [spec/architecture/MANIFEST.json](../spec/architecture/MANIFEST.json) — manifest ของเอกสาร architecture
