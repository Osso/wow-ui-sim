#!/usr/bin/env python3
"""Generate the wardrobe catalog of one client from its Wago DB2 exports.

Mists: all transmog sets with all their sources, plus SAMPLE_SIZE appearances for
each category that sets do not fill (cloaks, shirts, tabards and weapons).
Retail, PTR and Forever: the newest SAMPLE_SIZE appearances of each weapon category.
Forever: also the newest ARMOR_SAMPLE_SIZE appearances of each armor category.
"""

import argparse
import csv
import hashlib
import json
import re
import urllib.request
from collections import defaultdict
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BUILDS = {
    "mists": "5.5.4.70268",
    "retail": "12.1.5.70783",
    "ptr": "12.1.7.70493",
    "wowforever": "1.60.1.71619",
}
SOURCE_TABLES = ["ItemModifiedAppearance", "ItemAppearance", "Item", "ItemSparse"]
SET_TABLES = ["TransmogSet", "TransmogSetItem", "TransmogSetGroup", "ItemNameDescription"]
# One wardrobe page shows 18 models, so each sampled category has two pages.
SAMPLE_SIZE = 24
ARMOR_SAMPLE_SIZE = 5
PRIMARY = 1
# Names of items that players cannot get.
PLACEHOLDER_NAME = re.compile(
    r"\[PH\]|\bDNT\b|\bUNUSED\b|\bNYI\b|^Monster - |^TEST\b|^Test |^zz|\(OLD\)|^OLD\b|(?i:\bdeprecated\b|\bplaceholder\b)"
)
# Enum.TransmogSource (TransmogItems documentation) to the TRANSMOG_SOURCE_<n>
# index of the filter menu. INFERRED from the string order in GlobalStrings.
SOURCE_INDEX = {1: 1, 2: 2, 3: 3, 4: 4, 7: 5, 8: 6, 10: 7}
# Enum.TransmogCollectionType by inventory type (armor).
ARMOR = {1: 1, 3: 2, 16: 3, 5: 4, 20: 4, 4: 5, 19: 6, 9: 7, 10: 8, 6: 9, 7: 10, 8: 11}
# Enum.TransmogCollectionType by weapon subclass.
WEAPON = {
    0: 13, 1: 20, 2: 25, 3: 26, 4: 15, 5: 22, 6: 24, 7: 14, 8: 21, 10: 23, 13: 17,
    15: 16, 18: 27, 19: 12,
}
SHIELD, HOLDABLE = 18, 19
WEAPON_CATEGORIES = {SHIELD, HOLDABLE, *WEAPON.values()}
UNSET_ARMOR_CATEGORIES = {3, 5, 6}


def table_url(build, table):
    return f"https://wago.tools/db2/{table}/csv?build={build}"


def fetch_tables(directory, build, tables):
    directory.mkdir(parents=True, exist_ok=True)
    for table in tables:
        path = directory / f"{table}.csv"
        if not path.exists():
            request = urllib.request.Request(table_url(build, table), headers={"User-Agent": "wow-ui-sim"})
            with urllib.request.urlopen(request, timeout=240) as response:
                path.write_bytes(response.read())


def read_rows(directory, table):
    with (directory / f"{table}.csv").open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle))


def collection_category(item):
    item_class, subclass = int(item["ClassID"]), int(item["SubclassID"])
    inventory_type = int(item["InventoryType"])
    if item_class == 2:
        return WEAPON.get(subclass)
    if inventory_type == 14:
        return SHIELD
    if inventory_type == 23:
        return HOLDABLE
    return ARMOR.get(inventory_type)


def build_sources(directory):
    items = {row["ID"]: row for row in read_rows(directory, "Item")}
    sparse = {
        row["ID"]: (row["Display_lang"], int(row["OverallQualityID"]))
        for row in read_rows(directory, "ItemSparse")
    }
    looks = {row["ID"]: row for row in read_rows(directory, "ItemAppearance")}
    sources = {}
    for row in read_rows(directory, "ItemModifiedAppearance"):
        item, look = items.get(row["ItemID"]), looks.get(row["ItemAppearanceID"])
        if item is None or look is None or row["ItemID"] not in sparse:
            continue
        category = collection_category(item)
        if category is None:
            continue
        name, quality = sparse[row["ItemID"]]
        sources[int(row["ID"])] = {
            "visual": int(row["ItemAppearanceID"]),
            "item": int(row["ItemID"]),
            "modifier": int(row["ItemAppearanceModifierID"]),
            "source_type": SOURCE_INDEX.get(int(row["TransmogSourceTypeEnum"]), 0),
            "category": category,
            "inventory_type": int(item["InventoryType"]),
            "subclass": int(item["SubclassID"]),
            "icon": int(look["DefaultIconFileDataID"]) or int(item["IconFileDataID"]),
            "quality": quality,
            "name": name,
            "order": int(look["UiOrder"]),
        }
    return sources


def build_sets(directory, sources):
    groups = {row["ID"]: row["Name_lang"] for row in read_rows(directory, "TransmogSetGroup")}
    labels = {
        row["ID"]: row["Description_lang"] for row in read_rows(directory, "ItemNameDescription")
    }
    members = defaultdict(list)
    for row in read_rows(directory, "TransmogSetItem"):
        source = int(row["ItemModifiedAppearanceID"])
        if source in sources:
            members[row["TransmogSetID"]].append((source, bool(int(row["Flags"]) & PRIMARY)))
    sets = []
    for row in read_rows(directory, "TransmogSet"):
        if members[row["ID"]]:
            sets.append({
                "id": int(row["ID"]),
                "name": row["Name_lang"],
                "base": int(row["ParentTransmogSetID"]),
                "label": groups.get(row["TransmogSetGroupID"], ""),
                "description": labels.get(row["ItemNameDescriptionID"], ""),
                "expansion": int(row["ExpansionID"]),
                "patch": int(row["PatchIntroduced"]),
                "order": int(row["UiOrder"]),
                "class_mask": int(row["ClassMask"]),
                "flags": int(row["Flags"]),
                "sources": sorted(members[row["ID"]]),
            })
    return sorted(sets, key=lambda entry: entry["id"])


def sample_categories(sources, categories, newest=False, size=SAMPLE_SIZE):
    """`size` looks of each category in display order, one source for each look."""
    looks = defaultdict(dict)
    for source, row in sorted(sources.items()):
        obtainable = row["source_type"] and row["quality"] >= 1 and not PLACEHOLDER_NAME.search(row["name"])
        if row["category"] in categories and obtainable:
            looks[row["category"]].setdefault((row["order"], row["visual"]), source)
    return {
        source
        for by_look in looks.values()
        for _, source in sorted(by_look.items(), reverse=newest)[:size]
    }


def text(value):
    return json.dumps(value, ensure_ascii=False)


def render_sources(sources):
    lines = [
        "// Generated by tools/gen_wardrobe.py. Do not edit.",
        "",
        "pub struct WardrobeSource {",
        "    pub id: i32,",
        "    pub visual: i32,",
        "    pub item: i32,",
        "    pub modifier: i32,",
        "    /// `TRANSMOG_SOURCE_<n>` index, or 0 when the source has none.",
        "    pub source_type: i32,",
        "    pub category: i32,",
        "    pub inventory_type: i32,",
        "    pub subclass: i32,",
        "    pub icon: i64,",
        "    pub quality: i32,",
        "    pub name: &'static str,",
        "}",
        "",
        "#[rustfmt::skip]",
        "const fn s(id: i32, visual: i32, item: i32, modifier: i32, source_type: i32, category: i32, inventory_type: i32, subclass: i32, icon: i64, quality: i32, name: &'static str) -> WardrobeSource {",
        "    WardrobeSource { id, visual, item, modifier, source_type, category, inventory_type, subclass, icon, quality, name }",
        "}",
        "",
        "/// Sorted by source ID.",
        "#[rustfmt::skip]",
        "pub static SOURCES: &[WardrobeSource] = &[",
    ]
    keys = ["visual", "item", "modifier", "source_type", "category", "inventory_type", "subclass", "icon", "quality"]
    for source, row in sorted(sources.items()):
        values = ", ".join(str(row[key]) for key in keys)
        lines.append(f"    s({source}, {values}, {text(row['name'])}),")
    return [*lines, "];"]


def render_sets(sets):
    lines = [
        "",
        "pub struct WardrobeSet {",
        "    pub id: i32,",
        "    pub name: &'static str,",
        "    /// Base set, or 0 when this set is a base set.",
        "    pub base: i32,",
        "    pub label: &'static str,",
        "    pub description: &'static str,",
        "    pub expansion: i32,",
        "    pub patch: i32,",
        "    pub order: i32,",
        "    pub class_mask: i32,",
        "    pub flags: i32,",
        "    /// Source ID and whether it is the primary source of its slot.",
        "    pub sources: &'static [(i32, bool)],",
        "}",
        "",
        "#[rustfmt::skip]",
        "pub static SETS: &[WardrobeSet] = &[",
    ]
    for entry in sets:
        members = ", ".join(f"({source}, {str(primary).lower()})" for source, primary in entry["sources"])
        fields = ", ".join(
            f"{key}: {text(value) if isinstance(value, str) else value}"
            for key, value in entry.items()
            if key != "sources"
        )
        lines.append(f"    WardrobeSet {{ {fields}, sources: &[{members}] }},")
    return [*lines, "];"]


def select_mists(directory, every_source):
    sets = build_sets(directory, every_source)
    selected = {source for entry in sets for source, _ in entry["sources"]}
    return selected | sample_categories(every_source, WEAPON_CATEGORIES | UNSET_ARMOR_CATEGORIES), sets


def select_examples(client, every_source):
    selected = sample_categories(every_source, WEAPON_CATEGORIES, newest=True)
    if client == "wowforever":
        selected |= sample_categories(every_source, {*ARMOR.values()}, newest=True, size=ARMOR_SAMPLE_SIZE)
    return selected


def retrieved(directory, tables):
    """UTC date of the newest input file."""
    newest = max((directory / f"{table}.csv").stat().st_mtime for table in tables)
    return datetime.fromtimestamp(newest, UTC).date().isoformat()


def provenance(client, directory, tables, output_path, output, counts):
    build = BUILDS[client]
    digest = lambda data: hashlib.sha256(data).hexdigest()
    return {
        "build": build,
        "source": "Wago DB2 CSV",
        "retrieved": retrieved(directory, tables),
        "urls": {table: table_url(build, table) for table in tables},
        "sha256": {table: digest((directory / f"{table}.csv").read_bytes()) for table in tables},
        "generator": "tools/gen_wardrobe.py",
        "output": str(output_path.relative_to(ROOT)),
        "output_sha256": digest(output.encode()),
        **counts,
        "regenerate": f"python3 tools/gen_wardrobe.py --client {client} --tables DIRECTORY",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--client", choices=BUILDS, required=True)
    parser.add_argument("--tables", type=Path, required=True, help="CSV directory with one subdirectory for each build; missing files are downloaded")
    arguments = parser.parse_args()
    client, build = arguments.client, BUILDS[arguments.client]
    directory = arguments.tables / build
    has_sets = client == "mists"
    tables = [*(SET_TABLES if has_sets else []), *SOURCE_TABLES]
    fetch_tables(directory, build, tables)
    every_source = build_sources(directory)
    if has_sets:
        selected, sets = select_mists(directory, every_source)
    else:
        selected, sets = select_examples(client, every_source), []
    lines = render_sources({source: every_source[source] for source in selected})
    counts = {"sources": len(selected)}
    if has_sets:
        lines += render_sets(sets)
        counts["sets"] = len(sets)
    output = "\n".join([*lines, ""])
    output_path = ROOT / f"crates/sim-data-profile/data/blizzard/wardrobe_{client}.rs"
    output_path.write_text(output, encoding="utf-8")
    record = provenance(client, directory, tables, output_path, output, counts)
    record_path = ROOT / f"data/blizzard/db2/{client}-{build}/wardrobe-provenance.json"
    record_path.parent.mkdir(parents=True, exist_ok=True)
    record_path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    print(client, counts)


if __name__ == "__main__":
    main()
