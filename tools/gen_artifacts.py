#!/usr/bin/env python3
"""Generate data/blizzard/artifacts.tsv: the Legion artifacts with their items, appearances, powers and links.

Retail and PTR have the same rows; another build that differs stops the generator. Forever has no Artifact table. The ranks, flags and tiers of the powers are in tooltip_power_catalog_data.rs (tools/gen_tooltip_power_catalog.py).
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument
from gen_friendships import text
from gen_item_use import effect_build

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/artifacts.tsv"
CLIENTS = ("retail", "ptr")
COLUMNS = {
    "artifact": ("ID", "Name_lang", "UiNameColor", "UiBarOverlayColor", "UiBarBackgroundColor", "ChrSpecializationID", "Flags", "ArtifactCategoryID", "UiModelSceneID", "SpellVisualKitID"),
    "set": ("ID", "Name_lang", "Description_lang", "UiCameraID", "AltHandUICameraID", "Flags"),
    "appearance": ("ID", "Name_lang", "DisplayIndex", "UnlockPlayerConditionID", "ItemAppearanceModifierID", "UiSwatchColor", "UiModelSaturation", "UiModelOpacity", "UiItemAppearanceID", "UiAltItemAppearanceID", "Flags", "UiCameraID", "UsablePlayerConditionID"),
    "power": ("ID", "DisplayPos_0", "DisplayPos_1", "Label"),
}


def line(kind, row):
    return [kind, *(text(row[column]) for column in COLUMNS[kind])]


def grouped(rows, key, order):
    groups = {}
    for row in sorted(rows, key=lambda row: tuple(int(row[column]) for column in order)):
        groups.setdefault(row[key], []).append(row)
    return groups


def artifact_lines(tables):
    kits = tables.by_id("UiTextureKit")
    items = grouped(tables.rows("ItemSparse"), "ArtifactID", ("ID",))
    sets = grouped(tables.rows("ArtifactAppearanceSet"), "ArtifactID", ("DisplayIndex", "ID"))
    appearances = grouped(tables.rows("ArtifactAppearance"), "ArtifactAppearanceSetID", ("DisplayIndex", "ID"))
    powers = grouped(tables.rows("ArtifactPower"), "ArtifactID", ("ID",))
    for artifact in sorted(tables.rows("Artifact"), key=lambda row: int(row["ID"])):
        number = artifact["ID"]
        kit = kits.get(int(artifact["UiTextureKitID"]), {}).get("KitPrefix", "")
        yield [*line("artifact", artifact), kit]
        yield from (["item", item["ID"]] for item in items.get(number, []))
        for group in sets.get(number, []):
            yield line("set", group)
            yield from (line("appearance", row) for row in appearances.get(group["ID"], []))
        yield from (line("power", power) for power in powers.get(number, []))
    for link in sorted(tables.rows("ArtifactPowerLink"), key=lambda row: int(row["ID"])):
        yield ["link", link["PowerA"], link["PowerB"]]


def main():
    cache = cache_argument(__doc__)
    header = ["# Legion artifacts of https://wago.tools/db2; item, set and power belong to the artifact above them"]
    header += [f"# {kind}, " + ", ".join(columns) for kind, columns in COLUMNS.items()]
    header += ["# the last field of an artifact is its texture kit; item, item ID; link, power, power"]
    found = []
    for client in CLIENTS:
        tables = Tables(client, cache, effect_build(client))
        found.append(["\t".join(map(str, row)) for row in artifact_lines(tables)])
        header += [f"# {client} {tables.build} {name} sha256 {digest}" for name, digest in sorted(tables.used.items())]
    if any(rows != found[0] for rows in found):
        raise SystemExit("the clients differ")
    OUTPUT.write_text("\n".join([*header, *found[0]]) + "\n", encoding="utf-8")
    print(f"{OUTPUT}: {len(found[0])} lines")


if __name__ == "__main__":
    main()
