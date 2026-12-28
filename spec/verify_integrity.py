#!/usr/bin/env python3
"""verify_integrity.py — ตรวจ integrity ของชุด spec/ ตามที่ Paramattha-Index.json ประกาศไว้เอง

ทำอะไร:
  อ่าน spec/Paramattha-Index.json แล้วไล่ตรวจ "ทุกคำประกาศ" ในดัชนีเทียบกับไฟล์จริง
  ถ้าดัชนีโกหก (path ไม่มี, root_key ไม่มี, count ไม่ตรง, id ไม่ตรงข้ามไฟล์) จะ FAIL

หลัก: observe-only — อ่านและรายงานเท่านั้น ไม่แก้ไฟล์ใด ๆ
Exit code: 0 = ผ่านทุกข้อ, 1 = มีข้อที่ไม่ผ่าน

วิธีรัน (จาก workspace root):
    python spec/verify_integrity.py
    python spec/verify_integrity.py --json report.json
"""

from __future__ import annotations

import argparse
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)

# console ของ Windows (cp874) พิมพ์ข้อความไทยในรายงานไม่ได้ — บังคับ stdout เป็น utf-8 เสมอ
if sys.stdout.encoding and sys.stdout.encoding.lower().replace("-", "") != "utf8":
    try:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
        sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, OSError):
        pass

class Report:
    def __init__(self) -> None:
        self.checks: list[dict] = []

    def add(self, rule: str, ok: bool, detail: str) -> None:
        self.checks.append({"rule": rule, "ok": ok, "detail": detail})

    @property
    def failed(self) -> list[dict]:
        return [c for c in self.checks if not c["ok"]]


def load(rel_path: str):
    """โหลด JSON จาก path ที่ขึ้นต้นด้วย spec/ (relative ต่อ workspace root)"""
    full = os.path.join(ROOT, rel_path.replace("/", os.sep))
    with open(full, encoding="utf-8") as fh:
        return json.load(fh)


def dig(obj, dot_path: str):
    """เดินตาม dot-path เช่น 'counts.rupa_28.counted'"""
    cur = obj
    for part in dot_path.split("."):
        if isinstance(cur, dict) and part in cur:
            cur = cur[part]
        else:
            return None
    return cur


def count_nested_items(node) -> int:
    """นับ items ที่อยู่ลึกในโครงสร้าง cetasika_52:
    cetasika_52 -> {group} -> subgroups -> {subgroup} -> items[]
    """
    total = 0
    for group in node.values():
        for sg in group.get("subgroups", {}).values():
            total += len(sg.get("items", []))
    return total


def count_citta_variants(node) -> int:
    """นับ total_variants ของทุกหมวดจิต = 121"""
    return sum(
        v.get("total_variants", 0) for v in node.values() if isinstance(v, dict)
    )


def collect_cetasika_ids(node) -> list[str]:
    ids = []
    for group in node.values():
        for sg in group.get("subgroups", {}).values():
            for item in sg.get("items", []):
                ids.append(item["id"])
    return ids


def collect_cetasika_group_map(node) -> dict[str, str]:
    """map id -> ชื่อกลุ่มย่อย (subgroup key) เพื่อเทียบกับ registry.group"""
    out = {}
    for gkey, group in node.items():
        for skey, sg in group.get("subgroups", {}).items():
            for item in sg.get("items", []):
                out[item["id"]] = (gkey, skey)
    return out


# subgroup key -> registry group name ที่ Vattapada-7 ใช้
SUBGROUP_TO_REGISTRY_GROUP = {
    "sabbacittasadhana_cetasika_7": "sabbacittasadharana",
    "pakinnaka_cetasika_6": "pakinnaka",
    "moha_catukka_4": "akusala",
    "thina_middha_2": "akusala",
    "lobha_tika_3": "akusala",
    "dosa_catukka_4": "akusala",
    "vicikiccha_cetasika_1": "akusala",
    "sobhana_sadhana_19": "sobhana_sadhana",
    "virati_cetasika_3": "virati",
    "appamanna_cetasika_2": "appamanna",
    "panna_cetasika_1": "panna",
}


def main() -> int:
    ap = argparse.ArgumentParser(description="ตรวจ integrity ของ spec/ ตาม Paramattha-Index.json")
    ap.add_argument("--json", metavar="FILE", help="เขียนผลเป็น JSON ลงไฟล์นี้")
    args = ap.parse_args()

    rep = Report()
    index = load("spec/Paramattha-Index.json")
    files = index["files"]

    # --- rule 1: ทุก path ต้องมีไฟล์จริง -----------------------------------
    missing = []
    loaded = {}
    for key, meta in files.items():
        full = os.path.join(ROOT, meta["path"].replace("/", os.sep))
        if not os.path.isfile(full):
            missing.append(meta["path"])
            continue
        loaded[key] = load(meta["path"])
    rep.add(
        "rule1: ทุก path ในดัชนีต้องมีไฟล์จริง",
        not missing,
        f"ตรวจ {len(files)} path — ไม่พบ: {missing}" if missing else f"พบครบทั้ง {len(files)} ไฟล์",
    )

    # --- rule 2: ทุก root_key ต้องมีอยู่จริงในไฟล์ --------------------------
    bad_root = []
    for key, meta in files.items():
        if key not in loaded:
            continue
        ok = meta["root_key"] in loaded[key]
        if not ok:
            bad_root.append(f"{key}:{meta['root_key']}")
    rep.add(
        "rule2: ทุก root_key ต้องมีอยู่จริงในไฟล์",
        not bad_root,
        f"ไม่พบ root_key: {bad_root}" if bad_root else f"root_key ครบทั้ง {len(loaded)} ไฟล์",
    )

    # --- rule 3: expected_count ต้องตรงกับความจริง -------------------------
    # ตัวนับพิเศษสำหรับ root ที่เป็นกลุ่มซ้อน (ตาม counts_note ของดัชนี)
    special_counters = {
        "cetasika": count_nested_items,
        "citta": count_citta_variants,
    }
    count_bad = []
    count_info = []
    for key, meta in files.items():
        if key not in loaded:
            continue
        expected = meta.get("expected_count")
        if expected is None:
            count_info.append(f"{key}: ไม่มีตัวนับ (ข้าม)")
            continue
        root = loaded[key][meta["root_key"]]
        if key in special_counters:
            actual = special_counters[key](root)
        elif isinstance(root, dict):
            if meta.get("root_shape", "").startswith("object") and meta.get("root_shape", "").find(
                "{domain"
            ) >= 0:
                # rupa: root เป็น object ห่อ categories -> ใช้ counts_path แทน
                cp = meta.get("counts_path")
                actual = dig(loaded[key], cp) if cp else None
            else:
                actual = len(root)
        elif isinstance(root, list):
            actual = len(root)
        else:
            actual = None
        ok = actual == expected
        count_info.append(f"{key}: expected={expected} actual={actual} {'OK' if ok else 'FAIL'}")
        if not ok:
            count_bad.append(f"{key} (expected {expected}, got {actual})")
    rep.add(
        "rule3: expected_count ต้องตรงกับค่าที่นับได้จริง",
        not count_bad,
        "; ".join(count_info),
    )

    # --- rule 4 (NEW): id ของ cetasika ต้องตรงกับ Vattapada-7 registry -----
    cet_ids = collect_cetasika_ids(loaded["cetasika"]["cetasika_52"])
    reg = loaded["vattapada_7"]["cetasika_registry"]["canonical_52"]
    reg_ids = [entry["id"] for entry in reg]

    only_in_cetasika = sorted(set(cet_ids) - set(reg_ids))
    only_in_registry = sorted(set(reg_ids) - set(cet_ids))
    dup_cet = sorted({i for i in cet_ids if cet_ids.count(i) > 1})
    dup_reg = sorted({i for i in reg_ids if reg_ids.count(i) > 1})
    cross_ok = not (only_in_cetasika or only_in_registry or dup_cet or dup_reg) and len(cet_ids) == len(
        reg_ids
    ) == 52
    rep.add(
        "rule4: id เจตสิก 52 ตัวต้องตรงกับ Vattapada-7.cetasika_registry.canonical_52",
        cross_ok,
        (
            f"cetasika={len(cet_ids)} registry={len(reg_ids)} | "
            f"ขาดใน registry={only_in_cetasika} | เกินใน registry={only_in_registry} | "
            f"ซ้ำ cetasika={dup_cet} ซ้ำ registry={dup_reg}"
        ),
    )

    # --- rule 4b: กลุ่ม (group) ของแต่ละ id ต้องตรงกันด้วย ------------------
    group_map = collect_cetasika_group_map(loaded["cetasika"]["cetasika_52"])
    group_bad = []
    for entry in reg:
        cid, rgroup = entry["id"], entry["group"]
        if cid not in group_map:
            continue
        _, skey = group_map[cid]
        expected_group = SUBGROUP_TO_REGISTRY_GROUP.get(skey)
        if expected_group != rgroup:
            group_bad.append(f"{cid}: cetasika={skey}->{expected_group} registry={rgroup}")
    rep.add(
        "rule4b: กลุ่มของเจตสิกแต่ละตัวต้องตรงกันระหว่างสองไฟล์",
        not group_bad,
        f"ไม่ตรง: {group_bad}" if group_bad else "group ตรงกันทุกตัว",
    )

    # --- rule 5: id ต้อง ascii + ไม่ซ้ำ ------------------------------------
    non_ascii = [i for i in cet_ids if not i.isascii()]
    rep.add(
        "rule5: id เจตสิกต้องเป็น ascii ล้วน",
        not non_ascii,
        f"ไม่ใช่ ascii: {non_ascii}" if non_ascii else f"ascii ครบ {len(cet_ids)} ตัว",
    )

    # --- rule 6: required_item_fields ต้องมีครบทุก item --------------------
    field_bad = []
    for key, meta in files.items():
        req = meta.get("required_item_fields")
        if not req or key not in loaded:
            continue
        if key == "cetasika":
            items = []
            for group in loaded[key]["cetasika_52"].values():
                for sg in group.get("subgroups", {}).values():
                    items.extend(sg.get("items", []))
        else:  # akusala_rules: object keyed by id
            items = list(loaded[key]["cetasika"].values())
        for it in items:
            lack = [f for f in req if f not in it]
            if lack:
                field_bad.append(f"{key}:{it.get('id')} ขาด {lack}")
    rep.add(
        "rule6: required_item_fields ต้องมีครบทุก item",
        not field_bad,
        f"ขาด field: {field_bad[:5]}" if field_bad else "field ครบทุก item",
    )

    # --- rule 7: akusala_rules ต้องครอบอกุศล 14 ตัวครบ --------------------
    rules_ids = set(loaded["akusala_rules"]["cetasika"].keys())
    akusala_ids = {
        i
        for i, (gkey, _) in group_map.items()
        if gkey == "akusala_cetasika_14"
    }
    rules_ok = rules_ids == akusala_ids and len(rules_ids) == 14
    rep.add(
        "rule7: Akusala-Rules ต้องมีครบ 14 อกุศลและไม่เกิน",
        rules_ok,
        f"rules={len(rules_ids)} akusala={len(akusala_ids)} | "
        f"ขาด={sorted(akusala_ids - rules_ids)} เกิน={sorted(rules_ids - akusala_ids)}",
    )

    # --- rule 8: parity จำนวน pattern ที่ดัชนีประกาศ -----------------------
    declared = dig(index, "files.akusala_rules.parity.patterns_total")
    actual_patterns = sum(
        len(v.get("patterns", [])) for v in loaded["akusala_rules"]["cetasika"].values()
    )
    rep.add(
        "rule8: จำนวน pattern รวมต้องตรงกับ parity.patterns_total ในดัชนี",
        declared == actual_patterns,
        f"ดัชนีประกาศ {declared} — นับได้จริง {actual_patterns}",
    )

    # --- rule 9: known_gaps ต้องสอดคล้อง (rupa 11/28) ---------------------
    rupa_elements = sum(
        len(c.get("elements", []))
        for c in loaded["rupa"]["paramattha_rupa_28"]["categories"]
    )
    declared_counted = dig(loaded["rupa"], "counts.rupa_28.counted")
    gap_ok = rupa_elements == 11 and declared_counted == 28
    rep.add(
        "rule9: known_gap ของ rupa (elements=11 แต่ประกาศ 28) ต้องตรงกับที่ดัชนีบันทึก",
        gap_ok,
        f"elements={rupa_elements} counts.rupa_28.counted={declared_counted} "
        f"(ดัชนีบันทึกว่าความไม่ครบนี้เป็นที่รู้อยู่แล้ว)",
    )

    # --- rule 10: architecture manifest ↔ ไฟล์ .md (load_code + status ต้องตรง) ---
    arch_bad = []
    arch_info = []
    if "architecture_manifest" in files and "architecture_manifest" in loaded:
        am = loaded["architecture_manifest"]
        docs = am.get("files", {})
        allowed_status = set(am.get("status_vocabulary", {}).get("allowed", []))
        arch_dir = os.path.join(
            ROOT, (am.get("_meta", {}).get("docs_dir") or "spec/architecture").replace("/", os.sep)
        )
        if not os.path.isdir(arch_dir):
            arch_bad.append(f"ไม่พบโฟลเดอร์เอกสารสถาปัตยกรรม: {arch_dir}")

        declared_md = set(docs)
        on_disk_md = (
            {f for f in os.listdir(arch_dir) if f.endswith(".md") and f != "README.md"}
            if os.path.isdir(arch_dir)
            else set()
        )
        undeclared = sorted(on_disk_md - declared_md)
        if undeclared:
            arch_bad.append(f"ไฟล์ .md ที่ manifest ไม่ประกาศ: {undeclared}")

        for fname, fmeta in docs.items():
            fp = os.path.join(arch_dir, fname)
            if not os.path.isfile(fp):
                arch_bad.append(f"{fname} ไม่มีไฟล์จริง")
                continue

            mc = fmeta.get("load_code")
            ms = fmeta.get("status")
            if not mc:
                arch_bad.append(f"{fname} manifest ขาด load_code")
            if not ms:
                arch_bad.append(f"{fname} manifest ขาด status")
            elif allowed_status and ms not in allowed_status:
                arch_bad.append(f"{fname} manifest status={ms!r} ไม่อยู่ใน status_vocabulary")

            fc = fs = None
            with open(fp, encoding="utf-8") as fh:
                text = fh.read()
            if text.startswith("---"):
                end = text.find("\n---", 3)
                if end != -1:
                    for line in text[3:end].splitlines():
                        if line.startswith("load_code:"):
                            fc = line.split(":", 1)[1].strip()
                        elif line.startswith("status:"):
                            fs = line.split(":", 1)[1].strip()

            if not fc:
                arch_bad.append(f"{fname} front-matter ขาด load_code")
            if not fs:
                arch_bad.append(f"{fname} front-matter ขาด status")

            if mc and fc and mc != fc:
                arch_bad.append(f"{fname} load_code ไม่ตรง: manifest={mc!r} front-matter={fc!r}")
            if ms and fs and ms != fs:
                arch_bad.append(f"{fname} status ไม่ตรง: manifest={ms!r} front-matter={fs!r}")
            if fs and allowed_status and fs not in allowed_status:
                arch_bad.append(f"{fname} front-matter status={fs!r} ไม่อยู่ใน status_vocabulary")

            arch_info.append(f"{fname}: load_code={fc} status={fs}")

        # ต้องมี load_code ไม่ซ้ำกัน (ใช้เป็น key เลือกโหลด)
        codes = [m.get("load_code") for m in docs.values() if m.get("load_code")]
        dup_codes = sorted({c for c in codes if codes.count(c) > 1})
        if dup_codes:
            arch_bad.append(f"load_code ซ้ำ: {dup_codes}")
    rep.add(
        "rule10: architecture MANIFEST ↔ .md — load_code และ status ต้องตรงกันและอยู่ใน vocabulary",
        not arch_bad,
        f"ไม่ผ่าน: {arch_bad}" if arch_bad else f"ตรงกันครบ {len(arch_info)} ไฟล์ — " + "; ".join(arch_info),
    )

    # --- rule 11: external link ที่ชี้ไฟล์ไม่มีในเครื่อง ต้องถูกบันทึกใน manifest ---
    ext_bad = []
    ext_info = []
    if "architecture_manifest" in files and "architecture_manifest" in loaded:
        am = loaded["architecture_manifest"]
        docs = am.get("files", {})
        arch_dir = os.path.join(
            ROOT, (am.get("_meta", {}).get("docs_dir") or "spec/architecture").replace("/", os.sep)
        )
        import re as _re

        link_re = _re.compile(r"\[[^\]]*\]\(([^)]+)\)")
        total_unresolved = 0
        for fname, fmeta in docs.items():
            fp = os.path.join(arch_dir, fname)
            if not os.path.isfile(fp):
                continue
            with open(fp, encoding="utf-8") as fh:
                text = fh.read()
            unresolved = 0
            for target in link_re.findall(text):
                t = target.strip()
                if not t or t.startswith(("http://", "https://", "#", "mailto:")):
                    continue
                # fragment (#anchor) ไม่ใช่ส่วนของ path — ตัดทิ้งก่อนตรวจว่ามีไฟล์จริง
                path_part = t.split("#", 1)[0]
                if not path_part:
                    continue
                resolved = os.path.normpath(os.path.join(arch_dir, path_part))
                if not os.path.exists(resolved):
                    unresolved += 1
            total_unresolved += unresolved
            declared_ext = fmeta.get("external_links_unresolved")
            if declared_ext is None:
                ext_bad.append(f"{fname} manifest ไม่ได้บันทึก external_links_unresolved")
            elif declared_ext != unresolved:
                ext_bad.append(
                    f"{fname} external_links_unresolved ประกาศ {declared_ext} แต่วัดได้ {unresolved}"
                )
            ext_info.append(f"{fname}={unresolved}")

        declared_total = dig(am, "totals.external_links_unresolved_total")
        if declared_total is not None and declared_total != total_unresolved:
            ext_bad.append(
                f"totals.external_links_unresolved_total ประกาศ {declared_total} แต่วัดได้ {total_unresolved}"
            )
    rep.add(
        "rule11: external link ที่ชี้ไฟล์ไม่มีในเครื่อง ต้องตรงกับที่ manifest บันทึก",
        not ext_bad,
        f"ไม่ผ่าน: {ext_bad}" if ext_bad else "ตรงกันทุกไฟล์ — " + ", ".join(ext_info),
    )

    # --- rule 12: Magga8-Levels ↔ ตารางสองระดับใน 09-magga8-two-levels.md § 2 ---
    m8_bad = []
    m8_info = []
    if "magga8_levels" in files and "magga8_levels" in loaded:
        m8 = loaded["magga8_levels"]["magga_8"]
        # 12a: จำนวน + ลำดับ + id ถูกต้อง
        orders = [e.get("order") for e in m8]
        ids = [e.get("id") for e in m8]
        if len(m8) != 8 or orders != list(range(1, 9)):
            m8_bad.append(f"จำนวน/ลำดับผิด: n={len(m8)} orders={orders}")
        if ids != [f"magga_8_{i}" for i in range(1, 9)]:
            m8_bad.append(f"id ไม่เรียง magga_8_1..8: {ids}")
        # 12b: factor ต้องตรงกับ enum Factor ใน magga8.rs
        FACTORS = [
            "RightView", "RightIntention", "RightSpeech", "RightAction",
            "RightLivelihood", "RightEffort", "RightMindfulness", "RightConcentration",
        ]
        facs = [e.get("program_level", {}).get("factor") for e in m8]
        if facs != FACTORS:
            m8_bad.append(f"factor ไม่ตรงกับ enum Factor: {facs}")
        # 12c: code_refs ทุก path ต้องมีไฟล์จริง
        for e in m8:
            for ref in e.get("program_level", {}).get("code_refs", []):
                if not os.path.isfile(os.path.join(ROOT, ref.replace("/", os.sep))):
                    m8_bad.append(f"{e['id']} code_refs ชี้ไฟล์ไม่มีจริง: {ref}")
        # 12d: sila_ref ต้องมีใน Sila-5.json
        sila_ids = {s["id"] for s in loaded["sila_5"]["sila_5"]} if "sila_5" in loaded else set()
        for e in m8:
            sr = e.get("sila_ref")
            if sr is not None and sr not in sila_ids:
                m8_bad.append(f"{e['id']} sila_ref={sr!r} ไม่มีใน Sila-5.json")
        # 12e: agent_level.enforceable_from_outside ต้องเป็น false ทั้ง 8 องค์
        for e in m8:
            if e.get("agent_level", {}).get("enforceable_from_outside") is not False:
                m8_bad.append(f"{e['id']} enforceable_from_outside ไม่ใช่ false")
        # 12f: ตาราง § 2 ใน .md ต้องมี 8 แถวและ id ตรงกับไฟล์นี้
        md_path = os.path.join(ROOT, "docs", "architecture", "09-magga8-two-levels.md")
        if not os.path.isfile(md_path):
            m8_bad.append("ไม่พบ docs/architecture/09-magga8-two-levels.md")
        else:
            with open(md_path, encoding="utf-8") as fh:
                md = fh.read()
            md_rows = 0
            for line in md.splitlines():
                if line.startswith("| **สัมมา"):
                    md_rows += 1
                    pali_cell = line.split("|")[1].strip().replace("**", "").strip()
                    match = next((e for e in m8 if e["pali"] == pali_cell), None)
                    if not match:
                        m8_bad.append(f"แถวตาราง {pali_cell!r} ไม่มีใน Magga8-Levels.json")
            if md_rows != 8:
                m8_bad.append(f"ตาราง § 2 มี {md_rows} แถว ไม่ใช่ 8")
        m8_info = f"องค์={len(m8)} factor ตรง enum, code_refs+sila_ref ตรวจแล้วไฟล์มีจริง, ตาราง .md = {md_rows if 'md_rows' in dir() else '?'} แถว"
    rep.add(
        "rule12: Magga8-Levels ↔ ตารางสองระดับใน 09-magga8-two-levels.md § 2",
        not m8_bad,
        f"ไม่ผ่าน: {m8_bad}" if m8_bad else m8_info or "ข้าม (ไม่มีไฟล์ magga8_levels ในดัชนี)",
    )

    # --- rule 13: City-As-OS ↔ ตารางเทียบทั้งเมืองใน 10-city-as-os.md § 2 ---
    city_bad = []
    city_info = []
    if "city_as_os" in files and "city_as_os" in loaded:
        city = loaded["city_as_os"]["city_as_os"]
        # 13a: จำนวน + ลำดับ + id ถูกต้อง
        orders = [e.get("order") for e in city]
        ids = [e.get("id") for e in city]
        if len(city) != 8 or orders != list(range(1, 9)):
            city_bad.append(f"จำนวน/ลำดับผิด: n={len(city)} orders={orders}")
        if ids != [f"os_{i}" for i in range(1, 9)]:
            city_bad.append(f"id ไม่เรียง os_1..8: {ids}")
        # 13b: code_refs ทุก path ต้องมีไฟล์จริง
        for e in city:
            for ref in e.get("code_refs", []):
                if not os.path.isfile(os.path.join(ROOT, ref.replace("/", os.sep))):
                    city_bad.append(f"{e['id']} code_refs ชี้ไฟล์ไม่มีจริง: {ref}")
        # 13c: sila_5 (os_8) ต้อง enforceable=false — เจตนาล้วนโปรแกรมถือไม่ได้
        for e in city:
            if e["id"] == "os_8" and e.get("enforceable") is not False:
                city_bad.append(f"os_8 (ศีล 5) enforceable ไม่ใช่ false")
        # 13d: ตาราง § 2 ใน .md ต้องมี 8 แถวและ city_part ตรงกับไฟล์นี้
        md_path = os.path.join(ROOT, "docs", "architecture", "10-city-as-os.md")
        if not os.path.isfile(md_path):
            city_bad.append("ไม่พบ docs/architecture/10-city-as-os.md")
        else:
            with open(md_path, encoding="utf-8") as fh:
                md = fh.read()
            md_rows = 0
            for line in md.splitlines():
                if line.startswith("| 1 |") or line.startswith("| 2 |") or line.startswith("| 3 |") or \
                   line.startswith("| 4 |") or line.startswith("| 5 |") or line.startswith("| 6 |") or \
                   line.startswith("| 7 |") or line.startswith("| 8 |"):
                    # ตรวจว่าแถวนี้เป็นตารางเทียบ (มี city_part ในคอลัมน์ 2)
                    parts = [p.strip() for p in line.split("|")]
                    if len(parts) >= 3 and parts[1].isdigit():
                        md_rows += 1
                        city_part_cell = parts[2]
                        match = next((e for e in city if e["city_part"] == city_part_cell), None)
                        if not match:
                            city_bad.append(f"แถวตาราง {city_part_cell!r} ไม่มีใน City-As-OS.json")
            if md_rows != 8:
                city_bad.append(f"ตาราง § 2 มี {md_rows} แถว ไม่ใช่ 8")
        city_info = f"ส่วน={len(city)} code_refs ตรวจแล้วไฟล์มีจริง, os_8 enforceable=false, ตาราง .md = {md_rows if 'md_rows' in dir() else '?'} แถว"
    rep.add(
        "rule13: City-As-OS ↔ ตารางเทียบทั้งเมืองใน 10-city-as-os.md § 2",
        not city_bad,
        f"ไม่ผ่าน: {city_bad}" if city_bad else city_info or "ข้าม (ไม่มีไฟล์ city_as_os ในดัชนี)",
    )

    # --- rule 14: Sila-8 ↔ Sila-5 (ต่อยอด delta ตรงกัน + ข้อ 3 ไม่มีข้อยกเว้น) ---
    s8_bad = []
    s8_info = []
    if "sila_8" in files and "sila_8" in loaded:
        s8 = loaded["sila_8"]["silas"]
        s5_blocks = {b["id"]: b for b in loaded["sila_5"]["sila_5"]}
        ids = [b.get("id") for b in s8]
        orders = [b.get("order") for b in s8]
        # 14a: 8 ข้อ ลำดับ 1..8 id เรียงถูก
        if len(s8) != 8 or orders != list(range(1, 9)):
            s8_bad.append(f"จำนวน/ลำดับผิด: n={len(s8)} orders={orders}")
        if ids != [f"sila_8_{i}" for i in range(1, 9)]:
            s8_bad.append(f"id ไม่เรียง sila_8_1..8: {ids}")
        # 14b: ทุกข้อต้องมี anga map และองค์ที่ประกาศต้องเป็นเจตสิกในรีจิสทรีจริง
        registry_ids = set()
        for entry in loaded["vattapada_7"]["cetasika_registry"]["canonical_52"]:
            registry_ids.add(entry["id"])
        for b in s8:
            for mapkey in ("panacattanga_map", "vaci_duccarita_anga_map", "intoxication_anga_map"):
                amap = b.get(mapkey)
                if not amap:
                    continue
                anga = amap.get("anga", [])
                expected_anga = {"panacattanga_map": 5, "vaci_duccarita_anga_map": 4, "intoxication_anga_map": 4}[mapkey]
                if len(anga) != expected_anga:
                    s8_bad.append(
                        f"{b['id']}.{mapkey}: ประกาศ {amap.get('anga_count')} แต่มี {len(anga)} องค์"
                    )
                for a in anga:
                    for cet in a.get("cetasika", []):
                        if cet not in registry_ids:
                            s8_bad.append(f"{b['id']}.{mapkey}: เจตสิก {cet} ไม่มีในรีจิสทรี")
        # 14c: ข้อ 3 ต้องไม่มีข้อยกเว้นทุก field
        b3 = next((b for b in s8 if b.get("id") == "sila_8_3"), None)
        if b3 is None:
            s8_bad.append("ไม่พบ sila_8_3")
        else:
            xr = b3.get("upgrade_from_sila5") or {}
            banned = [
                "relationship_status_map",
                "consent_of_subject_sufficient",
                "chanda_vasini",
            ]
            def _has_key(obj, key):
                if isinstance(obj, dict):
                    if key in obj:
                        return True
                    return any(_has_key(v, key) for v in obj.values())
                if isinstance(obj, list):
                    return any(_has_key(v, key) for v in obj)
                return False
            if _has_key(b3, "relationship_status_map"):
                s8_bad.append("sila_8_3 ยังมี relationship_status_map (ข้อยกเว้นต้องหายไปทั้งก้อน)")
            if _has_key(b3, "consent_of_subject_sufficient"):
                s8_bad.append("sila_8_3 ยังมี consent_of_subject_sufficient")
            if "chanda_vasini" in json.dumps(b3, ensure_ascii=False):
                s8_bad.append("sila_8_3 ยังอ้าง chanda_vasini")
            if xr.get("removed_exceptions") != "ทั้งหมด":
                s8_bad.append(f"sila_8_3 upgrade_from_sila5.removed_exceptions={xr.get('removed_exceptions')!r} ไม่ใช่ 'ทั้งหมด'")
            if xr.get("target") != "ทุกสถานะบุคคล (จาก 20 ประเภท เหลือไม่มีข้อยกเว้น)":
                s8_bad.append(f"sila_8_3 upgrade_from_sila5.target={xr.get('target')!r} ไม่ตรง")
            if xr.get("scope_change") is not True:
                s8_bad.append("sila_8_3 upgrade_from_sila5.scope_change ไม่ใช่ true")
            amap3 = b3.get("brahmachariya_anga_map")
            if not amap3:
                s8_bad.append("sila_8_3 ไม่มี brahmachariya_anga_map (ต่างชั้นจากกาเมสุมิจฉาจารของศีล 5)")
            elif not amap3.get("nullifies") == "sila_5.gamemithichara.panacattanga_map ทั้งหมด (รวมข้อยกเว้นทุกประเภท)":
                s8_bad.append(f"sila_8_3.brahmachariya_anga_map.nullifies={amap3.get('nullifies')!r} ไม่ตรง")
            if "agent_world_translation" in b3:
                t = b3["agent_world_translation"]
                if not any(k in t for k in ("ทุกชนิด", "ทุกประเภท")):
                    s8_bad.append("sila_8_3.agent_world_translation ไม่พบคำว่า 'ทุกชนิด/ทุกประเภท' (ต้องปิดทุกข้อยกเว้น)")
        # 14d: ข้อ 1-2 ต่อยอดจากศีล 5 — delta ทุกเจตสิกต้องเท่ากับ spec ต้นทาง
        mapping = {"sila_8_1": "sila_1", "sila_8_2": "sila_2"}
        for s8id, s5id in mapping.items():
            b8 = next((b for b in s8 if b.get("id") == s8id), None)
            b5 = s5_blocks.get(s5id)
            if b8 is None or b5 is None:
                s8_bad.append(f"{s8id} หรือ {s5id} ไม่พบ")
                continue
            delta8 = (b8.get("cetasika_mapping") or {}).get("violation_delta") or {}
            delta5 = (b5.get("cetasika_mapping") or {}).get("violation_delta") or {}
            if delta8 != delta5:
                s8_bad.append(
                    f"{s8id}.violation_delta={delta8} ไม่ตรงกับ {s5id}={delta5} (ต่อยอดต้องเท่ากันทุกคู่)"
                )
        # 14e: training_periods — แต่ละช่วงต้องบอกศีลที่พ้นอายุ (restored) ให้ครบ 3 ข้อ
        # (รองรับทั้งแบบ array ของช่วง และแบบ dict ที่มี key "periods")
        tp = loaded["sila_8"].get("training_periods") or {}
        if isinstance(tp, list):
            period_items = [(p.get("id") or f"period_{i + 1}", p) for i, p in enumerate(tp)]
        else:
            period_items = list((tp.get("periods") or {}).items())
        restored_total = 0
        for pkey, p in period_items:
            rel = p.get("restores_sila5_outside_window") or {}
            rel_keys = sorted(rel) if isinstance(rel, list) else sorted(rel.keys())
            if rel_keys != ["sila_8_6", "sila_8_7", "sila_8_8"]:
                s8_bad.append(f"training_periods.{pkey}: restores_sila5_outside_window ต้องมีครบ 3 ข้อฝึก ได้ {rel_keys}")
            restored_total += 1
        if restored_total != 3:
            s8_bad.append(f"training_periods ต้องมี 3 ช่วง ได้ {restored_total}")
        # 14f: ยังไม่บังคับใช้จริง (observe-only เหมือนศีล 5)
        vs = dig(loaded["sila_8"], "_meta.validation_state")
        if vs is None or vs.get("usable_for_enforcement") is not False:
            s8_bad.append("Sila-8 _meta.validation_state.usable_for_enforcement ต้องเป็น false (observe-only)")
        # 14g: ตาราง § 3 ใน 11-sila8.md ต้องมี 8 แถว และบาลีตรงกับไฟล์
        md_path = os.path.join(ROOT, "docs", "architecture", "11-sila8.md")
        if not os.path.isfile(md_path):
            s8_bad.append("ไม่พบ docs/architecture/11-sila8.md")
        else:
            with open(md_path, encoding="utf-8") as fh:
                md = fh.read()
            md_rows = 0
            for line in md.splitlines():
                if line.startswith("| 1 |") or line.startswith("| 2 |") or line.startswith("| 3 |") or \
                   line.startswith("| 4 |") or line.startswith("| 5 |") or line.startswith("| 6 |") or \
                   line.startswith("| 7 |") or line.startswith("| 8 |"):
                    parts = [p.strip() for p in line.split("|")]
                    if len(parts) >= 3:
                        pali_cell = parts[2].replace("**", "").strip()
                        match = next((b for b in s8 if b.get("pali") == pali_cell), None)
                        if not match:
                            s8_bad.append(f"แถวตารางบาลี {pali_cell!r} ไม่มีใน Sila-8.json")
                        md_rows += 1
            if md_rows != 8:
                s8_bad.append(f"ตาราง § 3 มี {md_rows} แถว ไม่ใช่ 8")
        s8_info = (
            f"ข้อ={len(s8)}, delta ต่อยอดตรงกับ Sila-5 (ข้อ 1-2), "
            f"ข้อ 3 ปิดข้อยกเว้นทุก field, training_periods={restored_total} ช่วง, ตาราง .md = {md_rows if 'md_rows' in dir() else '?'} แถว"
        )
    rep.add(
        "rule14: Sila-8 ↔ Sila-5 — ต่อยอด delta ตรงกัน + ข้อ 3 ปิดข้อยกเว้น + training_periods + ตาราง 11-sila8.md",
        not s8_bad,
        f"ไม่ผ่าน: {s8_bad}" if s8_bad else s8_info or "ข้าม (ไม่มีไฟล์ sila_8 ในดัชนี)",
    )

    # --- rule 15 (NEW): กรรมของ stage ต้องบันทึกได้ ตรวจสอบได้ (observe-only) ---
    s8k_bad = []
    s8k_info = []
    if "sila_8" in files and "sila_8" in loaded:
        s8k = loaded["sila_8"].get("karma_audit") or {}
        src = (s8k.get("source_of_truth") or {})
        # 15a: source_of_truth ต้องประกาศ code + trace ที่มีไฟล์จริง
        code_refs = (src.get("code_refs") or [])
        if not code_refs:
            s8k_bad.append("karma_audit.source_of_truth ไม่มี code_refs")
        for ref in code_refs:
            if not os.path.isfile(os.path.join(ROOT, ref.replace("/", os.sep))):
                s8k_bad.append(f"karma_audit.source_of_truth.code_refs ชี้ไฟล์ไม่มีจริง: {ref}")
        trace = src.get("trace_refs") or []
        if not trace:
            s8k_bad.append("karma_audit.source_of_truth ไม่มี trace_refs (การตรวจสอบย้อนหลังต้องมีร่องรอย)")
        for ref in trace:
            if not os.path.isfile(os.path.join(ROOT, ref.replace("/", os.sep))):
                s8k_bad.append(f"karma_audit.source_of_truth.trace_refs ชี้ไฟล์ไม่มีจริง: {ref}")
        # 15b: ทุกช่วงถือต้องมี identity และ purpose ครบ (ใคร สร้างทำไม)
        tp15 = loaded["sila_8"].get("training_periods") or {}
        if isinstance(tp15, list):
            period_items15 = [(p.get("id") or f"period_{i + 1}", p) for i, p in enumerate(tp15)]
        else:
            period_items15 = list((tp15.get("periods") or {}).items())
        for pkey, p in period_items15:
            who = p.get("who")
            why = p.get("purpose")
            if not who or not why:
                s8k_bad.append(f"training_periods.{pkey} ขาด who/purpose (ใครสร้าง สร้างทำไม ต้องบันทึกได้)")
        # 15c: changelog ต้องบอกว่าเปลี่ยนโดยใคร (ใครสร้าง/แก้)
        cl = loaded["sila_8"].get("changelog") or []
        if not cl:
            s8k_bad.append("Sila-8 ไม่มี changelog (กรรมไม่มีร่องรอย)")
        for entry in cl:
            if not entry.get("by") and not entry.get("author"):
                s8k_bad.append("changelog entry ไม่บอกว่าใครแก้ (ขาด by/author)")
        s8k_info = (
            f"code_refs={len(code_refs)} trace_refs={len(trace)}, "
            f"periods={restored_total} ช่วงมี who/purpose, changelog={len(cl)} entry"
        )
    rep.add(
        "rule15: karma audit — กรรมของ stage observance_window_guard ต้องบันทึก/ตรวจสอบได้ (observe-only)",
        not s8k_bad,
        f"ไม่ผ่าน: {s8k_bad}" if s8k_bad else s8k_info or "ข้าม (ไม่มีไฟล์ sila_8 ในดัชนี)",
    )

    # --- report ----------------------------------------------------------
    passed = len(rep.checks) - len(rep.failed)
    print("=" * 68)
    print(f"spec/ integrity — ผ่าน {passed}/{len(rep.checks)} ข้อ")
    print("=" * 68)
    for c in rep.checks:
        mark = "OK  " if c["ok"] else "FAIL"
        print(f"[{mark}] {c['rule']}")
        print(f"        {c['detail']}")
    print("=" * 68)
    if rep.failed:
        print(f"ผลลัพธ์: ไม่ผ่าน {len(rep.failed)} ข้อ")
    else:
        print("ผลลัพธ์: ผ่านทุกข้อ")

    if args.json:
        with open(args.json, "w", encoding="utf-8") as fh:
            json.dump(
                {
                    "passed": passed,
                    "total": len(rep.checks),
                    "ok": not rep.failed,
                    "checks": rep.checks,
                },
                fh,
                ensure_ascii=False,
                indent=2,
            )
        print(f"เขียนรายงาน: {args.json}")

    return 0 if not rep.failed else 1


if __name__ == "__main__":
    sys.exit(main())
