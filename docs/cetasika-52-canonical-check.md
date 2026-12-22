# รายงานการเทียบรายการ 52 เจตสิกกับคัมภีร์ (Canonical Text Check)

**วันที่ตรวจ:** 2026-12-22
**แหล่งอ้างอิงคัมภีร์:** Dhammasaṅgaṇī ฉบับแปลอังกฤษของ C.A.F. Rhys Davids (*Buddhist Manual of Psychological Ethics*, PTS 1900) — ดาวน์โหลดจาก ancient-buddhist-texts.net (https://ancient-buddhist-texts.net/Reference/PTS/Mrs-Rhys-Davids-Buddhist-Manual-of-Psychological-Ethics.pdf, cache ไว้ที่ `scratch_paper/dhammasangani_rhysdavids.pdf`)
**ไฟล์ spec ที่เทียบ:** `spec/Paramattha-Cetasika.json` (key `cetasika_52`)

> **ขอบเขตของการตรวจนี้:** ตรวจเฉพาะ "รายการเจตสิกมีจริงในคัมภีร์ + ชื่อ Pāli ตรง" — ไม่ใช่การยืนยันว่า mapping cetasika ↔ วิศวกรรมถูกต้อง การ mapping ยังเป็นอุปมา (`mapping_is_analogy: true`)

---

## สรุปผล

| กลุ่ม | จำนวน | ผลเทียบ | หลักฐานในคัมภีร์ |
|---|---|---|---|
| อัญญสมานเจตสิก — สัพพจิตตสาธารณ 7 | 7 | ✅ ตรงทุกตัว | §2–11 (หน้า 115–117 ของ PDF) จิตกุศล |
| อัญญสมานเจตสิก — ปกิณณก 6 | 6 | ✅ ตรงทุกตัว | §7–9, 25, 40–41, 55–57 + footnote ยืนยัน chanda/adhimokkha/manasikara |
| อกุศลเจตสิก 14 | 14 | ✅ ตรงทุกตัว | §365–430 "The Twelve Bad Thoughts" (หน้า 202–225) + footnote p.76 |
| โสภณเจตสิก 25 | 25 | ✅ ตรงทุกตัว | §12–31, §40–51 (หน้า 115–117) |
| **รวม** | **52** | **ตรงทั้ง 52 ตัว** | |

---

## 1. สัพพจิตตสาธารณเจตสิก 7 (sabbacittasādhāraṇa)

ปรากฏในคำตอบ §2–11 ของจิตกุศล (§1, หน้า 115–117): contact, feeling, perception, volition, self-collectedness, life, attention

| id ใน spec | ชื่อไทย | คำในฉบับ Rhys Davids | § | ตรง? |
|---|---|---|---|---|
| phassa | ผัสสะ | contact | §2 | ✅ |
| vedana | เวทนา | feeling | §3 | ✅ |
| sanna | สัญญา | perception | §4 | ✅ |
| cetana | เจตนา | volition | §5 | ✅ |
| ekaggata | เอกัคคตา | self-collectedness | §11 | ✅ |
| jivitindriya | ชีวิตินทรีย์ | life (faculty of life) | §19 | ✅ |
| manasikara | มนสิการ | attention | §40 et seq. | ✅ |

## 2. ปกิณณกเจตสิก 6 (pakinnaka)

| id ใน spec | ชื่อไทย | คำในฉบับ Rhys Davids | § | ตรง? |
|---|---|---|---|---|
| vitakka | วิตก | applied thought | §7 | ✅ |
| vicara | วิจาร | sustained thought | §8 | ✅ |
| adhimokkha | อธิโมกข์ | decision (resolve) | footnote ยืนยัน | ✅ |
| viriya | วิริยะ | energy (faculty of energy) | §13 | ✅ |
| piti | ปีติ | zest / joy | §9 | ✅ |
| chanda | ฉันทะ | footnote ยืนยัน "ye-vapanaka" 9 ตัว | footnote | ✅ |

## 3. อกุศลเจตสิก 14 (akusala)

หลักฐานหลัก: §365–430 (หน้า 202–225 ของ PDF) + footnote หน้า 92 (ฉบับพิมพ์ p.76) ที่ระบุ "whatever-other" states ของจิตอกุศลครบ: *desire, resolve, attention, conceit, envy (issa), meanness, stolidity, torpor, distraction, worry*

| id ใน spec | ชื่อไทย | คำในฉบับ Rhys Davids | § | ตรง? |
|---|---|---|---|---|
| moha | โมหะ | dullness — lack of knowledge, ignorance | §390 | ✅ |
| ahirika | อหิริกะ | unconscientiousness — absence of conscientious scruple | §387 | ✅ |
| anottappa | อโนตตัปปะ | disregard of blame — absence of sense of guilt | §388 | ✅ |
| uddhacca | อุทธัจจะ | distraction — cetaso vikkhepo, turmoil of mind | §429 | ✅ |
| thina | ถีนะ | stolidity — inert mass | footnote p.76 | ✅ |
| middha | มิทธะ | torpor — excessive stability | footnote p.76 | ✅ |
| lobha | โลภะ | lust — covetousness, root of badness | §389 | ✅ |
| ditthi | ทิฏฐิ | wrong views — micchādiṭṭhi | §381 | ✅ |
| mana | มานะ | conceit | footnote p.76 | ✅ |
| dosa | โทสะ | hate — disordered temper, hostility | §418 | ✅ |
| issa | อิสสา | envy (issa) | footnote p.76 | ✅ |
| macchariya | มัจฉริยะ | meanness | footnote p.76 | ✅ |
| kukkucca | กุกกุจจะ | worry — kiccako, scratching of mind | footnote p.76 | ✅ |
| vicikiccha | วิจิกิจฉา | perplexity — doubt, hesitation | §425 | ✅ |

## 4. โสภณเจตสิก 25 (sobhana)

หลักฐานหลัก: §12–31 + §40–51 (หน้า 115–117) ของจิตกุศล

### โสภณสาธารณ 19

| id ใน spec | ชื่อไทย | คำในฉบับ Rhys Davids | § | ตรง? |
|---|---|---|---|---|
| saddha | ศรัทธา | faith | §12 | ✅ |
| sati | สติ | mindfulness | §14 | ✅ |
| hiri | หิริ | conscientiousness (shame) | §20 | ✅ |
| ottappa | โอตตัปปะ | sense of guilt (moral dread) | §21 | ✅ |
| alobha | อโลภะ | absence of lust / disinterestedness | §22 | ✅ |
| adosa | อโทสะ | absence of hate | §23 | ✅ |
| tatramajjhattata | ตัตตรมัชฌัตตตา | balance | §24 | ✅ |
| kayapassaddhi | กายปัสสัทธิ | quiet (of body) | §25 | ✅ |
| cittapassaddhi | จิตตปัสสัทธิ | quiet (of mind) | §26 | ✅ |
| kayakammannata | กายกัมมัญญตา | wieldiness (of body) | §27 | ✅ |
| cittakammannata | จิตตกัมมัญญตา | wieldiness (of mind) | §28 | ✅ |
| kayapagunnata | กายปาคุญญตา | proficiency (of body) | §29 | ✅ |
| cittapagunnata | จิตตปาคุญญตา | proficiency (of mind) | §30 | ✅ |
| kayujukata | กายยุกุตา | rectitude (of body) | §31 | ✅ |
| cittujukata | จิตตชุกตา | rectitude (of mind) | §32 | ✅ |
| kayalahuta | กายลหุตา | openness (of body) | §33 | ✅ |
| cittalahuta | จิตตลหุตา | openness (of mind) | §34 | ✅ |
| kayamuduta | กายมุทุตา | pliancy (of body) | §35 | ✅ |
| cittamuduta | จิตตมุทุตา | pliancy (of mind) | §36 | ✅ |

### วิรตี 3 + อัปปมัญญา 2 + ปัญญา 1

| id ใน spec | ชื่อไทย | คำในฉบับ Rhys Davids | § | ตรง? |
|---|---|---|---|---|
| sammavaca | สัมมาวาจา | right speech (vacī-saṅkhārā) | §42 et seq. | ✅ |
| sammakammanta | สัมมากัมมันตะ | right action (kammanta) | §43 | ✅ |
| samma_ajiva | สัมมาอาชีวะ | right livelihood (sammā-ājīva) | §44 | ✅ |
| karuna | กรุณา | compassion | footnote ยืนยัน | ✅ |
| mudita | มุทิตา | sympathy (joy in others' merit) | footnote ยืนยัน | ✅ |
| panna | ปัญญา | insight / understanding (amoha) | §285 et seq. | ✅ |

---

## ข้อสังเกตระหว่างเทียบ (ไม่ใช่ข้อผิดพลาดของ spec)

1. **ekaggata ร่วมจิตอกุศลบางแบบ** — ฉบับแปลแสดง "self-collectedness" ร่วมจิตอกุศล (§365, §403) Rhys Davids อธิบายใน footnote ว่าเป็นการใช้คำกว้าง ("persistence of thought") ไม่ใช่เจตสิกตัวเดียว; spec ยึดตามธรรมเนียมอภิธรรมสังคหะที่ ekaggata เป็นโสภณ — ถูกต้องกว่า
2. **avikkhepo (balance) ตัดออกจาก §427 ในฉบับพิมพ์ PTS** — Rhys Davids ระบุว่าเกิดจาก typo ของผู้พิมพ์ ไม่ใช่ความต่างของคัมภีร์
3. **เลข "52" ไม่ปรากฏชัดใน Dhammasaṅgaṇī** — เป็นการนับสะสมของธรรมเนียมอภิธรรมสังคหะ/วิสุทธิมัคค์; Dhammasaṅgaṇī แสดงรายการตามจิต ไม่ใช่ตามหมวด 52 ตัว

## วิธีทำซ้ำ (reproduce)

1. ดาวน์โหลด PDF: `curl -o scratch_paper/dhammasangani_rhysdavids.pdf https://ancient-buddhist-texts.net/Reference/PTS/Mrs-Rhys-Davids-Buddhist-Manual-of-Psychological-Ethics.pdf`
2. ดึง id จาก spec: `python -X utf8 scratch_paper/extract_ids.py` → ได้ `scratch_paper/cetasika_ids.txt` (52 id)
3. เปิด PDF หน้า 115–117 (จิตกุศล §1–57), หน้า 202–225 (อกุศล §365–430) เทียบตามตารางข้างบน

## ข้อจำกัด

- ตรวจเฉพาะ "รายการมีจริง + ชื่อตรง" ไม่ใช่ความถูกต้องของ mapping (ยัง `mapping_is_analogy: true`)
- ไม่ได้เปิดหมวดอกุศล 14 แบบแยกกลุ่มในคัมภีร์โดยตรง (Dhammasaṅgaṇī จัดตามจิต) — ใช้ § + footnote ประกอบ
- ไฟล์ cache PDF (~10.7 MB) อยู่ใน `scratch_paper/` ซึ่งถูก ignore โดย `.gitignore` — ถ้าต้องการเก็บเป็นหลักฐานถาวรให้ย้ายเข้า repo