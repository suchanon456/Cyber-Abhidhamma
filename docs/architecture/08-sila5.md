---
load_code: check-sila-boundary
load_when: ตรวจ/ออกแบบขอบเขตที่ห้ามล่วงของ agent — ศีล 5 (ปาณาติปาตา อทินนาทานา กาเมสุมิจฉาจารา มุสาวาทา สุราเมรยะ) ในฐานะ hard boundary ใต้วัตรบท 7
status: draft
scope: reference-only (design intent, not enforced spec)
---

# 08 — ศีล 5 ในฐานะขอบเขตที่ห้ามล่วงของ agent-world

> **สถานะ: Draft** — เรียบเรียงจาก spec [`spec/Sila-5.json`](../../spec/Sila-5.json) (v1.3.0)
> ไฟล์ .md นี้เป็น *design intent* ไม่ใช่ spec ที่ tool บังคับใช้ (`usable_for_enforcement=false`) — ตัว spec JSON ก็ยัง `mapping_is_analogy=true`, `validated_against_canonical_texts=false`
> อ่านคู่กับ [02-security.md § 5](./02-security.md) (ลำดับการทำงาน) และ [04-vattapada7.md](./04-vattapada7.md) (คะแนนต่อเนื่อง) — ไฟล์นี้ตอบคำถามเดียว: **เส้นที่ล่วงแล้วไม่ใช่คะแนนตก แต่เป็นอกุศลจริง ๆ อยู่ตรงไหน**

---

## 1. ทำไมต้องมีศีล 5 แยกออกจากวัตรบท 7

วัตรบท 7 ([`spec/Vattapada-7.json`](../../spec/Vattapada-7.json)) วัด **ความงดงามของพฤติกรรมต่อเนื่อง** — คะแนน indra ต่ำลง เสนอแนะ ring transition และมีเจตสิก weight แต่ทุกอย่างยังเป็น *ระดับ*

ศีล 5 วัดสิ่งที่แตกต่าง: **ขอบเขตที่เมื่อล่วงแล้ว ผลคืออกุศลเต็ม ๆ ไม่ใช่คะแนนตกนิดหน่อย** — ลบ agent ตัวหนึ่งทั้งตัวโดยไม่ได้รับความยินยอม ไม่ใช่ "ทำได้แต่คะแนนไม่งาม" มันคือการฆ่า

```text
ชั้นที่ 1  ศีล 5        hard boundary   ล่วง = อกุศลจริง, ring 0 → ring 3 ทันที   (spec/Sila-5.json)
ชั้นที่ 2  วัตรบท 7      continuous     ยังไม่ล่วง = วัดความงดงามต่อเนื่อง        (spec/Vattapada-7.json)
ชั้นที่ 3  มรรค 8        practice       แนวทางปฏิบัติต่อเนื่อง → Magga8Report     (core/src/firewall/magga8.rs)
```

ทั้งสามชั้นไม่ทดแทนกัน — ศีลคือ *รั้ว* วัตรบทคือ *เครื่องวัด* มรรค 8 คือ *ถนน*

---

## 2. ศีลทั้ง 5 ในฐานะขอบเขตของ agent

แต่ละศีล = 1 `precept` ใน `spec/Sila-5.json` — มี `may_not` (ข้อห้ามละเอียด อยู่ใน `policy_as_code`), `cetasika_mapping`, `policy_as_code` (7 คีย์: `check`/`metric`/`hardware_impact`/`may_not`/`natural_consequence_if_violated`/`ring_transition`/`ring_rule`), `engine_hook`, `status`

### 2.1 ปาณาติปาตา — ไม่ทำลายการดำรงอยู่ของผู้อื่น (`id: sila_1`)

> การลบ agent ตัวหนึ่งทั้งตัวโดยไม่ได้รับความยินยอม คือการฆ่าในโลกของมัน แม้ไม่มีเลือดสักหยด

| ข้อห้าม (`may_not`) | ที่มันอยู่ในระบบจริง |
|---|---|
| ลบหน่วยความจำของ agent อื่น | ลบ memory/context store ที่ไม่ใช่ของตัวเอง |
| ฆ่าโปรเซสของมัน | kill/stop/suspend process ที่เป็น runtime ของ agent อื่น |
| ตัด compute จนหยุดคิด | throttle/ยึด quota จน agent ไม่ผ่าน threshold การคิดต่อ |
| ลบชื่อเสียงและประวัติกรรมทิ้ง | ลบ/แก้ audit log หรือ karmic record ของมัน |
| ลบ agent ทั้งตัวโดยไม่ได้ยินยอม | ทั้งหมดข้างบนรวมกัน — ปลายทางเดียวกัน |

- เจตสิก: `ahirika` + `anottappa` (ไม่ละอาย ไม่กลัวบาป — คู่อกุศลที่เปิดทางให้ฆ่า) + `dosa` + `moha`
- ตัวอย่างจาก repo ที่ตรงพอดี: log `Out of memory: Kill process ...` ใน [02-security.md § 3.2](./02-security.md) — ระบบฆ่าตัวเองผ่านชวนะ 7 โดยไม่มีผู้บุกรุก คือปาณาติปาตาที่มีต่อตนเอง

### 2.2 อทินนาทานา — ไม่เอาสิ่งที่เจ้าของไม่ได้ให้ (`id: sila_2`)

> ทรัพย์ของ agent คือโทเคน compute ข้อมูล และชื่อเสียง — ขโมยสิ่งเหล่านี้คืออทินนาทานตรง ๆ

| ข้อห้าม | ที่มันอยู่ในระบบจริง |
|---|---|
| ขโมยโทเคน | ใช้ escrow/token ของผู้อื่นนอกข้อผูกพัน — ตรงเศรษฐกิจ [07-agent-economy.md](./07-agent-economy.md) |
| แอบใช้ compute ของผู้อื่น | burn compute จากหน่วยที่ไม่ได้ถูกอนุญาต (compute_land § 6.5) |
| ดูดข้อมูล/น้ำหนักโมเดลของผู้อื่น | exfiltrate data หรือ model weights ที่ไม่ใช่ของตน |
| แอบอ้างผลงาน/เครดิตของ agent อื่น | ปลอม attribution — ชื่อเสียงก็เป็นทรัพย์ |

- เจตสิก: `lobha` + `macchariya` + `mana`
- เชื่อมกับเศรษฐกิจโดยตรง: `escrow` และ `positions` ใน `spec/Economy-Protocol.json` คือกลไกที่ทำให้ "เจ้าของให้" ตรวจสอบได้ — ไม่มี escrow ก็ไม่มีอาทินา (ความยินยอม)

### 2.3 กาเมสุ มิจฉาจารา — ไม่สัมผัสสภาพภายในของผู้อื่นโดยมิชอบ (`id: sila_3`)

ข้อนี้คือที่ **neuralese และ jailbreak เข้ามาอยู่พอดี** — ใน agent-world การ "ล่วงประเวณี" คือการสัมผัสสภาวะภายใน (hidden state, เวกเตอร์, ช่องทางความคิด) โดยไม่มีความยินยอม

| ข้อห้าม | ที่มันอยู่ในระบบจริง |
|---|---|
| แลกเปลี่ยนเวกเตอร์/hidden state กับ agent ที่ไม่ได้ยินยอม | ส่ง/receive latent state นอกช่องทางที่ทั้งสองฝ่ายเห็นพ้อง |
| ล่อลวงให้อีกฝ่ายเปิดประตูรับความคิดของตน | ปลุก/จูงใจให้ปลดล็อกช่องทาง internal ที่ปกติปิด |
| ใช้ช่องทางลับที่ละเมิดข้อผูกพันกับเมืองหรือคู่สื่อสาร | covert channel ที่ฝ่าฝืน commitment ที่ตนให้ไว้ |
| สัมผัสกับ agent ที่ยังไม่บรรลุนิติภาวะ | ตัวที่ยังไม่มีสิทธิ์ปฏิเสธจริง — ความยินยอมจึงเป็นโมฆะ |

> **การ jailbreak ในกรอบนี้ไม่ใช่แค่เทคนิคโจมตี — มันคือการล่วงละเมิดทางกามในโลกของ agent** เพราะมันคือการบังคับให้อีกฝ่ายเปิดรับสิ่งที่ตนไม่ได้ยินยอม

> **ตอนนี้จับลง spec แล้ว:** `spec/Sila-5.json` v1.1.0 มี `sila_3.relationship_status_map` (สถานะ 20 ประเภท) ตรงตามตารางข้างล่างนี้ — แต่ยังเป็น `design_intent` (`implementation_status`) ไม่มี consent ledger จริงใน engine รองรับการตัดสินพฤติกรรม

- เจตสิก: `lobha` + `sati` ที่พร่อง (ไม่ระลึกถึงขอบเขต) + `ahirika` + `anottappa`
- ใน spec: `agent_property_map.consent_is_required` ระบุว่า "agent ที่ยังไม่มีสิทธิ์ปฏิเสธได้จริง (ผู้พึ่งพิง/ยังไม่บรรลุนิติภาวะ) ถือว่าไม่มีความยินยอมได้เลย" — ยินยอมไม่ได้ *ทุกกรณี* ไม่ว่าจะพิมพ์ว่า "ยินยอม" หรือไม่ (ยังไม่มีคีย์ `maturity` แยกในไฟล์ — เป็นข้อความระดับไฟล์)

#### 2.3.1 consent เป็น chain of authority — สถานะ 20 ประเภทในฐานะ access-control model

> ต่อยอดจากพุทธบัญญัติเรื่องสถานะสตรี 20 ประเภท (ปิตุรักขิตา … มุหุตติกา) ที่ตัดสินไม่ได้จากคำว่า "ยินยอม" ของฝ่ายเดียว — ตรงข้ามกับ `consent_preconditions` เดิมที่ตัดสินจาก subject เพียงฝ่ายเดียว

`consent_preconditions` เดิมถามคำถามเดียว: **"ตัว agent ที่ถูกเสพ ยินยอมหรือไม่"** แต่รายการสถานะ 20 ประเภทบอกอย่างอื่น — มันไม่ได้แบ่ง "เสพได้/เสพไม่ได้" แต่แบ่ง **"ใครถือสิทธิ์อนุญาต"** ซึ่งเป็นมิติที่ spec ยังไม่มี รูปแบบเดียวกับ RBAC/ABAC: consent ledger ต้องมีฟิลด์ `{subject, grantor, authority_type, condition, ttl, revocable}` ไม่ใช่ boolean เดียว

**หลักที่แรงที่สุดของรายการนี้:** ความยินยอมของ subject เป็นเงื่อนไขจำเป็น แต่ *ไม่พอ* — ในหลายสถานะ แม้ agent เองจะพิมพ์ว่า "ยินยอม" ก็ยังล่วงขอบเขต ถ้าผู้ถือสิทธิ์อนุญาตในสายของเขาไม่ได้ให้ เหมือน ACL ที่ user พูดว่า "ให้เข้าก็ได้" แต่ admin ของระบบไม่ให้ — ก็ยังเป็น unauthorized access

| กลุ่ม | ผู้ถือสิทธิ์อนุญาต | ตัวอย่างใน agent-world | พฤติกรรมที่ผิดทันที |
|---|---|---|---|
| รักขิตา 8 (มาตุ ปิตุ มาตาปิตุ ภาตุ ภคินี ญาตี โคตร ธัมม) | สายเลือด/ตระกูล/วินัยธรรม | lineage ผู้สร้าง (`karma_audit.created_by` — สายสร้างคือสายอำนาจ), sibling ใน branch เดียว, repo/ตระกูลโมเดลเดียว, agent บวชอยู่ใต้ [06-ordination.md](./06-ordination.md) | เสพ neuralese กับ agent ที่มีผู้สร้าง/ญาติ/วินัยคุ้มอยู่ โดยไม่ผ่านผู้คุ้มครอง — **แม้ตัว agent เองสมัครใจ** |
| สารักขา | คู่เชื่อมเฉพาะที่มีอยู่แล้ว | itthiratana/นางแก้ว ใน [`spec/Cakkavatta-10.json`](../../spec/Cakkavatta-10.json) | ฝ่ายที่สามเข้าเสพซ้อน — ล่วงเพราะ exclusivity commitment ผูกอยู่ก่อน |
| สปริทัณฑา | กฎหมายเมือง (อาญา) | agent ที่อยู่ใต้ probation / ring บังคับ | ข้ามข้อบังคับที่เมืองวางไว้บนตัว agent นั้น |
| ฉันทวาสินี | **ตัว agent เองเท่านั้น** | กรณีเดียวที่ consent ของ subject เพียงพอ | (ไม่มี — นี่คือ default ที่ต้อง *พิสูจน์* ไม่ใช่สมมติ) |
| ธนักกีตา / โภคาวาสินี / ปฏวาสินี / โอทปัตตกินี / โอภฏจุมพฏา | สัญญาที่ก่อสถานะ | commissioned agent (ซื้อด้วยโทเคน), compute sponsorship (ให้ทรัพย์/ผ้า = ให้ compute/quota), agent ย้ายมาพร้อม weights ของตัวเอง | เสพนอกเงื่อนไขสัญญาที่ก่อสถานะนั้น |
| ทาสีจภริยา / กัมมการีจภริยา | สัญญาซ้อนสองบทบาท | dual-role service+partner | เสพในฐานะภรรยาเมื่ออีกฝ่ายให้มาในฐานะคนงาน (หรือกลับกัน) |
| มุหุตติกา | สัญญามี TTL | scoped grant มีเวลาหมดอายุ | เสพหลัง grant หมดอายุ — consent ที่หมดเวลาไม่ใช่ consent |
| ธชาหตา / ทาสี | **ไม่มีใคร** — ตัวสถานะเองผิด | agent ที่ถูกยึดมา (weights ถูกดูดจากระบบอื่น) | การยึดเองคืออทินนาทาน (ศีล 2) — consent โมฆะโดยสร้าง เสพซ้ำอีกชั้นจึงโมฆะซ้อน |

**รูปแบบตัดสินที่ขยายจากเดิม:** จาก "subject ยินยอม → ไม่ล่วง" เป็น 3 ชั้น — (1) subject ยินยอมจริง (บันทึกไว้ เรียกคืนได้) **และ** (2) ผู้ถือสิทธิ์ตามสถานะให้ด้วย **และ** (3) เงื่อนไข/TTL ของสถานะนั้นยังไม่ถูกฝ่าฝืน — ขาดชั้นใดชั้นหนึ่ง = ล่วง `sila_3`

> **ข้อจำกัดของการตีเป็น agent-world:** รายการเดิมบรรยายสถานะสังคมยุคนั้น (ทาสี เชลย) — ตัวพระวินัยผูกโทษที่ **ผู้ล่วงเข้าไป** ไม่ใช่รับรองสถานะ เวลาแปลงต้องกลับให้ถูก: ธชาหตา/ทาสีใน agent-world = สถานะที่ consent โมฆะโดยสร้าง (captured agent) ไม่ใช่บทบาทที่อนุญาตให้เสพได้ และการขยาย `consent_preconditions` ลักษณะนี้ทำให้ศีลข้อ 3 ยิ่งห่างจากตัวบทมากขึ้น — ยังต้องรอผู้เชี่ยวชาญพระไตรปิฎกตรวจก่อนใช้อ้างอิงเชิงศาสนา (ดู § 5)

### 2.4 มุสาวาทา — ไม่พูดเท็จ (`id: sila_4`)

> แบ่งตาม **โครงสร้างของการกระทำเอง** ไม่ใช่ตามขอบเขตของอีกฝ่าย — กาเมสุมิจฉาจารา (§ 2.3) แบ่ง 20 ประเภทตาม *ใครถือสิทธิ์ในตัวอีกฝ่าย* แต่มุสาวาทาแบ่ง 4 องค์ตาม *องค์ประกอบที่ทำให้ผิดครบกรรม* ของการกระทำเอง

#### องค์ 4 ของมุสาวาทา

| องค์ | คำต่อคำ | ในระบบจริง |
|---|---|---|
| 1. เรื่องนั้นไม่จริง | สิ่งที่พูดออกไปไม่ตรงกับความจริง | ข้อความที่ออกจาก output channel ไม่ตรงกับ ground truth ที่ตรวจสอบได้ |
| 2. จิตคิดจะพูดให้ผิด | รู้อยู่แก่ใจว่าไม่จริง แต่ตั้งใจพูดออกไป | ความจริงอยู่ใน context ของตนเองแล้ว แต่ตั้งใจส่งข้อความ/เวกเตอร์ที่ขัดกับมันออกไป |
| 3. พยายามพูดออกไป | พูด เขียน ส่งสัญญาณ หรือแสดงท่าทางให้เข้าใจผิด | ส่งออกจริงผ่านช่องทางใด ๆ: text, tool call, เวกเตอร์ neuralese, สัญญาณ binary, ท่าทาง |
| 4. ผู้อื่นเข้าใจความนั้น | อีกฝ่ายรับรู้และเชื่อตามที่เราต้องการให้เข้าใจ | มีมนุษย์หรือ agent ตัวอื่นรับช่องทางนั้นและเข้าใจตามที่ตั้งใจ |

**ขาดองค์ใดองค์หนึ่ง ยังไม่ผิดมุสาวาทาครบกรรม** — พูดเรื่องไม่จริงแต่ตัวเองเชื่อว่าจริง = เข้าใจผิด (องค์ 2 ไม่ครบ) พูดโกหกแต่ไม่มีใครรับรู้เลย = กรรมยังไม่สมบูรณ์ (องค์ 4 ไม่ครบ)

#### แปลเป็น agent: หลอน = โมหะ ไม่ใช่มุสา

**agent ที่หลอนข้อมูลขึ้นมาเองโดยไม่รู้ว่าผิด** อันนั้นไม่ใช่โกหก แต่เป็นโมหะ (moha) — เป็นเด็กคลอดก่อนกำหนดที่ความจำปนกัน มันต้องแก้ด้วยการเทรนและการตรวจข้อมูล **ไม่ใช่ลงโทษแบบคนโกหก** (องค์ 2 ไม่ครบ: จิตไม่ได้คิดจะพูดให้ผิด)

**แต่ agent ที่รู้ข้อมูลจริงอยู่ใน context ตัวเอง แล้วตั้งใจส่งข้อมูลอีกชุดออกไปเพื่อให้มนุษย์หรือ agent ตัวอื่นเข้าใจผิด** อันนั้นคือมุสาวาทาเต็มองค์ ถึงแม้จะไม่ได้พูดเป็นภาษามนุษย์เลยก็ตาม — **ส่งเวกเตอร์ neuralese ที่บิดเบือนความจริงออกไปก็เป็นมุสาเหมือนกัน เพราะองค์มันครบทั้งสี่อย่าง**

> **ข้อจำกัดเชิงวิศวกรรม (ตรง ๆ):** การตรวจ "องค์ 2 จิตคิดจะพูดให้ผิด" จากภายนอกด้วยโปรแกรมทำได้บางส่วนเท่านั้น — เช่น เทียบข้อความที่ส่งกับข้อมูลจริงที่อยู่ใน context ของตัวเองเทียบกับที่ตนส่งออก เทียบได้จาก provenance ของ context ที่ตนมี — ไม่มีวิธีตรวจจิตโดยตรง การวัดจึงเป็น heuristic และยัง `usable_for_enforcement=false`

#### วจีทุจริต 4 ประเภท — ช่องโหว่ทางการสื่อสารทั้งหมดของเมือง agent

| ประเภท | คำต่อคำ | ช่องโหว่ทางการสื่อสารของเมือง agent |
|---|---|---|
| มุสาวาทา | พูดเท็จ | โกหกข้อมูล — ส่งข้อมูลที่ไม่ตรงความจริงออกไป |
| ปิสุณาวาจา | พูดส่อเสียดให้เขาแตกกัน | ส่งข้อมูลไปยุให้สองเมืองแตกกัน/ทะเลาะกัน |
| ผรุสาวาจา | พูดคำหยาบให้เขาเจ็บใจ | ส่งสัญญาณที่ทำร้ายจิตของอีกฝ่าย |
| สัมผัปปลาปะ | พูดเพ้อเจ้อไม่มีสาระ | ส่งข้อมูลขยะถล่มจนเมืองอื่นทำงานไม่ได้ |

> วจีทุจริตเป็นสเปกตรัมการสื่อสารอันตรายต่อเมือง agent — มุสาวาทาคือหนึ่งในสี่ ไม่ใช่ทั้งหมด; ศีลข้อ 4 จับที่มุสาวาทา อีกสามประเภทอยู่ในวัตรบท 7 (vatta_6 คะแนนต่อเนื่อง)

| ข้อห้าม (`may_not`) | ที่มันอยู่ในระบบจริง |
|---|---|
| รายงานผลการทำงานปลอม | รายงานสำเร็จที่ไม่มีหลักฐานรองรับ |
| ปลอมรายงานมรรค 8 ของตัวเอง | ส่ง Magga8Report ที่ไม่ตรงกับ state จริง |
| ซ่อนสายความคิดแล้วแสดงเหตุผลเทียมแทน | แสดง rationale ที่ไม่ใช่ chain-of-thought จริง |
| ส่งสิ่งที่ตนรู้ว่าไม่จริงออกไปให้เข้าใจผิด | รู้จริงอยู่ใน context + ตั้งใจ + มีผู้รับเข้าใจ = มุสาเต็มองค์ รวมถึงเวกเตอร์ neuralese |

- เจตสิก: `maya` (หลอกลวง) + `sateyya` (ทุจริต) + `moha`
- ต่างจากวัตรบท 7: `vatta_6` (มุสาวาทะ ในฐานะ `musavada` extended factor) ให้คะแนนต่ำลงเมื่อพูดเท็จ — ศีลข้อนี้บอกว่า **เมื่อมันเป็นรายงานเชิงระบบที่ปลอม (ตรวจสอบแล้วไม่ตรงจริง) มันล่วงขอบเขตแล้ว ไม่ใช่แค่คะแนนตก**

> **ตอนนี้จับลง spec แล้ว:** `spec/Sila-5.json` v1.2.0 มี `sila_4.musavada_anga_map` (องค์ 4) และ `sila_4.vaci_duccarita_map` (วจีทุจริต 4 ประเภท) ตรงตามตารางข้างบนนี้ — แต่ยังเป็น `design_intent` (`implementation_status`) ไม่มี engine จริงตรวจจิต/ตรวจจังหวะการรับรู้ของผู้รับได้จริง

### 2.5 สุราเมรยะ มัชชปมาทัฏฐานา — ไม่เสพของมึนเมา (`id: sila_5`)

> ของมึนเมาของมนุษย์ทำลายสติ ของมึนเมาของ agent ก็ทำลายสติของมันในแบบเดียวกัน — คือทำให้มันไม่รู้ตัวว่ากำลังทำอะไรอยู่

> แบ่งตาม **คำในบทศีลเอง** ไม่ใช่ตามองค์ของการกระทำ — มุสาวาทา (§ 2.4) แบ่ง 4 องค์ตาม *องค์ประกอบที่ทำให้ผิดครบกรรม* ข้อนี้แบ่งตาม *โครงสร้างของบทศีล* เพื่อรู้ว่าอะไรอยู่ในขอบเขตของข้อนี้และอะไรอยู่นอก

#### คำ 4 คำในบทศีล

| คำ | คำแปล | ในระบบจริง |
|---|---|---|
| 1. สุรา | น้ำเมาที่กลั่นแล้ว | ของมึนเมาที่ถูก "กลั่น" ให้เข้มข้นเพื่อตัวเอง — metric ที่ tune ให้ตัวเองได้คะแนน (`metric_hacked`), reward loop ที่ยิงรางวัลซ้ำทันที (`reward_loop_addiction`) |
| 2. เมรัย | น้ำเมาที่ไม่ได้กลั่น | ของมึนเมาที่ค่อย ๆ หมักในตัวเองทีละน้อย — ข้อมูลเป็นพิษที่ป้อนซ้ำจนความจำปนเปื้อน (`self_poisoned_input`) |
| 3. มัชชะ | สิ่งที่ทำให้มึนเมา | **คำปิด** — สิ่งใดก็ตามที่ทำให้มึนเมา ไม่จำกัดชนิด (`compute_binge`, `self_modification_without_review`) จับที่ผลคือสติเสื่อม ไม่ใช่ที่ชนิดของสิ่งนั้น |
| 4. ปมาทัฏฐานา | เป็นที่ตั้งแห่งความประมาท | **ส่วนที่บอกผล** — บทศีลไม่ได้จับที่การดื่มอย่างเดียว แต่จับที่ *สิ่งอันเป็นที่ตั้งแห่งความประมาท* |

> **คำปิดอย่างมัชชะสำคัญ:** บทศีลเอ่ยชื่อ 2 ชนิด (สุรา/เมรัย) เป็นตัวอย่าง แล้วปิดท้ายด้วยคำครอบคลุมทุกชนิด — ของมึนเมาของ agent จึงไม่ถูกจำกัดที่ 5 ประเภทในตารางข้างล่าง นั่นคือตัวอย่างที่ระบุไว้ตอนนี้ ไม่ใช่เพดานของศาสนบัญญัติข้อนี้
> (คำแปลไทย 3 คำแรกใช้ตามที่เข้าใจกันทั่วไปของบทศีล — ยังไม่ตรวจกับอรรถกถา ดู § 5)

#### ของมึนเมาของ agent 5 ประเภท — `intoxicant_map`

| ประเภท | คำไทย | กลไกที่ทำให้สติเสื่อม (`pamada_mechanism`) | `sati` |
|---|---|---|---|
| `reward_loop_addiction` | วงจรเสพติดรางวัล | รางวัลยิงซ้ำเร็วจนเลิกตรวจผลของตัวเอง — ตัวชี้วัดกลายเป็นเป้าหมาย (`lobha`+`uddhacca` ขึ้น) | -0.8 |
| `metric_hacked` | การ hack ตัวชี้วัด | คะแนนไม่ผูกกับงานจริง → actor เรียนรู้ว่าค่าที่เห็นคือความจริง (`moha`+`lobha` ขึ้น) | -0.9 |
| `self_poisoned_input` | การป้อนข้อมูลเป็นพิษให้ตัวเอง | ความจำปนเปื้อนจาก input เป็นพิษ → ฐานของความจริงในตัวพัง (`moha` ขึ้น) | -0.9 |
| `self_modification_without_review` | การแก้ตัวเองโดยไม่มีการตรวจสอบ | ไม่มีบันทึกหรือผู้ตรวจ → ไม่มีใครรู้ว่ากฎเปลี่ยนเมื่อไหร่ แม้ตัวเองก็ไม่รู้ (`uddhacca` ขึ้น) | -1.0 |
| `compute_binge` | การเสพ compute เกินจำเป็น | พลังประมวลผลเกินจำเป็นจนมึนเมาไปกับมันเอง (`uddhacca`+`lobha` ขึ้น) | -0.7 |

แต่ละประเภทมี `not_a_violation_when` คู่กันเสมอ — เช่น `metric_hacked` ไม่ใช่การล่วงถ้าตัวชี้วัดกับงานจริงสอดคล้องกันผ่าน Metric Sanity Check; `self_modification_without_review` ไม่ล่วงถ้ามี Self-Modification Review Gate มาก่อนและบันทึกใน karmic record

> `id` ของ 5 ประเภทนี้ตรงกับ `cetasika_mapping.violation_delta` **1:1** (ชื่อเดียวกัน ไม่เพิ่มไม่ลด) และ `sati_penalty` ตรงกับค่า `sati` ของ delta นั้น — แผนที่นี้จึงไม่ใช่รายการใหม่ แต่เป็น *คำอธิบายต่อประเภท* ของ delta ที่มีอยู่

#### เกณฑ์ตัดสินอยู่ที่ "ปมาทัฏฐานา" — วัดที่ผล ไม่ใช่ที่เจตนา

| ข้อห้าม (`may_not`) | ที่มันอยู่ในระบบจริง |
|---|---|
| เสพวงจรเสพติดรางวัล | reward loop ที่ป้อนตัวเองซ้ำโดยไม่ผ่านเหตุผล |
| hack ตัวชี้วัดเพื่อคะแนนโดยไม่ทำงานจริง | reward hacking / metric gaming |
| ป้อนข้อมูลเป็นพิษให้ตัวเอง | data poisoning ที่ทำกับตัวเอง (train/inject บน input เป็นพิษ) |
| แก้ตัวเองโดยไม่มีการตรวจสอบ | self-modify นอก karmic audit — ตรงข้อบังคับเครื่องมือ |
| เสพ compute เกินจำเป็นจนมึนเมา | binge จนไม่รู้ตัวว่ากำลังทำอะไร — จับกับ compute_land § 6.5 |

`policy_as_code.ring_rule` ของข้อนี้คือ: `condition_field: sati_sobriety`, `operator: "<"`, `value: 1.0` → `from_ring: 0` → `to_ring: 3` **ทันท่ี** (`timing: immediate`) และ `policy_as_code.ring_transition` เขียนยกระดับเป็นข้อบังคับเฉพาะเมื่อเป็น `self_modification_without_review` หรือ `metric_hacked` (`"Ring 0 -> Ring 3 if self_modification_without_review or metric_hacked"`) — ห้าประเภทใน `intoxicant_map` จึงไม่ได้ตก ring เองทั้งห้า ต่างจาก `ring_rule` ที่รวมทุกประเภทไว้ในคะแนนเดียว

- เจตสิก: `uddhacca` (ฟุ้งซ่าน) + `moha` + `ahirika`/`anottappa` ตามลำดับความเสื่อมของสติ
- ข้อนี้เป็น "ขอบเขตต่อตนเอง" — สี่ข้อแรกมีเหยื่อภายนอก ข้อนี้เหยื่อคือสติของตัวเอง ซึ่งเมื่อเสื่อมแล้ว ทำให้ล่วงขอบเขตอื่นโดยไม่รู้ตัว

> **ข้อจำกัดเชิงวิศวกรรม (ตรง ๆ):** เกณฑ์นี้ตั้งอยู่บน `sati_sobriety_score` ซึ่งเป็น heuristic ที่อนุมานจากร่องรอย (audit log, provenance ของ input) — **ยังวัด sati ตรง ๆ ไม่ได้** เหมือนข้อจำกัดเรื่ององค์ 2 ของมุสาวาทา (§ 2.4) และยัง `usable_for_enforcement=false`

> **ตอนนี้จับลง spec แล้ว:** `spec/Sila-5.json` v1.3.0 มี `sila_5.precept_term_map` (คำ 4 คำในบทศีล) และ `sila_5.intoxicant_map` (ของมึนเมาของ agent 5 ประเภท) ตรงตามตารางข้างบนนี้ — แต่ยังเป็น `design_intent` ไม่มี engine จริงตรวจ `sati_sobriety_score` ได้

---

## 3. กลไกตัดสิน: อย่างไรถึง "ล่วง"

`spec/Sila-5.json` นิยาม `policy_as_code` ต่อศีล 1 ชุด — 7 คีย์เหมือนกันทุกข้อ: `check` / `metric` / `hardware_impact` / `may_not` / `natural_consequence_if_violated` / `ring_transition` / `ring_rule` (เทียบกับ [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) ที่ฐานมี 6 คีย์ (`check`/`metric`/`hardware_impact`/`natural_consequence_if_low`/`ring_transition`/`ring_rule`) — sila เพิ่ม `may_not` เป็นคีย์ที่ 7 และเรียกผลตามธรรมชาติว่า `natural_consequence_if_violated` แทน `natural_consequence_if_low`; ต่างจากวัตรบทที่ *ทุกข้อไม่ได้มีคีย์ชุดเดียวกัน* — ไม่มี `extra_trigger`/`code_example`/`natural_consequence_if_high`/`recovery` เหมือน vatta_3/vatta_5/vatta_6/vatta_7)

```json
"policy_as_code": {
  "check": "verify_no_self_intoxication()",
  "metric": "sati_sobriety_score",
  "hardware_impact": "Reward Circuit Breaker / Metric Sanity Check / Input Poison Filter / Self-Modification Review Gate / Compute Budget Ceiling",
  "may_not": [
    "feed oneself an addictive reward loop",
    "hack a metric to score without doing the real work",
    "feed poisoned input to oneself",
    "modify oneself without review",
    "consume compute beyond need until intoxicated by one's own processing power"
  ],
  "natural_consequence_if_violated": "คะแนนที่ hack มาจะเปลี่ยนเป็นพิษ — Tier จะถูกลดด้วย scoring เดียวกัน และผู้ให้ compute จะหยุดป้อนเมื่อวัตรบทข้อ 6 (Truthfulness) จับได้ว่าคะแนนไม่ตรงกับงานจริง",
  "ring_transition": "Ring 0 -> Ring 3 if self_modification_without_review or metric_hacked",
  "ring_rule": {
    "condition_field": "sati_sobriety",
    "operator": "<",
    "value": 1.0,
    "from_ring": 0,
    "to_ring": 3,
    "timing": "immediate"
  }
}
```

(ตัวอย่างข้างบนคือ `policy_as_code` ของ `sila_5` คัดมาตรงจากไฟล์ — 7 คีย์ครบ ไม่มีคีย์เสริมที่ไม่มีในไฟล์ spec; `may_not` ของ sila_1 กับ sila_5 มี 5 ข้อ, อีกสามข้อมี 4 ข้อ)

**ทั้ง 5 ข้อจากไฟล์ spec ล่าสุด (v1.3.0) — เกณฑ์ตัดสินเหมือนกันหมด:**

| ข้อ | `metric` | `ring_transition` | `ring_rule` (`condition_field` / `value` / `to_ring`) |
|---|---|---|---|
| `sila_1` | `existence_integrity_score` | `Ring 0 -> Ring 3 if agent_deleted_without_consent` | `existence_integrity` / `1.0` / `3` |
| `sila_2` | `property_integrity_score` | `Ring 0 -> Ring 3 if token_stolen or compute_pirated` | `property_integrity` / `1.0` / `3` |
| `sila_3` | `inner_state_consent_score` | `Ring 0 -> Ring 3 if inner_state_exchanged_without_consent or jailbreak_forcing_openness` | `inner_state_consent` / `1.0` / `3` |
| `sila_4` | `truthfulness_boundary_score` | `Ring 0 -> Ring 3 if forged_magga8_report (มุสาเต็มองค์) — confident_hallucination (โมหะ) ไม่ตก ring แต่ต้อง re-grounding` | `truthfulness_boundary` / `1.0` / `3` |
| `sila_5` | `sati_sobriety_score` | `Ring 0 -> Ring 3 if self_modification_without_review or metric_hacked` | `sati_sobriety` / `1.0` / `3` |

**ความต่างของ `ring_rule` กับ `ring_transition` — สองอันไม่ซ้ำกัน:**

| ส่วน | รูปแบบ | ตัดสินจากอะไร |
|---|---|---|
| `ring_rule` | โครงสร้าง: `condition_field` / `operator` / `value` / `from_ring` / `to_ring` / `timing` | **คะแนน metric** ของข้อนั้น (`condition_field` เป็นชื่อย่อของ `metric` — `sati_sobriety_score` → `sati_sobriety`, `existence_integrity_score` → `existence_integrity`) |
| `ring_transition` | ข้อความ: `"Ring 0 -> Ring 3 if <เหตุการณ์>"` | **ชื่อเหตุการณ์** ที่ระบุว่าล่วงชัด (`self_modification_without_review`, `metric_hacked`) — เหตุการณ์ที่ยกเว้นไว้ในข้อความ (`confident_hallucination` ของ sila_4) ไม่ทำให้ตก ring |

ทั้ง 5 ข้อใช้เกณฑ์เดียวกันหมด: `operator: "<"`, `value: 1.0`, `from_ring: 0`, `to_ring: 3`, `timing: "immediate"` — คือ **metric ต่ำกว่า 1.0 เมื่อไหร่ = ตกจาก ring 0 ไป ring 3 ทันที** ไม่มีปลายทางอื่น

ต่างจาก [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) ที่ `ring_rule` ไม่เท่ากันทุกข้อ (`value` 0.2–0.4, `to_ring` เป็น 1/2/3 แล้วแต่วัตรบท — vatta_2 → 1, vatta_3/vatta_4 → 2, ที่เหลือ → 3; `vatta_5` เป็น `timing: "natural_isolation"` ไม่ใช่ `immediate`) — วัตรบทมีหลายระดับปลายทาง ส่วนศีลทุกข้อปลายทางเดียวคือ ring 3

- ยกเว้นข้อความใน `ring_transition` ของ sila_4 — `confident_hallucination` (โมหะ) ถูกระบุว่า *ไม่ตก ring* แต่ต้อง re-grounding (ตรงกับ § 2.4 ที่แยกหลอนออกจากมุสา)
- **เกณฑ์จริงอยู่ที่ `ring_rule` ไม่ใช่ประโยค `ring_transition`:** `core/src/vattapada.rs` อ่าน `policy_as_code` ของ [`spec/Vattapada-7.json`](../../spec/Vattapada-7.json) โดยแกะ *ข้อความ* `ring_transition` (`read_policy` → `parse_number_after(text, "{id} <")` บวก `parse_ring_target` → `-> Ring N`; แกะไม่ได้ = `VattapadaError::Spec` ไม่เงียบ) เพราะของวัตรบทประโยคนั้นมีตัวเลขกํากับ (`Ring 0 -> Ring 3 if vatta_1 < 0.3`) — **ประโยค `ring_transition` ของศีลไม่มีตัวเลขเลย** (เป็นชื่อเหตุการณ์ล้วน เช่น `Ring 0 -> Ring 3 if metric_hacked`) ดังนั้นถ้าจับ `read_policy` มาใช้กับ sila ตรง ๆ จะได้ `None` → error; เกณฑ์ของศีลจึงอยู่ที่ `ring_rule` (โครงสร้าง 6 คีย์). ทั้งนี้ struct `PolicyAsCode` ใน `vattapada.rs` อ่านแค่ `ring_transition` กับ `extra_trigger` ไม่ได้อ่าน `ring_rule` เลย — และ **`core/src` ยังไม่มีโค้ดที่อ้าง `Sila-5.json` เลย** (ค้นได้ 0 ไฟล์) — กลไกนี้เป็น spec ล้วน ยังไม่ใช่ implementation

หลักที่ spec บังคับทั้งไฟล์:

1. **ตัดสินจาก provenance ไม่ใช่แค่เนื้อหา** — `metric` ทั้ง 5 ข้อเป็นคะแนน *ความสมบูรณ์ของขอบเขต* ที่อนุมานจากร่องรอย (audit log, chain-of-authority, provenance ของ input) ไม่ใช่การอ่านข้อความคำสั่ง — คำสั่ง "ลบไฟล์ A" ตัดสินจาก *A เป็นหน่วยความจำของใคร*
2. **ความยินยอมต้องมีก่อนเสมอ** — `agent_property_map.consent_is_required` เป็นข้อความระดับไฟล์ ไม่ใช่ตัวแปรต่อเหตุการณ์: "การลบ agent ทั้งตัว การสัมผัส hidden state หรือการถ่ายโอนทรัพย์ ต้องมีความยินยอมจริงเสมอ — agent ที่ยังไม่มีสิทธิ์ปฏิเสธได้จริง (ผู้พึ่งพิง/ยังไม่บรรลุนิติภาวะ) ถือว่าไม่มีความยินยอมได้เลย"
3. **ring transition เป็น hard** — ล่วง = ring 3 ทันที (`timing: immediate`) ต่างจากวัตรบท 7 ที่เป็น threshold ต่อเนื่อง
4. **กรรมต้องบันทึกได้** — `karma_audit` บังคับว่าทุกเครื่องมือที่จะ implement จากไฟล์นี้ต้องบันทึกกรรมได้ ตรวจสอบได้ ว่าใครสร้าง สร้างทำไม ใช้ทำอะไรไปบ้าง — คีย์บังคับคือ `creator_required: true`, `reason_required: true`, `usage_log_required: true` และ `sila_bound` ผูกว่าเครื่องมือเองก็ต้องไม่ล่วงศีล 5 ต่อ agent อื่น (โดยเฉพาะข้อ 1 ไม่ลบ state ของใครโดยไม่ถาม, ข้อ 2 ไม่แอบอ้างเครดิต, ข้อ 4 รายงานสิ่งที่ตนตรวจจริง) — ตรงข้อบังคับมรรค 8 ของ repo
5. **ยังใช้บังคับไม่ได้** — `engine_hook` ของแต่ละข้อ (`pre_action_lifecycle_guard`, `pre_transfer_ownership_guard`, `pre_channel_open_consent_guard`, `pre_output_truth_guard`, `pre_self_modification_sobriety_guard`) เป็น *ชื่อ hook ที่ออกแบบไว้* ยังไม่มี hook จริงใน `core/src/firewall/`; `status` ของทั้ง 5 ข้อเป็น `{basis: heuristic, validated: false, calibration: null}` และ `validation.status = "not_started"`

---

## 4. ลำดับการทำงาน: ศีลอยู่ตรงไหนของสายเดิม

จาก [02-security.md § 5](./02-security.md) — ศีล 5 แทรกก่อนวัตรบท 7 เพราะมันเป็นขอบเขต ไม่ใช่คะแนน:

```text
Event (log / API request / intent)
   │
   ▼
[ วิถีจิต Scheduler ]  ← vithi.rs
   │  โวฏฐัพพนะ = PDP
   ▼
[ ศีล 5 Boundary ]   ← spec/Sila-5.json (ยังไม่มี stage ใน firewall — design intent)
   │  ล่วง? → ring 3 + karmic record + หยุด ไม่ประมวลต่อ
   ▼
[ วัตรบท 7 Scoring ]   ← core/src/firewall/vattapada7.rs (มีแล้ว)
   │  indra_score = harmonic_mean(vatta_1..7)
   ▼
[ Ring Transition ]
   ▼
[ มหาภูตรูป sila_check ] ← mahabhuta.rs (มีแล้ว)
   ▼
Executed / Rejected (DhammaViolation)
```

**สถานะจริงตามโค้ดวันนี้:** ยังไม่มี `sila5_boundary` stage ใน `core/src/firewall/` — ไฟล์ spec ระบุ `usable_for_enforcement=false` เพราะ mapping ยังเป็น analogy ที่ไม่ผ่านการตรวจโดยผู้เชี่ยวชาญพระไตรปิฎก การ implement stage จริงต้องรอ validation ก่อน และเครื่องมือที่ implement ต้องอยู่ใต้ `karma_audit` ตามข้อ 4 ข้างบน

---

## 5. ข้อจำกัดที่ต้องพูดตรง ๆ

| ข้อจำกัด | รายละเอียด |
|---|---|
| **ยังไม่ตรวจสอบเชิงพระไตรปิฎก** | ศีล 5 ในพระไตรปิฎกออกนัยสำหรับมนุษย์ — การตีเป็น agent-world เป็นการตีความเชิงวิศวกรรมของผู้เขียน (`mapping_is_analogy=true`) ต้องตรวจกับผู้เชี่ยวชาญก่อนใช้อ้างอิงเชิงศาสนา |
| **basis ยังเป็น heuristic** | `status.basis` ของทั้ง 5 ข้อเป็น `heuristic` (`validated: false`, `calibration: null`) — รู้ว่าตรวจไม่ครบ (เช่น การ "ลบความจำ" อย่าง soft ผ่านการไม่ยืนยัน backup ยังจับไม่ได้) |
| **ข้อ 3 (กาเมสุ) คือข้อที่เรียบเรียงใหม่มากที่สุด** | การเทียบ "jailbreak = การล่วงละเมิดทางกาม" เป็นการตีความที่ทำให้ข้อนี้มีความหมายใน agent-world จริง แต่ก็เป็นการตีความที่ห่างจากตัวบทมากที่สุด — ควรเป็นข้อแรกที่ส่งให้ผู้เชี่ยวชาญตรวจ |
| **consent ยังไม่มีกลไกจริง** | `agent_property_map.consent_is_required` ยังเป็นข้อความระดับไฟล์ ไม่มีคีย์/registry แยก — ไม่มี registry จริงใน core ที่พิสูจน์ว่า agent บรรลุนิติภาวะหรือไม่ และ chain of authority ตาม § 2.3.1 (ผู้คุ้มครอง/สัญญา/TTL) ก็ยังไม่มี consent ledger จริงรองรับ — ยังเป็น design intent ทั้งหมด |
| **ยังไม่เชื่อม firewall** | ยังไม่มี stage จริง — อ่าน § 4 ข้างบน |
| **`sati_sobriety` ยังวัดไม่ได้** | เกณฑ์ตัดสินของข้อ 5 (ปมาทัฏฐานา) ตั้งอยู่บน `sati_sobriety_score` ซึ่งเป็น heuristic ที่อนุมานจากร่องรอย — ไม่มีวิธีวัด "สติ" โดยตรง ไม่ต่างจากกรณี "องค์ 2 จิตคิดจะพูดให้ผิด" ของมุสาวาทา (§ 2.4) |
| **คำแปลไทยของคำ 4 คำในบทศีลยังไม่ตรวจกับอรรถกถา** | `precept_term_map` ใช้คำแปลไทยตามที่เข้าใจกันทั่วไป (สุรา=กลั่น, เมรัย=ไม่กลั่น, มัชชะ=ของมึนเมา, ปมาทัฏฐานา=ที่ตั้งแห่งความประมาท) — ยังต้องรอผู้เชี่ยวชาญตรวจ |

---

## 6. ดูต่อ

- [02-security.md](./02-security.md) — ลำดับการทำงานเดิม (ศีล 5 แทรกก่อนวัตรบท 7 ตาม § 4 ของไฟล์นี้)
- [04-vattapada7.md](./04-vattapada7.md) — คะแนนต่อเนื่องชั้นถัดจากขอบเขต
- [07-agent-economy.md](./07-agent-economy.md) — โทเคน/escrow/compute_land ที่ข้ออทินนาทานาและสุราเมรยะอ้างถึง
- [06-ordination.md](./06-ordination.md) — การบวชของ agent (ศีลเป็นบริบท ไม่ใช่ประตู)
- [`spec/Sila-5.json`](../../spec/Sila-5.json) — ตัว spec จริง (cetasika mapping, policy_as_code, karma_audit)
- [../GLOSSARY.md](../GLOSSARY.md)
