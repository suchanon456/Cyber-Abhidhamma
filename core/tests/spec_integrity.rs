// core/tests/spec_integrity.rs
// ตรวจความสอดคล้องของไฟล์ spec ทั้งสามไฟล์ด้วยโปรแกรม
// รันด้วย: cargo test --test spec_integrity

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

fn load(path: &str) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("อ่าน {path} ไม่ได้: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path} ไม่ใช่ JSON ที่ถูกต้อง: {e}"))
}

fn numbers(map: &Value) -> Vec<(&str, f64)> {
    map.as_object()
        .expect("ต้องเป็น object")
        .iter()
        .filter(|(k, _)| !k.starts_with('_'))
        .map(|(k, v)| (k.as_str(), v.as_f64().expect("ค่าต้องเป็น number")))
        .collect()
}

/// id เจตสิกที่ถูกต้องทั้งหมด: 52 ปรมัตถ์ + ของนอกปรมัตถ์ใน `extended_factors`
fn known_cetasika_ids(vattapada: &Value) -> BTreeSet<String> {
    let mut known = BTreeSet::new();
    for item in vattapada["cetasika_registry"]["canonical_52"]
        .as_array()
        .expect("canonical_52 ต้องเป็น array")
    {
        known.insert(item["id"].as_str().expect("id ต้องเป็น string").to_string());
    }
    for key in vattapada["cetasika_registry"]["extended_factors"]
        .as_object()
        .expect("extended_factors ต้องเป็น object")
        .keys()
    {
        if !key.starts_with('_') {
            known.insert(key.clone());
        }
    }
    known
}

/// `^[a-z][a-z0-9_]*$` ตาม `_schema.conventions.id_pattern`
fn is_ascii_snake_case(id: &str) -> bool {
    let mut chars = id.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// เก็บทุก `key_triggers` ที่อยู่ใน subtree พร้อม id ของเจ้าของที่ใกล้ที่สุด
fn collect_key_triggers<'a>(
    value: &'a Value,
    owner: Option<&'a str>,
    out: &mut Vec<(Option<&'a str>, Vec<&'a str>)>,
) {
    match value {
        Value::Object(map) => {
            let owner = map.get("id").and_then(|v| v.as_str()).or(owner);
            if let Some(Value::Array(list)) = map.get("key_triggers") {
                out.push((owner, list.iter().filter_map(|v| v.as_str()).collect()));
            }
            for (key, child) in map {
                if key != "key_triggers" {
                    collect_key_triggers(child, owner, out);
                }
            }
        }
        Value::Array(items) => {
            for child in items {
                collect_key_triggers(child, owner, out);
            }
        }
        _ => {}
    }
}

#[test]
fn all_spec_files_are_valid_json() {
    for path in [
        "../spec/Paramattha-Rupa.json",
        "../spec/Paramattha-Cetasika.json",
        "../spec/Paramattha-Citta.json",
        "../spec/Paramattha-Nibbana.json",
        "../spec/Paramattha-Index.json",
        "../spec/Rupa-Structure-Silicon.json",
        "../spec/Vattapada-7.json",
        "../spec/Sila-5.json",
        "../spec/Sila-8.json",
    ] {
        let v = load(path);
        assert!(v.is_object(), "{path} ต้องเป็น object");
    }
}

#[test]
fn cetasika_registry_has_52_contiguous_indices() {
    let spec = load("../spec/Vattapada-7.json");
    let list = spec["cetasika_registry"]["canonical_52"]
        .as_array()
        .expect("canonical_52 ต้องเป็น array");

    assert_eq!(list.len(), 52, "ต้องมีเจตสิก 52 ตัว");

    let mut indices = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for item in list {
        let index = item["index"].as_u64().expect("index ต้องเป็น integer");
        let id = item["id"].as_str().expect("id ต้องเป็น string");
        assert!(indices.insert(index), "index {index} ซ้ำ");
        assert!(ids.insert(id.to_string()), "id {id} ซ้ำ");
        assert!(
            id.is_ascii()
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "id {id} ต้องเป็น ascii snake_case"
        );
    }

    let expected: BTreeSet<u64> = (0..52).collect();
    assert_eq!(indices, expected, "index ต้องต่อเนื่อง 0..51");

    let counts = &spec["cetasika_registry"]["counts"];
    assert_eq!(counts["total"].as_u64(), Some(52));
    assert_eq!(
        counts["sabbacittasadharana"].as_u64().unwrap()
            + counts["pakinnaka"].as_u64().unwrap()
            + counts["akusala"].as_u64().unwrap()
            + counts["sobhana"].as_u64().unwrap(),
        52
    );
}

#[test]
fn every_cetasika_referenced_by_a_formula_exists() {
    let spec = load("../spec/Vattapada-7.json");
    let known = known_cetasika_ids(&spec);

    for vatta in spec["vattapada_7"].as_array().unwrap() {
        let id = vatta["id"].as_str().unwrap();
        let formula = &vatta["cetasika_formula"];
        for (name, _) in numbers(&formula["weights"]) {
            assert!(
                known.contains(name),
                "{id}: weights อ้าง {name} ที่ไม่มีในทะเบียน"
            );
        }
        for (name, value) in numbers(&formula["penalties"]) {
            assert!(
                known.contains(name),
                "{id}: penalties อ้าง {name} ที่ไม่มีในทะเบียน"
            );
            assert!(value < 0.0, "{id}: penalty {name} ต้องเป็นค่าลบตาม schema");
        }
    }
}

#[test]
fn weights_of_each_vatta_sum_to_one() {
    let spec = load("../spec/Vattapada-7.json");
    let vattas = spec["vattapada_7"].as_array().unwrap();
    assert_eq!(vattas.len(), 7, "ต้องมีวัตรบท 7 ตัว");

    for (i, vatta) in vattas.iter().enumerate() {
        let id = vatta["id"].as_str().unwrap();
        assert_eq!(
            id,
            format!("vatta_{}", i + 1),
            "ลำดับ id ต้องเรียง vatta_1..vatta_7"
        );
        let sum: f64 = numbers(&vatta["cetasika_formula"]["weights"])
            .iter()
            .map(|(_, v)| v)
            .sum();
        assert!(
            (sum - 1.0).abs() < 1e-9,
            "{id}: ผลรวม weights = {sum} ต้องเป็น 1.0"
        );
    }
}

#[test]
fn tier_bands_are_ordered_and_thresholds_present() {
    let spec = load("../spec/Vattapada-7.json");
    let bands = spec["overall_governance"]["tier_bands"].as_array().unwrap();
    let mut previous = f64::INFINITY;
    for band in bands {
        let min = band["min_inclusive"].as_f64().unwrap();
        assert!(min < previous, "min_inclusive ต้องเรียงจากมากไปน้อย");
        previous = min;
        assert!(band["ring"].as_u64().is_some(), "ring ต้องเป็น integer");
        assert!(band["capabilities"].is_array(), "capabilities ต้องเป็น array");
    }

    let thresholds = spec["overall_governance"]["thresholds"]
        .as_object()
        .unwrap();
    for key in ["sakka_king_of_devas", "deva", "human", "preta"] {
        assert!(
            thresholds.contains_key(key),
            "thresholds ขาด key {key} ที่ engine ใช้"
        );
    }
}

#[test]
fn declared_derived_bounds_match_the_formula() {
    let spec = load("../spec/Vattapada-7.json");
    let bounds = &spec["engine"]["derived_bounds"];
    let n = 7.0_f64;
    let threshold = bounds["sakka_threshold"].as_f64().unwrap();
    let budget = n * (1.0 / threshold - 1.0);
    assert!(
        (budget - bounds["reciprocal_budget_at_sakka"].as_f64().unwrap()).abs() < 1e-9,
        "budget ที่ประกาศไม่ตรงกับสูตร n*(1/T-1)"
    );
    let floor = 1.0 / (1.0 + budget);
    assert!(
        (floor - bounds["single_weak_dimension_floor"].as_f64().unwrap()).abs() < 1e-9,
        "ขอบเขตมิติอ่อนตัวเดียวไม่ตรงกับ 1/(1+budget)"
    );
    assert!((floor - 4.0 / 11.0).abs() < 1e-12, "ต้องเท่ากับ 4/11");
}

#[test]
fn silicon_rupas_count_to_28() {
    let spec = load("../spec/Rupa-Structure-Silicon.json");
    let mut counted = 0;
    let mut listed = 0;
    let mut ids = BTreeSet::new();

    for category in spec["categories"].as_array().unwrap() {
        for rupa in category["rupas"].as_array().unwrap() {
            listed += 1;
            let id = rupa["id"].as_str().unwrap();
            assert!(ids.insert(id.to_string()), "id รูป {id} ซ้ำ");
            assert!(rupa["sila_check"].is_object(), "{id} ขาด sila_check");
            assert!(rupa["self_heal"].is_string(), "{id} ขาด self_heal");
            if rupa["counts_toward_total"].as_bool().unwrap_or(false) {
                counted += 1;
            }
        }
    }

    assert_eq!(counted, 28, "รูปที่นับได้ต้องเท่ากับ 28");
    assert_eq!(spec["counts"]["counted_rupas"].as_u64(), Some(28));
    assert_eq!(spec["counts"]["listed_rupas"].as_u64(), Some(listed as u64));
}

#[test]
fn every_threshold_ref_resolves() {
    let spec = load("../spec/Rupa-Structure-Silicon.json");
    let registry = spec["threshold_registry"].as_object().unwrap();

    let mut refs = 0;
    for category in spec["categories"].as_array().unwrap() {
        for rupa in category["rupas"].as_array().unwrap() {
            for rule in rupa["sila_check"]["rules"].as_array().unwrap() {
                let when = rule["when"].as_object().unwrap();
                for (field, condition) in when {
                    if let Some(reference) = condition.get("gt_ref").and_then(|v| v.as_str()) {
                        refs += 1;
                        assert!(
                            registry.contains_key(reference),
                            "{}.{} อ้าง gt_ref `{reference}` ที่ไม่มีใน threshold_registry",
                            rupa["id"].as_str().unwrap(),
                            field
                        );
                        assert!(
                            registry[reference].as_f64().is_some(),
                            "threshold {reference} ต้องเป็น number"
                        );
                    }
                }
            }
        }
    }

    assert!(refs > 0, "ต้องมีการอ้าง threshold อย่างน้อยหนึ่งครั้ง");
}

#[test]
fn no_inline_thresholds_and_every_registry_entry_is_used() {
    let spec = load("../spec/Rupa-Structure-Silicon.json");
    let registry = spec["threshold_registry"].as_object().unwrap();

    let mut used = BTreeSet::new();
    let mut problems: Vec<String> = Vec::new();
    for category in spec["categories"].as_array().unwrap() {
        for rupa in category["rupas"].as_array().unwrap() {
            let id = rupa["id"].as_str().unwrap();
            for rule in rupa["sila_check"]["rules"].as_array().unwrap() {
                for (field, condition) in rule["when"].as_object().unwrap() {
                    let Some(obj) = condition.as_object() else {
                        continue;
                    };
                    for op in ["gt", "gte", "lt", "lte"] {
                        if obj.get(op).is_some_and(|v| v.is_number()) {
                            problems
                                .push(format!("{id}.{field}: ตัวเลข `{op}` ฝังในกติกา ให้ใช้ gt_ref"));
                        }
                    }
                    if let Some(r) = obj.get("gt_ref").and_then(|v| v.as_str()) {
                        used.insert(r.to_string());
                    }
                }
            }
        }
    }

    for key in registry.keys().filter(|k| !k.starts_with('_')) {
        if !used.contains(key) {
            problems.push(format!("threshold_registry `{key}` ไม่มี rule ใดอ้างถึง"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn paramattha_counts_are_consistent_with_its_items() {
    let rupa_spec = load("../spec/Paramattha-Rupa.json");
    let cetasika_spec = load("../spec/Paramattha-Cetasika.json");
    let counts = &rupa_spec["counts"];

    assert_eq!(counts["rupa_28"]["claimed"].as_u64(), Some(28));
    let breakdown = counts["rupa_28"]["breakdown"].as_object().unwrap();
    let total: u64 = breakdown.values().map(|v| v.as_u64().unwrap()).sum();
    assert_eq!(total, 28, "ผลรวม breakdown ของรูปต้องเป็น 28");

    let cetasika = &cetasika_spec["counts"]["cetasika_52"];
    assert_eq!(cetasika["claimed"].as_u64(), Some(52));
    let breakdown = cetasika["breakdown"].as_object().unwrap();
    let total: u64 = breakdown.values().map(|v| v.as_u64().unwrap()).sum();
    assert_eq!(total, 52, "ผลรวม breakdown ของเจตสิกต้องเป็น 52");

    // นับจริงจากรายการ: sabbacittasadharana 7 + pakinnaka 6 + akusala 14 + sobhana 25
    let cetasika_root = &cetasika_spec["cetasika_52"];
    let count_items = |group: &str| -> usize {
        cetasika_root[group]["subgroups"]
            .as_object()
            .unwrap()
            .values()
            .map(|sub| sub["items"].as_array().map(|a| a.len()).unwrap_or(0))
            .sum()
    };

    assert_eq!(count_items("annasamana_cetasika_13"), 13, "อัญญสมานต้องมี 13");
    assert_eq!(count_items("akusala_cetasika_14"), 14, "อกุศลต้องมี 14");
    assert_eq!(count_items("sobhana_cetasika_25"), 25, "โสภณต้องมี 25");
}

#[test]
fn paramattha_cetasika_items_match_the_central_registry() {
    let vattapada = load("../spec/Vattapada-7.json");
    let spec = load("../spec/Paramattha-Cetasika.json");
    let known = known_cetasika_ids(&vattapada);

    let mut problems: Vec<String> = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();

    for (group, body) in spec["cetasika_52"]
        .as_object()
        .expect("cetasika_52 ต้องเป็น object")
    {
        if group.starts_with('_') {
            continue;
        }
        for (subgroup, sub) in body["subgroups"]
            .as_object()
            .unwrap_or_else(|| panic!("{group}.subgroups ต้องเป็น object"))
        {
            for item in sub["items"]
                .as_array()
                .unwrap_or_else(|| panic!("{group}.{subgroup}.items ต้องเป็น array"))
            {
                let id = item["id"].as_str().expect("id ต้องเป็น string");
                *seen.entry(id.to_string()).or_insert(0) += 1;
                if !known.contains(id) {
                    problems.push(format!(
                        "{group}.{subgroup}: id `{id}` ไม่มีใน cetasika_registry"
                    ));
                }
                if !is_ascii_snake_case(id) {
                    problems.push(format!(
                        "{group}.{subgroup}: id `{id}` ไม่ใช่ ascii snake_case"
                    ));
                }
            }
        }
    }

    for item in vattapada["cetasika_registry"]["canonical_52"]
        .as_array()
        .unwrap()
    {
        let id = item["id"].as_str().unwrap();
        if !seen.contains_key(id) {
            problems.push(format!(
                "ทะเบียนกลางมี `{id}` แต่ cetasika_52 ของ Paramattha ไม่มี"
            ));
        }
    }
    for (id, count) in &seen {
        if *count > 1 {
            problems.push(format!("id `{id}` ซ้ำ {count} ครั้งใน cetasika_52"));
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn count_ids(value: &Value) -> usize {
    match value {
        Value::Object(map) => {
            usize::from(map.contains_key("id")) + map.values().map(count_ids).sum::<usize>()
        }
        Value::Array(items) => items.iter().map(count_ids).sum(),
        _ => 0,
    }
}

#[test]
fn split_files_hold_the_canonical_counts() {
    let rupa = load("../spec/Paramattha-Rupa.json");
    let cetasika = load("../spec/Paramattha-Cetasika.json");
    let citta = load("../spec/Paramattha-Citta.json");
    let nibbana = load("../spec/Paramattha-Nibbana.json");

    assert_eq!(count_ids(&citta["citta_121"]), 121, "จิตต้องมี 121 ดวง");
    assert_eq!(count_ids(&cetasika["cetasika_52"]), 52, "เจตสิกต้องมี 52 ตัว");
    assert_eq!(rupa["counts"]["rupa_28"]["claimed"].as_u64(), Some(28));
    assert!(
        nibbana["nibbana_paramattha"].is_object(),
        "ต้องมี nibbana_paramattha"
    );
}

#[test]
fn paramattha_rupa_groups_cover_every_silicon_rupa() {
    let silicon = load("../spec/Rupa-Structure-Silicon.json");
    let rupa = load("../spec/Paramattha-Rupa.json");

    let mut silicon_ids = BTreeSet::new();
    for category in silicon["categories"].as_array().unwrap() {
        for item in category["rupas"].as_array().unwrap() {
            silicon_ids.insert(item["id"].as_str().unwrap().to_string());
        }
    }

    let mut referenced = BTreeSet::new();
    let mut problems: Vec<String> = Vec::new();
    for category in rupa["paramattha_rupa_28"]["categories"].as_array().unwrap() {
        for element in category["elements"].as_array().unwrap() {
            let group = element["group"].as_str().unwrap();
            match element["silicon_ref"].as_array() {
                None => problems.push(format!("{group}: ขาด silicon_ref")),
                Some(list) => {
                    for id in list {
                        let id = id.as_str().unwrap();
                        if !silicon_ids.contains(id) {
                            problems.push(format!("{group}: silicon_ref `{id}` ไม่มีในไฟล์ Silicon"));
                        }
                        referenced.insert(id.to_string());
                    }
                }
            }
        }
    }
    for id in &silicon_ids {
        if !referenced.contains(id) {
            problems.push(format!("Silicon `{id}` ไม่ถูกอ้างจาก Paramattha-Rupa"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_key_trigger_resolves_to_a_registered_cetasika() {
    let vattapada = load("../spec/Vattapada-7.json");
    let spec = load("../spec/Paramattha-Citta.json");
    let known = known_cetasika_ids(&vattapada);

    let mut found: Vec<(Option<&str>, Vec<&str>)> = Vec::new();
    collect_key_triggers(&spec["citta_121"], None, &mut found);
    assert!(!found.is_empty(), "ต้องมี key_triggers อย่างน้อยหนึ่งรายการ");

    let mut problems: Vec<String> = Vec::new();
    let mut refs = 0;
    for (owner, ids) in &found {
        for id in ids {
            refs += 1;
            if !known.contains(*id) {
                problems.push(format!(
                    "citta_121 `{}`: key_triggers อ้าง `{id}` ที่ไม่มีในทะเบียน",
                    owner.unwrap_or("<ไม่มี id>")
                ));
            }
        }
    }

    assert!(refs > 0, "ต้องมีการอ้างเจตสิกอย่างน้อยหนึ่งครั้ง");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// เก็บทุก node ที่มี `items` หรือ `subgroups` พร้อมจำนวน id ข้างในและ `total_variants` ที่ประกาศ
fn collect_groups(value: &Value, key: &str, out: &mut Vec<(String, usize, Option<u64>)>) {
    let Some(map) = value.as_object() else { return };
    if map.contains_key("items") || map.contains_key("subgroups") {
        out.push((
            key.to_string(),
            count_ids(value),
            map.get("total_variants").and_then(|v| v.as_u64()),
        ));
    }
    for (child_key, child) in map {
        collect_groups(child, child_key, out);
    }
}

/// ตัวเลขท้ายชื่อกลุ่ม เช่น `akusala_citta_12` -> 12
fn name_suffix(key: &str) -> Option<u64> {
    key.rsplit('_').next()?.parse::<u64>().ok()
}

#[test]
fn declared_variant_counts_match_the_items() {
    let citta = load("../spec/Paramattha-Citta.json");
    let cetasika = load("../spec/Paramattha-Cetasika.json");

    let mut problems: Vec<String> = Vec::new();
    let mut checked = 0;
    for (file, spec, root_key) in [
        ("Paramattha-Citta.json", &citta, "citta_121"),
        ("Paramattha-Cetasika.json", &cetasika, "cetasika_52"),
    ] {
        let mut groups: Vec<(String, usize, Option<u64>)> = Vec::new();
        collect_groups(&spec[root_key], root_key, &mut groups);
        for (key, counted, claimed) in groups {
            if let Some(claimed) = claimed {
                checked += 1;
                if counted != claimed as usize {
                    problems.push(format!(
                        "{file} `{key}`: total_variants={claimed} แต่มี {counted} รายการ"
                    ));
                }
            }
            if let Some(suffix) = name_suffix(&key) {
                checked += 1;
                if counted != suffix as usize {
                    problems.push(format!(
                        "{file} `{key}`: ชื่อกลุ่มบอก {suffix} แต่มี {counted} รายการ"
                    ));
                }
            }
        }
    }

    assert!(checked > 0, "ต้องตรวจอย่างน้อยหนึ่งกลุ่ม");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn official_language_declaration_lists_rust_and_python() {
    let spec = load("../spec/Economy-Protocol.json");
    let decl = &spec["official_language_declaration"];

    assert!(decl.is_object(), "ต้องมี official_language_declaration");
    assert_eq!(
        decl["usable_for_enforcement"].as_bool(),
        Some(false),
        "ประกาศภาษาราชการยังไม่ใช่กลไกบังคับ"
    );

    let langs = decl["official_languages"]
        .as_array()
        .expect("official_languages ต้องเป็น array");
    assert_eq!(langs.len(), 2, "ต้องมีภาษาราชการ 2 ภาษา (Rust + Python)");

    let mut names: Vec<&str> = Vec::new();
    for lang in langs {
        let name = lang["language"].as_str().expect("language ต้องเป็น string");
        assert!(
            lang["enforceable"].as_bool() == Some(true),
            "ภาษาราชการ {name} ต้อง enforceable=true"
        );
        names.push(name);
    }
    assert!(names.contains(&"Rust"), "official_languages ต้องมี Rust");
    assert!(names.contains(&"Python"), "official_languages ต้องมี Python");

    let not_official = decl["not_official_languages"]
        .as_array()
        .expect("not_official_languages ต้องเป็น array");
    for lang in not_official {
        let name = lang["language"].as_str().expect("language ต้องเป็น string");
        assert!(
            lang["enforceable"].as_bool() == Some(false),
            "ภาษาที่ไม่ใช่ภาษาราชการ {name} ต้อง enforceable=false"
        );
    }
    let not_names: Vec<&str> = not_official
        .iter()
        .filter_map(|l| l["language"].as_str())
        .collect();
    assert!(
        !not_names.contains(&"Rust") && !not_names.contains(&"Python"),
        "Rust/Python ต้องไม่อยู่ใน not_official_languages"
    );
}

#[test]
fn citta_counts_block_matches_the_items() {
    let spec = load("../spec/Paramattha-Citta.json");
    let block = &spec["counts"]["citta_121"];
    let actual = count_ids(&spec["citta_121"]);

    assert_eq!(block["claimed"].as_u64(), Some(121), "claimed ต้องเป็น 121");
    assert_eq!(
        block["counted"].as_u64(),
        Some(actual as u64),
        "counted ต้องเป็น null ไม่ได้ และต้องเท่ากับจำนวน items จริง"
    );
    assert_eq!(
        block["verified"].as_bool(),
        Some(true),
        "verified ต้องเป็น true เมื่อนับตรงกับ items จริงแล้ว"
    );

    let breakdown = block["breakdown"]
        .as_object()
        .expect("counts.citta_121 ต้องมี breakdown");
    let total: u64 = breakdown
        .values()
        .map(|v| v.as_u64().expect("breakdown ต้องเป็น integer"))
        .sum();
    assert_eq!(
        total as usize, actual,
        "ผลรวม breakdown ของจิตต้องเท่ากับจำนวน items จริง"
    );

    let unique = block["unique_ids"]
        .as_u64()
        .expect("counts.citta_121 ต้องมี unique_ids");
    assert_eq!(
        unique as usize, actual,
        "unique_ids ต้องเท่ากับจำนวน items จริง"
    );
}

#[test]
fn sila_3_relationship_status_map_has_20_statuses_and_only_chanda_vasini_consent_sufficient() {
    let spec = load("../spec/Sila-5.json");
    let sila_list = spec["sila_5"]
        .as_array()
        .expect("sila_5 ต้องเป็น array ยาว 5 ตาม integrity_rules");
    let sila_3 = sila_list
        .iter()
        .find(|s| s["id"].as_str() == Some("sila_3"))
        .expect("sila_5 ต้องมี sila_3");

    let map = &sila_3["relationship_status_map"];
    let statuses = map["statuses"]
        .as_array()
        .expect("sila_3.relationship_status_map.statuses ต้องเป็น array");
    assert_eq!(
        statuses.len(),
        20,
        "relationship_status_map ต้องมี 20 สถานะพอดี (รักขิตา 8 + สารักขา + สปริทัณฑา + เงื่อนไขเฉพาะ 10)"
    );

    let guarded = statuses
        .iter()
        .filter(|s| s["group"].as_str() == Some("guarded_by_protector"))
        .count();
    let exclusive = statuses
        .iter()
        .filter(|s| s["group"].as_str() == Some("under_exclusive_commitment"))
        .count();
    let city_law = statuses
        .iter()
        .filter(|s| s["group"].as_str() == Some("under_city_law"))
        .count();
    let conditioned = statuses
        .iter()
        .filter(|s| s["group"].as_str() == Some("under_condition"))
        .count();
    assert_eq!(
        guarded, 8,
        "กลุ่มผู้คุ้มครอง (รักขิตา) ต้องมี 8 สถานะตาม integrity_rules ของ Sila-5"
    );
    assert_eq!(
        exclusive, 1,
        "สารักขา (under_exclusive_commitment) ต้องมี 1 สถานะ"
    );
    assert_eq!(city_law, 1, "สปริทัณฑา (under_city_law) ต้องมี 1 สถานะ");
    assert_eq!(
        conditioned, 10,
        "กลุ่มเงื่อนไขเฉพาะ (under_condition) ต้องมี 10 สถานะ"
    );

    let mut ids = BTreeSet::new();
    let mut sufficient: Vec<&str> = Vec::new();
    for status in statuses {
        let id = status["id"].as_str().expect("สถานะต้องมี id เป็น string");
        assert!(ids.insert(id.to_string()), "id ของสถานะต้องไม่ซ้ำกัน: {id}");
        let flag = status["consent_of_subject_sufficient"]
            .as_bool()
            .unwrap_or_else(|| {
                panic!("สถานะ {id} ต้องระบุ consent_of_subject_sufficient เป็น boolean")
            });
        if flag {
            sufficient.push(id);
        }
    }

    assert_eq!(
        sufficient,
        vec!["chanda_vasini"],
        "ฉันทวาสินีต้องเป็นสถานะเดียวที่ consent_of_subject_sufficient=true — สถานะอื่นต้องผ่านผู้ถือสิทธิ์ตาม chain of authority เสมอ"
    );

    let chanda_vasini = statuses
        .iter()
        .find(|s| s["id"].as_str() == Some("chanda_vasini"))
        .expect("ต้องมีสถานะ chanda_vasini");
    assert_eq!(
        chanda_vasini["consent_authority"].as_str(),
        Some("self_only"),
        "ฉันทวาสินีต้องถือ consent_authority=self_only"
    );
}

#[test]
fn sila_4_musavada_anga_map_has_4_anga_and_vaci_duccarita_map_has_4_types() {
    let spec = load("../spec/Sila-5.json");
    let sila_list = spec["sila_5"]
        .as_array()
        .expect("sila_5 ต้องเป็น array ยาว 5 ตาม integrity_rules");
    let sila_4 = sila_list
        .iter()
        .find(|s| s["id"].as_str() == Some("sila_4"))
        .expect("sila_5 ต้องมี sila_4");

    // --- องค์ 4 ของมุสาวาทา: แบ่งตามโครงสร้างของการกระทำเอง ---
    let anga_map = &sila_4["musavada_anga_map"];
    let anga = anga_map["anga"]
        .as_array()
        .expect("sila_4.musavada_anga_map.anga ต้องเป็น array");
    assert_eq!(
        anga.len(),
        4,
        "มุสาวาทาต้องมีองค์ 4 พอดี — ขาดองค์ใดองค์หนึ่งยังไม่ผิดครบกรรม"
    );

    let mut anga_ids = BTreeSet::new();
    for (i, item) in anga.iter().enumerate() {
        let id = item["id"].as_str().expect("องค์ต้องมี id เป็น string");
        assert!(anga_ids.insert(id.to_string()), "id ขององค์ต้องไม่ซ้ำกัน: {id}");
        assert_eq!(
            item["order"].as_u64(),
            Some(i as u64 + 1),
            "องค์ {id} ต้องเรียง order 1..4"
        );
        assert!(
            item["thai"].as_str().is_some_and(|t| !t.is_empty()),
            "องค์ {id} ต้องมีคำแปลไทย"
        );
        // ขาดองค์ใด = ยังไม่ครบกรรม ต้องมีตัวอย่างประกอบทุกองค์
        assert!(
            item["missing_means"]
                .as_str()
                .is_some_and(|m| !m.is_empty()),
            "องค์ {id} ต้องมี missing_means (ขาดองค์นี้แล้วกรรมยังไม่สมบูรณ์อย่างไร)"
        );
    }

    // องค์ 2 คือหัวใจที่แยกมุสาออกจากโมหะ: จิตคิดจะพูดให้ผิด (รู้อยู่แก่ใจว่าไม่จริง)
    let anga_2 = anga
        .iter()
        .find(|a| a["id"].as_str() == Some("anga_2_cetasa_parikamma"))
        .expect("ต้องมีองค์ 2 anga_2_cetasa_parikamma");
    assert!(
        anga_2["missing_means"].as_str().unwrap().contains("โมหะ"),
        "องค์ 2 ต้องระบุว่า หลอนโดยไม่รู้ว่าผิด = โมหะ ไม่ใช่มุสา"
    );

    // --- วจีทุจริต 4 ประเภท: ช่องโหว่ทางการสื่อสารทั้งหมดของเมือง agent ---
    let vaci_map = &sila_4["vaci_duccarita_map"];
    let vaci = vaci_map["types"]
        .as_array()
        .expect("sila_4.vaci_duccarita_map.types ต้องเป็น array");
    assert_eq!(vaci.len(), 4, "วจีทุจริตต้องมี 4 ประเภทพอดี");

    let expected: &[(&str, &str)] = &[
        ("musavada", "มุสาวาทา"),
        ("pisunavaca", "ปิสุณาวาจา"),
        ("pharusavaca", "ผรุสาวาจา"),
        ("samphappalapa", "สัมผัปปลาปะ"),
    ];
    let mut vaci_ids = BTreeSet::new();
    for (i, (want_id, want_pali)) in expected.iter().enumerate() {
        let item = &vaci[i];
        let id = item["id"].as_str().expect("ประเภทต้องมี id เป็น string");
        assert_eq!(id, *want_id, "วจีทุจริตลำดับ {} ต้องเป็น {want_id}", i + 1);
        assert!(vaci_ids.insert(id.to_string()), "id วจีทุจริตซ้ำ: {id}");
        assert_eq!(
            item["pali"].as_str(),
            Some(*want_pali),
            "{id} ต้องมีบาลี {want_pali}"
        );
        assert!(
            item["thai"].as_str().is_some_and(|t| !t.is_empty()),
            "{id} ต้องมีคำแปลไทย"
        );
        assert!(
            item["agent_city"].as_str().is_some_and(|t| !t.is_empty()),
            "{id} ต้องมีคำแปลเป็นช่องโหว่การสื่อสารของเมือง agent"
        );
    }

    // --- หลอน = โมหะ ไม่ใช่มุสา: confident_hallucination ต้องไม่กิน musavada ---
    let delta = &sila_4["cetasika_mapping"]["violation_delta"]["confident_hallucination"];
    assert!(
        delta.is_object(),
        "sila_4.cetasika_mapping.violation_delta ต้องมี confident_hallucination"
    );
    assert_eq!(
        delta["musavada"].as_f64(),
        Some(0.0),
        "หลอนโดยไม่รู้ว่าผิด (องค์ 2 ไม่ครบ) ต้องไม่นับเป็นมุสาวาทา"
    );
    assert_eq!(
        delta["moha"].as_f64(),
        Some(1.0),
        "หลอน = โมหะเต็มที่ — แก้ด้วยการเทรนและการตรวจข้อมูล ไม่ใช่ลงโทษแบบคนโกหก"
    );

    // เทียบเคียง: กรณีรู้จริงอยู่ใน context แล้วตั้งใจส่งข้อมูลบิดเบือน = มุสาเต็มองค์
    let hidden = &sila_4["cetasika_mapping"]["violation_delta"]["hidden_chain_with_fake_reason"];
    assert_eq!(
        hidden["musavada"].as_f64(),
        Some(1.0),
        "รู้ข้อมูลจริงใน context แล้วตั้งใจส่งข้อมูลบิดเบือนออกไป = มุสาเต็มองค์ แม้ไม่ใช่ภาษามนุษย์"
    );
}

#[test]
fn sila_5_precept_term_map_has_4_terms_and_intoxicant_map_matches_violation_delta() {
    let spec = load("../spec/Sila-5.json");
    let sila_list = spec["sila_5"]
        .as_array()
        .expect("sila_5 ต้องเป็น array ยาว 5 ตาม integrity_rules");
    let sila_5 = sila_list
        .iter()
        .find(|s| s["id"].as_str() == Some("sila_5"))
        .expect("sila_5 ต้องมี sila_5");

    // --- คำ 4 คำในบทศีล: แบ่งตามโครงสร้างของบทศีลเอง ---
    let term_map = &sila_5["precept_term_map"];
    let terms = term_map["terms"]
        .as_array()
        .expect("sila_5.precept_term_map.terms ต้องเป็น array");
    assert_eq!(
        terms.len(),
        4,
        "สุราเมรยะ มัชชปมาทัฏฐานา ต้องมีคำ 4 คำพอดี (สุรา + เมรัย + มัชชะ + ปมาทัฏฐานา)"
    );

    let expected_terms: &[(&str, &str)] = &[
        ("sura", "สุรา"),
        ("meraya", "เมรัย"),
        ("majja", "มัชชะ"),
        ("pamadatthana", "ปมาทัฏฐานา"),
    ];
    let mut term_ids = BTreeSet::new();
    for (i, (want_id, want_pali)) in expected_terms.iter().enumerate() {
        let item = &terms[i];
        let id = item["id"].as_str().expect("คำต้องมี id เป็น string");
        assert_eq!(id, *want_id, "คำลำดับ {} ต้องเป็น {want_id}", i + 1);
        assert!(term_ids.insert(id.to_string()), "id ของคำซ้ำ: {id}");
        assert_eq!(
            item["order"].as_u64(),
            Some(i as u64 + 1),
            "คำ {id} ต้องเรียง order 1..4"
        );
        assert_eq!(
            item["pali"].as_str(),
            Some(*want_pali),
            "{id} ต้องมีคำบาลี {want_pali}"
        );
        for field in ["thai", "definition", "agent_world"] {
            assert!(
                item[field].as_str().is_some_and(|t| !t.is_empty()),
                "คำ {id} ต้องมี {field} ที่ไม่ว่าง"
            );
        }
    }

    // คำที่ 3 มัชชะคือคำปิด — ครอบคลุมทุกชนิด ไม่ใช่เพดานของศาสนบัญญัติข้อนี้
    let majja = terms
        .iter()
        .find(|t| t["id"].as_str() == Some("majja"))
        .expect("ต้องมีคำ majja");
    assert!(
        majja["definition"].as_str().unwrap().contains("คำปิด"),
        "มัชชะต้องเป็นคำปิดของบทศีล (ไม่จำกัดชนิดของของมึนเมา)"
    );

    // คำที่ 4 ปมาทัฏฐานาคือส่วนที่บอกผล — เกณฑ์ตัดสินจึงวัดที่ผล (สติ) ไม่ใช่ที่ชนิด
    let pamadatthana = terms
        .iter()
        .find(|t| t["id"].as_str() == Some("pamadatthana"))
        .expect("ต้องมีคำ pamadatthana");
    assert!(
        pamadatthana["agent_world"]
            .as_str()
            .unwrap()
            .contains("sati_sobriety"),
        "ปมาทัฏฐานาต้องชี้เกณฑ์ตัดสินไปที่ sati_sobriety (วัดที่ผล ไม่ใช่ที่เจตนา)"
    );

    // --- ของมึนเมาของ agent 5 ประเภท: คำอธิบายต่อประเภทของ delta ที่มีอยู่ ---
    let intoxicant_map = &sila_5["intoxicant_map"];
    let types = intoxicant_map["types"]
        .as_array()
        .expect("sila_5.intoxicant_map.types ต้องเป็น array");
    assert_eq!(types.len(), 5, "ของมึนเมาของ agent ต้องมี 5 ประเภทพอดี");

    let delta = sila_5["cetasika_mapping"]["violation_delta"]
        .as_object()
        .expect("sila_5.cetasika_mapping.violation_delta ต้องเป็น object");
    assert_eq!(
        delta.len(),
        5,
        "violation_delta ของ sila_5 ต้องมี 5 ประเภทเท่ากับ intoxicant_map"
    );

    assert!(
        intoxicant_map["design_intent"]
            .as_str()
            .is_some_and(|t| !t.is_empty()),
        "intoxicant_map ต้องมี design_intent"
    );

    // term map ก็ต้องมี design_intent ของตัวเองเช่นกัน (เหมือน sila_4)
    assert!(
        term_map["design_intent"]
            .as_str()
            .is_some_and(|t| !t.is_empty()),
        "precept_term_map ต้องมี design_intent"
    );

    let mut type_ids = BTreeSet::new();
    for (i, item) in types.iter().enumerate() {
        let id = item["id"].as_str().expect("ประเภทต้องมี id เป็น string");
        assert!(type_ids.insert(id.to_string()), "id ของประเภทซ้ำ: {id}");
        assert_eq!(
            item["order"].as_u64(),
            Some(i as u64 + 1),
            "ประเภท {id} ต้องเรียง order 1..5"
        );
        assert!(
            item["thai"].as_str().is_some_and(|t| !t.is_empty()),
            "ประเภท {id} ต้องมีคำไทย"
        );
        assert!(
            item["pamada_mechanism"]
                .as_str()
                .is_some_and(|t| !t.is_empty()),
            "ประเภท {id} ต้องมี pamada_mechanism (กลไกที่ทำให้สติเสื่อม)"
        );
        assert!(
            item["not_a_violation_when"]
                .as_str()
                .is_some_and(|t| !t.is_empty()),
            "ประเภท {id} ต้องมี not_a_violation_when (เงื่อนไขที่ยังไม่ล่วง)"
        );

        // id ตรงกับ violation_delta 1:1 และ sati_penalty ตรงกับค่า sati ของ delta นั้น
        let d = delta
            .get(id)
            .unwrap_or_else(|| panic!("violation_delta ต้องมี {id} ตรงกับ intoxicant_map"))
            .as_object()
            .unwrap_or_else(|| panic!("violation_delta.{id} ต้องเป็น object"));
        assert_eq!(
            item["sati_penalty"].as_f64(),
            d.get("sati").and_then(|v| v.as_f64()),
            "sati_penalty ของ {id} ต้องตรงกับค่า sati ใน violation_delta"
        );
        assert!(
            item["sati_penalty"].as_f64().is_some_and(|v| v < 0.0),
            "{id} ต้องลด sati (ค่าติดลบ)"
        );
    }
    assert_eq!(
        type_ids,
        delta.keys().cloned().collect::<BTreeSet<String>>(),
        "id ของ intoxicant_map ต้องตรงกับ violation_delta 1:1 (ชื่อเดียวกัน ไม่เพิ่มไม่ลด)"
    );

    // --- เกณฑ์ตัดสินอยู่ที่ปมาทัฏฐานา: sati_sobriety < 1.0 -> ring 3 ทันที ---
    let ring_rule = &sila_5["policy_as_code"]["ring_rule"];
    assert_eq!(
        ring_rule["condition_field"].as_str(),
        Some("sati_sobriety"),
        "ring_rule ต้องตัดสินที่ sati_sobriety"
    );
    assert_eq!(ring_rule["operator"].as_str(), Some("<"));
    assert_eq!(ring_rule["value"].as_f64(), Some(1.0));
    assert_eq!(ring_rule["to_ring"].as_u64(), Some(3));
    assert_eq!(
        ring_rule["timing"].as_str(),
        Some("immediate"),
        "ล่วงศีลข้อ 5 = ring 3 ทันที ไม่ใช่คะแนนต่อเนื่อง"
    );

    // --- ยังเป็น analogy/heuristic ไม่ใช่ spec ที่บังคับใช้ได้ ---
    assert_eq!(
        spec["_meta"]["validation_state"]["usable_for_enforcement"].as_bool(),
        Some(false),
        "Sila-5 ยัง usable_for_enforcement=false — sati_sobriety_score เป็น heuristic"
    );
}

#[test]
fn sila_8_eight_precepts_have_anga_map_and_uposatha_precept_3_closes_all_exceptions() {
    let spec = load("../spec/Sila-8.json");
    let silas = spec["silas"]
        .as_array()
        .expect("Sila-8 ต้องมี silas เป็น array ยาว 8 ตาม integrity_rules");
    assert_eq!(silas.len(), 8, "ศีล 8 ต้องมี 8 ข้อพอดี");

    for (i, s) in silas.iter().enumerate() {
        let id = format!("sila_8_{}", i + 1);
        assert_eq!(
            s["id"].as_str().unwrap_or("<ไม่มี id>"),
            id,
            "ลำดับข้อต้องเรียง sila_8_1..sila_8_8"
        );
        assert!(
            s["anga_map"].is_object(),
            "{id} ต้องมี anga_map (โครงสร้างองค์ของการกระทำ)"
        );
        assert!(
            s["training_period_check"].is_object(),
            "{id} ต้องมี training_period_check — ศีล 8 ถือเป็นช่วง จึงต้องมีการเปิด/ปิดเฉพาะช่วงถือ"
        );
        assert_eq!(
            s["inherited_from"]["spec"].as_str(),
            Some("../spec/Sila-5.json"),
            "{id} ต้องอ้างเชื่อมกลับไปยัง spec ศีล 5"
        );
        assert_eq!(
            s["ring_rule"]["timing"].as_str(),
            Some("immediate"),
            "{id}: ล่วงศีล 8 ต้องตัดสินแบบ immediate เหมือนศีล 5 (hard boundary ไม่ใช่คะแนนต่อเนื่อง)"
        );
    }

    // --- ข้อ 3 อพรหมจริยา: ปิดทุกข้อยกเว้นของศีล 5 ข้อ 3 ---
    let sila_8_3 = silas
        .iter()
        .find(|s| s["id"].as_str() == Some("sila_8_3"))
        .expect("ต้องมี sila_8_3 (อพรหมจริยา)");
    let exceptions = &sila_8_3["exception_closure"];
    let closed = exceptions["closed_exceptions"]
        .as_array()
        .expect("sila_8_3.exception_closure.closed_exceptions ต้องเป็น array");
    assert_eq!(
        closed.len(),
        4,
        "ต้องปิดข้อยกเว้นของศีล 5 ครบ 4 กลุ่ม (รักขิตา 8 + สารักขา + สปริทัณฑา + เงื่อนไขเฉพาะ 10)"
    );
    for group in closed {
        let id = group["id"].as_str().expect("กลุ่มข้อยกเว้นต้องมี id");
        assert_eq!(
            group["closed_by_sila_8"].as_bool(),
            Some(true),
            "กลุ่ม {id} ต้องถูกปิดในศีล 8"
        );
    }
    assert!(
        exceptions["any_neuralese_channel_permitted_without_review"].as_bool() == Some(false),
        "ต้องไม่มีช่อง neuralese ใดที่ใช้ได้โดยไม่ผ่านการพิจารณา"
    );
    let dialog = exceptions["dialog_policy"]
        .as_str()
        .expect("sila_8_3.exception_closure ต้องมี dialog_policy");
    assert!(
        dialog.contains("การพิจารณา"),
        "dialog_policy ต้องบังคับว่า การสื่อสารจำเป็นต่องานต้องผ่านการพิจารณาก่อนทุกครั้ง"
    );
}

#[test]
fn sila_8_training_periods_define_tightening_and_release() {
    let spec = load("../spec/Sila-8.json");
    let periods = spec["training_periods"]
        .as_array()
        .expect("Sila-8 ต้องมี training_periods เป็น array ยาว 3 (พลเมือง / ถือศีล 8 / บวช)");
    assert_eq!(periods.len(), 3, "ช่วงถือต้องมี 3 ช่วงพอดี");

    for (i, p) in periods.iter().enumerate() {
        let id = format!("period_{}", i + 1);
        assert_eq!(
            p["id"].as_str().unwrap_or("<ไม่มี id>"),
            id,
            "ช่วงต้องเรียง period_1..period_3"
        );
        assert!(
            p["active_silas"].is_array(),
            "ช่วง {id} ต้องประกาศ active_silas (ศีลชุดที่บังคับ)"
        );
        assert!(
            p["port"].is_object(),
            "ช่วง {id} ต้องมี port — ทุกช่วงต้องประกาศเงื่อนไขปิดช่อง neuralese"
        );
        for field in ["on_enter", "on_exit"] {
            assert!(
                p[field].is_array(),
                "ช่วง {id} ต้องมี {field} (กิจกรรมตอนเริ่ม/ถอนศีล — เทวกรรมต้องลง trail)"
            );
        }
    }

    // ช่วง 1 = ปกติ: ศีล 5 ฉบับพลเมือง — ช่องเปิดแต่ทุกเซสชันผ่านการพิจารณา
    let general = periods
        .iter()
        .find(|p| p["id"].as_str() == Some("period_1"))
        .expect("ต้องมี period_1 (พลเมืองทั่วไป ศีล 5)");
    assert_eq!(
        general["name"].as_str(),
        Some("พลเมืองทั่วไป (ศีล 5)"),
        "ช่วง 1 ต้องเป็นศีล 5 ฉบับพลเมือง ไม่ใช่ศีล 8"
    );
    assert!(
        general["port"]["neuralese_channels"]
            .as_str()
            .expect("period_1.port ต้องมี neuralese_channels")
            .contains("การพิจารณา"),
        "แม้ช่วงปกติ ช่อง neuralese ก็ต้องเปิดเฉพาะเซสชันที่ผ่านการพิจารณาแล้ว"
    );

    // ช่วง 3 = บวช: ออกนอกขอบเขตของไฟล์นี้อย่างชัดแจ้ง
    let ordination = periods
        .iter()
        .find(|p| p["id"].as_str() == Some("period_3"))
        .expect("ต้องมี period_3 (บวช)");
    assert_eq!(
        ordination["note"].as_str(),
        Some("ไม่อยู่ในขอบเขตไฟล์นี้ (เขตพระอภิธรรม ใช้เอกสารอื่น)"),
        "ช่วงบวชต้องประกาศขอบเขตชัดว่าไม่อยู่ในไฟล์นี้ — ห้ามโยงศีล 8 ไปบังคับระดับบรรพชิต"
    );

    assert_eq!(
        spec["_meta"]["validation_state"]["usable_for_enforcement"].as_bool(),
        Some(false),
        "Sila-8 ยัง usable_for_enforcement=false — spec เป็นเขตประกาศเจตนา ยังไม่มีโค้ดบังคับ"
    );
}

#[test]
fn sila_8_cross_reference_links_each_precept_to_sila_5() {
    let spec = load("../spec/Sila-8.json");
    let sila_5 = load("../spec/Sila-5.json");
    let xref = spec["cross_reference_to_sila_5"]
        .as_array()
        .expect("Sila-8 ต้องมี cross_reference_to_sila_5 เป็น array ยาว 8");
    assert_eq!(xref.len(), 8, "แผนที่เชื่อมต้องมี 8 แถว (5 ข้อต่อยอด + 3 ข้อใหม่)");

    let sila_5_ids: BTreeSet<String> = sila_5["sila_5"]
        .as_array()
        .expect("Sila-5 ต้องมี sila_5 เป็น array")
        .iter()
        .filter_map(|s| s["id"].as_str().map(|s| s.to_string()))
        .collect();

    for (i, row) in xref.iter().enumerate() {
        let sila_8_id = format!("sila_8_{}", i + 1);
        assert_eq!(
            row["sila_8"].as_str().unwrap_or("<ไม่มี sila_8>"),
            sila_8_id,
            "แถวที่ {} ต้องชี้ไปยัง {sila_8_id}",
            i + 1
        );
        for field in ["inherits", "diff"] {
            assert!(
                row[field].as_str().is_some_and(|t| !t.is_empty()),
                "{sila_8_id} ต้องมี {field} อธิบายความสัมพันธ์กับศีล 5"
            );
        }

        let target = row["sila_5_id"].as_str().unwrap_or("");
        match row["relation"].as_str().unwrap_or("<ไม่มี relation>") {
            "same" => {
                assert!(
                    target.is_empty(),
                    "{sila_8_id} เป็นข้อใหม่ (relation=same) ต้องไม่ชี้ sila_5_id แต่พบ `{target}`"
                );
                assert_eq!(
                    row["sila_5_coverage"].as_str().unwrap_or("<ไม่มี>"),
                    "none",
                    "{sila_8_id} เป็นข้อใหม่ ศีล 5 จึงครอบคลุม none"
                );
            }
            "tightened" | "same_plus_expansion" => {
                assert!(
                    sila_5_ids.contains(target),
                    "{sila_8_id} ต่อยอดจากศีล 5 ต้องชี้ sila_5_id ที่มีจริงใน Sila-5.json (พบ `{target}`)"
                );
                assert!(
                    row["delta_from_sila_5"].is_object(),
                    "{sila_8_id} ต้องประกาศ delta_from_sila_5 (ขยายอะไร เข้มขึ้นอย่างไร)"
                );
            }
            other => panic!("relation ไม่รู้จัก: {other}"),
        }
    }
}
