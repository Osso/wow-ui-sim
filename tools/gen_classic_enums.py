#!/usr/bin/env python3
"""Generate the `Enum` tables of the Classic clients (Mists, Era, Anniversary).

Three sources, in this order:
1. `Blizzard_APIDocumentationGenerated` of each client, from the Blizzard UI cache.
2. wowless `data/products/<product>/enums.yaml` for enums that no document lists.
3. `VENDOR_ONLY` below for enums that only client code reads.

The three clients must give equal tables; they share one generated file.
"""
import argparse
import re
import subprocess
from pathlib import Path

PRODUCTS = {"mists": "wow_classic", "era": "wow_classic_era", "anniversary": "wow_classic_era"}
META_KEYS = ("MinValue", "MaxValue", "NumValues")
OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/client_enums_classic.rs"

TABLE = re.compile(r'Name = "(\w+)",\s*Type = "Enumeration",(.*?)Fields\s*=\s*\{(.*?)\n\s*\},\s*\n\s*\},', re.S)
FIELD = re.compile(r'\{\s*Name = "(\w+)", Type = "\w+", EnumValue = (-?(?:0x[0-9A-Fa-f]+|\d+))')
META = re.compile(r"(NumValues|MinValue|MaxValue) = (-?(?:0x[0-9A-Fa-f]+|\d+))")
ENUM_READ = re.compile(r'\bEnum\.(\w+)')
ENUM_DEFINITION = re.compile(r'^\s*Enum\.(\w+)(?:\.\w+)?\s*=(?!=)', re.M)


def numbered(*names):
    return {name: index for index, name in enumerate(names)}


# Native values of these enums are unknown. The source names where each value comes from.
VENDOR_ONLY = {
    "CharacterCreateRaceMode": ("earlier simulator table", numbered("Normal", "Allied"), False),
    "CharacterCreateType": ("earlier simulator table", numbered("Normal", "Boost", "TrialBoost"), False),
    "QuestWatchType": ("Retail documentation", numbered("Automatic", "Manual"), True),
    "ValueAddedServiceType": (
        "earlier simulator table",
        numbered("PaidNameChange", "PaidRaceChange", "PaidFactionChange", "PaidCharacterTransfer"),
        False,
    ),
    "VasQueueStatus": (
        "earlier simulator table",
        numbered(
            "UnderAnHour", "OneToThreeHours", "ThreeToSixHours", "SixToTwelveHours", "OverTwelveHours",
            *(f"Over_{days}_Days" for days in range(1, 8)),
        ),
        False,
    ),
}
# No Classic capture has these. Only files that a Classic client does not load read them, or
# code behind `C_ClickBindings` and the click-binding mode, which these clients do not have.
NOT_PUBLISHED = {
    "ClickBindingType",
    "ConquestProgressBarDisplayType",
    "ItemRedundancySlot",
    "PvpMatchmakingType",
    "SpellBookSkillLineIndex",
}
# The three clients document these, but only the Mists capture has them. Era and Anniversary do
# not load their reader, `Blizzard_AuctionHouseUI`.
MISTS_ONLY = {"AuctionHouseFilterCategory", "ItemCommodityStatus"}


def documented_files(folder):
    listed = set()
    for toc in folder.glob("*.toc"):
        for line in toc.read_text(errors="replace").splitlines():
            name = line.split("[")[0].strip().replace("\\", "/")
            if name.endswith(".lua") and (folder / name).is_file():
                listed.add(folder / name)
    if not listed:
        raise SystemExit(f"no documentation files in {folder}")
    return sorted(listed)


def parse_enumeration(path, name, head, body):
    values = {key: int(value, 0) for key, value in FIELD.findall(body)}
    meta = {key: int(value, 0) for key, value in META.findall(head)}
    if len(values) != body.count("EnumValue") or set(meta) != set(META_KEYS):
        raise SystemExit(f"parse mismatch in {path}: {name}")
    return values, meta


def documented(addons):
    """Enum name -> (values, meta) of every documentation file that the TOC lists."""
    enums = {}
    for path in documented_files(addons / "Blizzard_APIDocumentationGenerated"):
        text = path.read_text(errors="replace")
        found = TABLE.findall(text)
        if len(found) != text.count('Type = "Enumeration"'):
            raise SystemExit(f"parse mismatch in {path}")
        for name, head, body in found:
            entry = parse_enumeration(path, name, head, body)
            if enums.setdefault(name, entry) != entry:
                raise SystemExit(f"two definitions of {name}, one in {path}")
    return enums


def yaml_value(text):
    if text.startswith("'"):
        return text.strip("'")
    return int(text)


def wowless_enums(path):
    """Enum name -> values. Keys stay strings (a YAML loader reads `Off` as a boolean)."""
    enums, values = {}, None
    for line in path.read_text().splitlines():
        if match := re.fullmatch(r"(\w+):", line):
            values = enums.setdefault(match[1], {})
        elif match := re.fullmatch(r"    ['\"]?(\w+)['\"]?: (-?\d+|'\w+')", line):
            values[match[1]] = yaml_value(match[2])
        elif line != "  values:":
            raise SystemExit(f"unknown line in {path}: {line}")
    return enums


def computed_meta(values):
    """wowless tools/enum.lua computeMeta."""
    members = list(values.values())
    if isinstance(members[0], str):
        return {"MinValue": 0, "MaxValue": -(2**31), "NumValues": len(members)}
    high = max(members)
    if high >= 2**31:
        high -= 2**32
    return {"MinValue": min(members), "MaxValue": high, "NumValues": len(members)}


def client_code(addons):
    for path in sorted(addons.rglob("*")):
        suffix = path.suffix.lower()
        if suffix not in (".lua", ".xml") or "APIDocumentation" in str(path):
            continue
        text = path.read_text(errors="replace")
        if suffix == ".lua":
            text = re.sub(r"--\[(=*)\[.*?\]\1\]", "", text, flags=re.S)
            yield re.sub(r"--[^\n]*", "", text)
        else:
            yield re.sub(r"<!--.*?-->", "", text, flags=re.S)


def check_client_reads(addons, known):
    """Fail on an enum that client code reads and that no source gives."""
    read, defined = set(), set()
    for text in client_code(addons):
        read.update(ENUM_READ.findall(text))
        defined.update(ENUM_DEFINITION.findall(text))
    missing = {name for name in read if name.removesuffix("Meta") not in known | defined | NOT_PUBLISHED}
    if missing:
        raise SystemExit(f"{addons}: enums read without a source: {sorted(missing)}")


def client_tables(addons, wowless, product):
    docs = documented(addons)
    listed = wowless_enums(wowless / "data/products" / product / "enums.yaml")
    others = {name: (values, computed_meta(values)) for name, values in listed.items() if name not in docs}
    check_client_reads(addons, docs.keys() | others.keys() | VENDOR_ONLY.keys())
    overlap = VENDOR_ONLY.keys() & (docs.keys() | others.keys())
    if overlap:
        raise SystemExit(f"{product}: now listed, remove from VENDOR_ONLY: {sorted(overlap)}")
    return docs, others


def rust_value(value):
    return f'"{value}"' if isinstance(value, str) else str(value)


def row(name, values):
    ordered = sorted(values.items(), key=lambda item: (item[1], item[0]))
    members = ", ".join(f'("{key}", {rust_value(value)})' for key, value in ordered)
    condition = '    #[cfg(feature = "client-mists")]\n' if name.removesuffix("Meta") in MISTS_ONLY else ""
    return f'{condition}    ("{name}", &[{members}]),'


def enum_rows(tables, strings):
    lines = []
    for name, (values, meta) in sorted(tables.items()):
        is_string = isinstance(next(iter(values.values())), str)
        if is_string == strings:
            lines.append(row(name, values))
        if meta and not strings:
            lines.append(row(f"{name}Meta", meta))
    return lines


def vendor_rows():
    lines = []
    for name, (source, values, has_meta) in sorted(VENDOR_ONLY.items()):
        lines.append(f"    // value source: {source}")
        lines.append(row(name, values))
        if has_meta:
            lines.append(row(f"{name}Meta", computed_meta(values)))
    return lines


def build_label(cache, client):
    text = (cache / client / "AddOns/.wow-ui-sim-blizzard-ui-provenance").read_text()
    fields = dict(line.split("=", 1) for line in text.splitlines() if "=" in line)
    return f"{client} {fields['version']}"


def render(docs, others, builds, revision):
    return "\n".join([
        "// Generated by tools/gen_classic_enums.py. Do not edit by hand.",
        f"// Documentation: {', '.join(builds)}.",
        f"// wowless revision: {revision}.",
        "",
        "#[rustfmt::skip]",
        "pub static ENUMS: &[crate::EnumTable<i64>] = &[",
        "    // Blizzard_APIDocumentationGenerated",
        *enum_rows(docs, strings=False),
        f"    // wowless data/products/{{{','.join(dict.fromkeys(PRODUCTS.values()))}}}/enums.yaml",
        *enum_rows(others, strings=False),
        "    // Read by client code only",
        *vendor_rows(),
        "];",
        "",
        "// wowless enums.yaml",
        "#[rustfmt::skip]",
        "pub static STRING_ENUMS: &[crate::EnumTable<&str>] = &[",
        *enum_rows(others, strings=True),
        "];",
        "",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=Path.home() / ".cache/wow-ui-sim/blizzard-ui")
    parser.add_argument("--wowless", type=Path, default=Path.home() / "Repos/wowless")
    args = parser.parse_args()
    tables = {
        client: client_tables(args.cache / client / "AddOns", args.wowless, product)
        for client, product in PRODUCTS.items()
    }
    docs, others = tables["mists"]
    different = [client for client, found in tables.items() if found != (docs, others)]
    if different:
        raise SystemExit(f"tables differ from mists: {different}; one shared file is not possible")
    builds = [build_label(args.cache, client) for client in PRODUCTS]
    revision = subprocess.check_output(["git", "-C", str(args.wowless), "rev-parse", "HEAD"], text=True).strip()
    OUTPUT.write_text(render(docs, others, builds, revision))
    print(f"{OUTPUT}: {len(docs)} documented, {len(others)} wowless, {len(VENDOR_ONLY)} client-read")


if __name__ == "__main__":
    main()
