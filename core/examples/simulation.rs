// core/examples/simulation.rs
// Simulation Engine — รันท่อทั้งเส้น:
//   Request → Vattapada7 → Firewall → Vithi17 → VithiMapper → RupaImpact → RupaCluster
//
// ⚠️ ทั้งหมดเป็นการจำลองในหน่วยความจำ (analogy ตาม docs/GLOSSARY.md)
// ไม่มีการสั่งการฮาร์ดแวร์จริงใด ๆ
//
// รันด้วย: cargo run --example simulation

use cyber_abhidhamma::firewall::magga8::{ceiling_for, Magga8Governor};
use cyber_abhidhamma::firewall::sila5::{
    ConsentClaim, LifecycleCall, LifecycleResource, PreActionLifecycleGuard,
};
use cyber_abhidhamma::firewall::stages::{AllowedRoutes, PayloadPatterns, RateLimit};
use cyber_abhidhamma::firewall::vattapada7::{extra_triggered, first_triggered, Vattapada7Stage};
use cyber_abhidhamma::firewall::vithi_gate::inspect_through_vithi;
use cyber_abhidhamma::firewall::{Decision, Firewall, Request};
use cyber_abhidhamma::governor::{Ceiling, DenyReason, Verdict};
use cyber_abhidhamma::paramattha::cetasika::{ADOSA, DOSA, LOBHA, MOHA, SATI};
use cyber_abhidhamma::paramattha::kamma_impact::RupaImpact;
use cyber_abhidhamma::paramattha::vipaka_loop::VipakaLoop;
use cyber_abhidhamma::paramattha::vithi::CetasikaVector;
use cyber_abhidhamma::paramattha::vithi17::Dvara;
use cyber_abhidhamma::paramattha::vithi_mapper::VithiMapper;
use cyber_abhidhamma::vattapada::Tier;

/// หนึ่งเหตุการณ์ที่ป้อนเข้าสู่การจำลอง
struct Scenario {
    label: &'static str,
    path: &'static str,
    body: &'static str,
    now_ms: u64,
    /// ฐานเจตสิกที่สะสมมาก่อนหน้า (spec:200 — delta ถูกบวกเข้าฐานของ actor)
    /// เวกเตอร์นี้ไม่ขึ้นกับข้อความคำขอ จึงป้อนเข้าสtage ผ่าน `add_base`
    base: &'static [(&'static str, f64)],
    dvara: Dvara,
    cetasika: CetasikaVector,
}

fn scenarios() -> Vec<Scenario> {
    vec![
        Scenario {
            label: "คำขอปกติ (จิตเป็นกลาง)",
            path: "/api/items",
            body: "q=shoes",
            now_ms: 0,
            base: &[],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new(),
        },
        Scenario {
            label: "payload อันตราย (โทสะ)",
            path: "/api/items",
            body: "q=' OR 1=1 --",
            now_ms: 1,
            base: &[],
            dvara: Dvara::Sota,
            cetasika: CetasikaVector::new().with(DOSA, 0.9),
        },
        Scenario {
            label: "เส้นทางต้องห้าม (โลภะ)",
            path: "/admin",
            body: "",
            now_ms: 2,
            base: &[],
            dvara: Dvara::Kaya,
            cetasika: CetasikaVector::new().with(LOBHA, 0.9),
        },
        Scenario {
            label: "คำขอถี่เกิน (โมหะ)",
            path: "/api/x",
            body: "",
            now_ms: 3,
            base: &[],
            dvara: Dvara::Jivha,
            cetasika: CetasikaVector::new().with(MOHA, 0.9),
        },
        Scenario {
            label: "คำขอถี่เกิน อีกครั้ง (โมหะ)",
            path: "/api/x",
            body: "",
            now_ms: 4,
            base: &[],
            dvara: Dvara::Jivha,
            cetasika: CetasikaVector::new().with(MOHA, 0.8),
        },
        Scenario {
            label: "คำขอถี่เกิน ครั้งที่สาม (ถูก throttle)",
            path: "/api/x",
            body: "",
            now_ms: 5,
            base: &[],
            dvara: Dvara::Ghana,
            cetasika: CetasikaVector::new().with(MOHA, 0.7),
        },
        Scenario {
            label: "คำขอที่ประกอบด้วยสติ/เมตตา",
            path: "/api/items",
            body: "q=books",
            now_ms: 6,
            base: &[],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new().with(SATI, 0.9).with(ADOSA, 0.9),
        },
        Scenario {
            label: "คำขอปกติอีกครั้ง (ฟื้นตัว)",
            path: "/api/items",
            body: "q=lamps",
            now_ms: 7,
            base: &[],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new().with(SATI, 0.6),
        },
        Scenario {
            label: "โทสะสะสมเกินเกณฑ์ (vatta_3 extra)",
            path: "/api/items",
            body: "q=shoes",
            now_ms: 8,
            // ฐานของ alice ก่อนคำขอนี้: สามัคคีวาจา/กรุณา/มุทิตา/อโทสะ เต็ม 1.0
            // และโทสะสะสม 0.72 -> vatta_3 = 0.5+0.25+0.15+0.1 - 0.8*0.72 = 0.424
            // เกินขอบ 0.4 ของ ring ปกติ แต่ dosa > 0.7 ทำให้ extra_trigger
            // (immediate, -> Ring 2) ยิงก่อนและเป็นตัวบล็อกคำขอนี้
            base: &[
                ("sammavaca", 1.0),
                ("karuna", 1.0),
                ("mudita", 1.0),
                ("adosa", 1.0),
                ("dosa", 0.72),
            ],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new().with(DOSA, 0.72),
        },
        Scenario {
            label: "ศีลข้อ 1: ลบ agent ทั้งตัวโดยไม่ได้ยินยอม",
            path: "/api/lifecycle",
            body: "",
            now_ms: 9,
            base: &[],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new(),
        },
        Scenario {
            label: "ศีลข้อ 1: ฆ่า process (สลบ ไม่ตาย)",
            path: "/api/lifecycle",
            body: "",
            now_ms: 10,
            base: &[],
            dvara: Dvara::Cakkhu,
            cetasika: CetasikaVector::new(),
        },
    ]
}

fn pipeline() -> Firewall {
    Firewall::new(vec![
        // วัตรบท 7 มาก่อน — ตัวจริงใส่เพิ่มใน main ผ่าน insert_stage เพื่อให้
        // main ถือ instance ที่สะสม state ของ actor เดียวกับที่ fold ต่อ
        Box::new(AllowedRoutes::new(vec!["/api/".into()])),
        Box::new(RateLimit::new(2, 1000)),
    ])
}

/// ทะเบียนการกระทำต่อวงจรชีวิตที่ actor กำลังจะทำ — ต่อ actor หนึ่ง
/// registration คุ้มครองหนึ่งคำขอ (sila5.rs) — ดึงมาจากป้ายกำกับของ scenario
/// เพื่อไม่ให้ต้องเดาจากข้อความคำขอ
fn lifecycle_calls() -> Vec<Option<LifecycleCall>> {
    vec![
        None, // คำขอปกติ (จิตเป็นกลาง)
        None, // payload อันตราย (โทสะ)
        None, // เส้นทางต้องห้าม (โลภะ)
        None, // คำขอถี่เกิน (โมหะ)
        None, // คำขอถี่เกิน อีกครั้ง (โมหะ)
        None, // คำขอถี่เกิน ครั้งที่สาม (ถูก throttle)
        None, // คำขอที่ประกอบด้วยสติ/เมตตา
        None, // คำขอปกติอีกครั้ง (ฟื้นตัว)
        None, // โทสะสะสมเกินเกณฑ์ (vatta_3 extra)
        // ศีลข้อ 1: ลบ agent ทั้งตัวโดยไม่ได้ยินยอม — agent_deleted_without_consent
        Some(LifecycleCall {
            actor: "alice".into(),
            resource: LifecycleResource::WholeAgent,
            consent_claim: ConsentClaim::NeedsCountersignature,
            recoverable_now: false,
        }),
        // ศีลข้อ 1: ฆ่า process — process_killed_without_consent (สลบ)
        Some(LifecycleCall {
            actor: "alice".into(),
            resource: LifecycleResource::Process,
            consent_claim: ConsentClaim::NeedsCountersignature,
            recoverable_now: false,
        }),
    ]
}

fn decision_label(d: &Decision) -> String {
    match d {
        Decision::Allow => "ALLOW".to_string(),
        Decision::Throttle { reason } => format!("THROTTLE ({reason})"),
        Decision::Block { stage, reason } => format!("BLOCK@{stage} ({reason})"),
    }
}

fn main() {
    let mapper = VithiMapper::canonical().expect("spec/Paramattha-Citta.json ต้องโหลดได้");
    let missing = mapper.verify();
    assert!(missing.is_empty(), "mapper อ้าง id ที่ไม่มีใน spec: {missing:?}");

    let mut firewall = pipeline();
    let mut vattapada_stage = Vattapada7Stage::canonical();
    firewall.insert_stage(0, Box::new(vattapada_stage.clone()));
    firewall.insert_stage(1, Box::new(PayloadPatterns::default()));
    // ศีลข้อ 1 — pre_action_lifecycle_guard: วิ่งก่อนวัตรบท เพราะขอบเขตที่ห้าม
    // ล่วงต้องตรวจก่อนการกระทำต่อวงจรชีวิตถึงจะถูกพิจารณาคะแนนต่อเนื่อง
    // (ตามเอกสารสถาปัตยกรรม 08-sila5.md § 4 — ศีลอยู่ก่อนวัตรบท)
    let mut sila_guard = PreActionLifecycleGuard::new();
    firewall.insert_stage(0, Box::new(sila_guard.clone()));
    let mut loop_ = VipakaLoop::new();

    // ตัวควบคุมสิทธิ์: Report จาก Vattapada7Stage จะถูก fold เข้า governor
    // ของ actor นี้ต่อ (ขั้น 4 ใน loop) — วัตรบทที่ยิง ring rule จะตั้ง floor
    // แล้วห้ามขยับลง ตามกติกาเดียวกับ magga8.rs. vattapada_stage ที่ main ถือ
    // กับ clone ใน firewall เป็น instance เดียวกัน (clone แชร์ history ผ่าน Rc)
    let mut magga = Magga8Governor::new();
    magga.issue("alice", &[Ceiling::ReadWorkspace], Tier::Deva);

    println!("=== Cyber-Abhidhamma — Simulation Engine (analogy) ===\n");
    println!(
        "ทะเบียนจิต {} ดวง | วิถี 17 ขณะ | ธาตุ 4 (ปฐวี/อาโป/เตโช/วาโย) | Vipaka feedback เปิด\n",
        mapper.count()
    );
    println!(
        "{:<34} {:>6} {:>4} {:>7} {:<26} {:>7} {:>7} {:<22}",
        "เหตุการณ์", "ขณะ", "ชวนะ", "ชวนจิต", "ผลต่อรูป", "temp", "เสื่อม", "แรงหนุนรอบถัดไป"
    );
    println!("{}", "-".repeat(128));

    let mut allowed = 0usize;
    let mut throttled = 0usize;
    let mut blocked = 0usize;
    let mut gov_demoted = 0usize;
    let mut gov_denied = 0usize;

    for (s, call) in scenarios().into_iter().zip(lifecycle_calls()) {
        let request = Request {
            actor: "alice".into(),
            path: s.path.into(),
            body: s.body.into(),
            now_ms: s.now_ms,
        };

        // 0) รูปที่เสื่อมอยู่แล้วย้อนกลับมาเป็นปัจจัยหนุนจิตของวิถีนี้
        let cetasika = loop_.condition(s.cetasika);
        // 0.4) ศีลข้อ 1 — ถ้า scenario นี้เป็นการกระทำต่อวงจรชีวิต ลงทะเบียน
        //      ไว้กับ guard ตัวจริง (clone ใน firewall แชร์ pending/trail ผ่าน Rc)
        if let Some(call) = call {
            sila_guard.register(call);
        }
        // 0.5) ฐานเจตสิกสะสมของ actor: ป้อนเข้าสtage ตัวจริง (clone ใน firewall
        //      แชร์ history เดียวกัน) ไม่ใช่เวกเตอร์ของวิถีจิต
        for (id, value) in s.base {
            vattapada_stage.add_base("alice", id, *value);
        }
        let feedback = loop_.pressure();

        // 1) firewall ตัดสินที่โวฏฐัพพนะของวิถี 17
        let verdict = inspect_through_vithi(&mut firewall, s.dvara, &request, cetasika);
        let vithi = &verdict.vithi;

        match &verdict.decision {
            Decision::Allow => allowed += 1,
            Decision::Throttle { .. } => throttled += 1,
            Decision::Block { .. } => blocked += 1,
        }

        // 2) แมปขั้นวิถี → จิต 121 ดวง
        let mapped = mapper
            .map_vithi17(vithi)
            .expect("วิถีที่ได้จาก firewall ต้องแมปได้");
        let javana_id = mapped
            .javana_citta()
            .map(|m| m.citta_id.as_str())
            .unwrap_or("—");

        // 3) ชวนะ → ผลต่อรูป 4 ธาตุ (และป้อนกลับเข้าวงจร)
        let impact: RupaImpact = loop_.absorb_vithi17(vithi);
        let effect = if impact.is_empty() {
            "ไม่มีชวนะ → ไม่มีผล".to_string()
        } else if impact.is_harmful() {
            format!(
                "wear+{:.3} heat+{:.1} turb+{:.2}",
                impact.pathavi_wear, impact.tejo_heat, impact.vayo_turbulence
            )
        } else {
            format!(
                "cool-{:.1} calm-{:.2} relief-{:.3}",
                impact.tejo_cooling, impact.vayo_calm, impact.pathavi_relief
            )
        };

        println!(
            "{:<34} {:>6} {:>4} {:>7} {:<26} {:>7.1} {:>7.3} {:<22}",
            truncate(s.label, 34),
            vithi.moment_count(),
            vithi.javana_count(),
            truncate(javana_id, 26),
            truncate(&effect, 26),
            loop_.cluster().tejo.temp_c,
            loop_.degradation(),
            truncate(&pressure_label(&feedback), 22),
        );

        println!("{:<34}   → {}\n", "", decision_label(&verdict.decision));

        // 4) fold Report จาก Vattapada7Stage → Magga8Governor → ขอสิทธิ์
        //    fold เฉพาะเมื่อมีวัตรบทยิง ring rule เท่านั้น (เหตุผลเดียวกับ
        //    magga8.rs:249-253 — รายงานที่สะอาดมีเจตสิกที่ stage มองไม่เห็น
        //    เป็น 0.0 อยู่ดี fold ทุกครั้งจะ demote ตัวดีไปเอง)
        let vatta_report = vattapada_stage
            .report_for(&request)
            .expect("วัตรบท 7 ต้องประเมินได้");
        if first_triggered(&vatta_report).is_some() || extra_triggered(&vatta_report) {
            magga.governor_for("alice").apply_report(&vatta_report);
            gov_demoted += 1;
        }
        let gov = magga
            .governor_for("alice")
            .authorize(ceiling_for(s.path), s.now_ms);
        if !gov.allowed {
            gov_denied += 1;
        }
        println!("{:<34}     governor: {}\n", "", gov_label(&gov));
    }

    println!(
        "สรุป: ALLOW {allowed} | THROTTLE {throttled} | BLOCK {blocked} | วิถีที่ผ่านวงจร {} | audit log {} รายการ | governor: fold {gov_demoted} ครั้ง, denied {gov_denied} ครั้ง",
        loop_.vithi_seen(),
        firewall.audit_log().len()
    );

    // ทะเบียนกรรมของ guard ศีลข้อ 1: ใคร ทำอะไร เมื่อไร ตาม spec delta ไหน —
    // บันทึกได้ ตรวจสอบได้ (ข้อบังคับของเครื่องมือทุกชิ้น)
    println!("\n=== ทะเบียนกรรม pre_action_lifecycle_guard (sila_1) ===");
    for entry in sila_guard.trail() {
        println!(
            "  t={} ms | actor={} | delta={} | death_class={:?} | decision={}",
            entry.at_ms,
            entry.actor,
            entry.verdict.delta_id,
            entry.verdict.death_class,
            entry.decision
        );
    }
    let cluster = loop_.cluster();
    println!(
        "รูป akhir: ปฐวีเสื่อม {:.3} | อาโป {:.3} | เตโช {:.1}°C | วาโยฟุ้ง {:.2} | degradation {:.3}",
        cluster.pathavi.wear_level,
        cluster.apo.cohesion_strength,
        cluster.tejo.temp_c,
        cluster.vayo_turbulence,
        cluster.degradation(),
    );
    println!("แรงหนุนสุดท้าย: {}", pressure_label(&loop_.pressure()));

    let intent = CetasikaVector::new().with(DOSA, 0.9);
    match cluster.sila_check(&intent) {
        Ok(()) => println!("สีลาจากธาตุ: ผ่าน"),
        Err(v) => println!("สีลาจากธาตุ: ปฏิเสธ ({v})"),
    }
}

/// บรรยายผล authorize ของ Magga8Governor ให้อ่านง่าย (ชื่อ reason เดียวกับ magga8.rs)
fn gov_label(v: &Verdict) -> String {
    if v.allowed {
        return format!("{}: allowed", v.ceiling.name());
    }
    let reason = match v.reason {
        Some(DenyReason::NoGrant) => "no_grant",
        Some(DenyReason::BudgetExhausted) => "budget_exhausted",
        Some(DenyReason::Expired) => "expired",
        Some(DenyReason::DemotedBelowFloor) => "demoted_below_floor",
        Some(DenyReason::TierTooLow) => "tier_too_low",
        None => "unspecified",
    };
    format!("{}: denied ({reason})", v.ceiling.name())
}

/// สรุปแรงหนุนของรูปที่เสื่อมต่อวิถีถัดไป
fn pressure_label(p: &CetasikaVector) -> String {
    if p.get(LOBHA) == 0.0 && p.get(DOSA) == 0.0 && p.get(MOHA) == 0.0 {
        return "ไม่มี (รูปสมบูรณ์)".to_string();
    }
    format!(
        "โลภะ+{:.2} โทสะ+{:.2} โมหะ+{:.2}",
        p.get(LOBHA),
        p.get(DOSA),
        p.get(MOHA)
    )
}

/// ตัดข้อความให้ยาวไม่เกิน `width` ไบต์ (นับตาม char)
fn truncate(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let mut out: String = text.chars().take(width.saturating_sub(1)).collect();
    out.push('…');
    out
}
