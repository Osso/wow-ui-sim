#!/usr/bin/env python3
"""Generate Retail GlobalStrings Flags from the committed DB2 CSV exports.

The base export is retail-12.1.5.70448 (26,069 rows). The guild/Discord
subset from retail-12.1.5.70783 adds 13 new tags; its one overlapping tag
must agree on text and Flags. The merged rows must cover exactly the keys
of the committed Retail PHF table.
"""

import csv
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = ROOT / "data/db2/retail-12.1.5.70448/GlobalStrings.csv"
SUBSET = ROOT / "data/db2/retail-12.1.5.70783/GlobalStrings-guild-discord-subset.csv"
PHF_SOURCE = ROOT / "crates/sim-data-profile/data/global_strings_retail.rs"
OUTPUT = ROOT / "crates/sim-data-profile/data/global_strings_flags_retail.rs"


def read_rows(source):
    rows = {}
    with source.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames != ["ID", "BaseTag", "TagText_lang", "Flags"]:
            raise ValueError(f"{source}: unexpected GlobalStrings columns")
        for row in reader:
            tag = row["BaseTag"]
            if not tag or tag in rows:
                raise ValueError(f"{source}: empty or duplicate tag {tag!r}")
            rows[tag] = (row["TagText_lang"], int(row["Flags"]))
    return rows


def merge_rows(base, subset):
    merged = dict(base)
    for tag, value in subset.items():
        existing = merged.get(tag)
        if existing is not None and existing != value:
            raise ValueError(f"subset row disagrees with base row for {tag!r}")
        merged[tag] = value
    return merged


def rust_string(value):
    return json.dumps(value, ensure_ascii=False).replace("\\u00", "\\x")


def phf_keys():
    keys = set()
    for match in re.finditer(r'^\s*"((?:[^"\\]|\\.)*)"\s*=>', PHF_SOURCE.read_text(encoding="utf-8"), re.M):
        keys.add(json.loads(f'"{match.group(1)}"').replace("\x00", "\\x00"))
    return keys


def generate():
    base = read_rows(BASE)
    subset = read_rows(SUBSET)
    merged = merge_rows(base, subset)
    keys = phf_keys()
    if set(merged) != keys:
        missing = sorted(keys - set(merged))[:5]
        extra = sorted(set(merged) - keys)[:5]
        raise ValueError(f"merged CSV tags != PHF keys (missing={missing}, extra={extra})")
    digest = hashlib.sha256(BASE.read_bytes()).hexdigest()
    subset_digest = hashlib.sha256(SUBSET.read_bytes()).hexdigest()
    lines = [
        "//! Generated from retail-12.1.5.70448 GlobalStrings.csv plus the",
        "//! retail-12.1.5.70783 guild/Discord subset; Flags only, keyed by BaseTag.",
        f"//! Base CSV SHA256: {digest}",
        f"//! Subset CSV SHA256: {subset_digest}",
        "//! Regenerate: python3 tools/gen_retail_global_strings_flags.py",
        "",
        "use phf::phf_map;",
        "",
        "pub fn get_global_string_flags(name: &str) -> Option<u8> {",
        "    GLOBAL_STRING_FLAGS.get(name).copied()",
        "}",
        "",
        "pub static GLOBAL_STRING_FLAGS: phf::Map<&'static str, u8> = phf_map! {",
    ]
    lines.extend(
        f"    {rust_string(tag)} => {merged[tag][1]},"
        for tag in sorted(merged)
    )
    lines.append("};")
    lines.append("")
    lines.append("#[cfg(test)]")
    lines.append("mod tests {")
    lines.append("    use super::*;")
    lines.append("")
    lines.append("    #[test]")
    lines.append("    fn test_flags_cover_every_string_key() {")
    lines.append("        assert_eq!(")
    lines.append("            GLOBAL_STRING_FLAGS.len(),")
    lines.append("            crate::global_strings::GLOBAL_STRINGS.len()")
    lines.append("        );")
    lines.append("        for name in crate::global_strings::GLOBAL_STRINGS.keys() {")
    lines.append("            assert!(GLOBAL_STRING_FLAGS.contains_key(name), \"{name}\");")
    lines.append("        }")
    lines.append("    }")
    lines.append("}")
    OUTPUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Generated {len(merged)} flag rows: {OUTPUT}")


if __name__ == "__main__":
    generate()
