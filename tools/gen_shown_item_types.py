#!/usr/bin/env python3
"""Write data/blizzard/shown_item_types.rs: the tables of the slot row of an item tooltip.

Usage: gen_shown_item_types.py CACHE_DIR

The name of a subclass is its `DisplayName_lang`, not its `VerboseName_lang`. A subclass is shown when it has one and bit 0x1 of `ItemSubClass.DisplayFlags` is clear (clean room
answer 544, 2). An off-hand weapon with bit 0x80000 of `ItemSparse.Flags_2` is not red without Dual Wield (answer 553, A).
A mount of Retail and PTR shows a category: the first spell of the item with trigger 6 leads to `Mount.MountTypeID`, and
bits 0x3 of its `MountType` select it (answer 553, B). INFERRED: the column `Type` of the export is `MountType.Flags`.

CACHE_DIR keeps the downloaded tables as CLIENT-TABLE.csv. The build of a client is the one of its
item effects. Anniversary has the rows of Era.
"""

import argparse
import json

from classic_db2 import Tables
from gen_item_effect_texts import ROW
from gen_item_use import ROOT, effect_build

OUTPUT = ROOT / "data/blizzard/shown_item_types.rs"
CLIENTS = {
    "retail": "Retail",
    "ptr": "Ptr",
    "wowforever": "WowForever",
    "mists": "Mists",
    "wrath": "Wrath",
    "era": "Era | Anniversary",
}
# Weapon, armor, projectile and miscellaneous (mounts). INFERRED: a bag has its own row, and no other class has this row.
CLASSES = (2, 4, 6, 15)
HIDDEN = 1
OFF_HAND_WEAPON = "22"
NEEDS_NO_DUAL_WIELD = 0x80000
MOUNT_CLIENTS = ("retail", "ptr")
TEACHES = 6
FLYING, AQUATIC = 1, 2


def shown_subclasses(rows, item_class):
    """The subclass IDs of the class with their shown names, sorted."""
    return sorted(
        (int(row["SubClassID"]), row["DisplayName_lang"])
        for row in rows
        if int(row["ClassID"]) == item_class and row["DisplayName_lang"] and not int(row["DisplayFlags"]) & HIDDEN
    )


def match_arms(shown):
    """`shown` has the subclasses by class and client. Clients with the same list share an arm."""
    for item_class, by_client in shown.items():
        clients = {}
        for client, subclasses in by_client.items():
            clients.setdefault(tuple(subclasses), []).append(CLIENTS[client])
        clients.pop((), None)
        for subclasses, names in clients.items():
            rows = ", ".join(f"({subclass}, {json.dumps(name)})" for subclass, name in subclasses)
            yield f"        ({' | '.join(names)}, {item_class}) => &[{rows}],\n"


def free_off_hand_weapons(rows):
    """The off-hand weapons with the flag, and the ones without it."""
    weapons = [row for row in rows if row["InventoryType"] == OFF_HAND_WEAPON]
    flagged = {int(row["ID"]) for row in weapons if int(row["Flags_2"]) & NEEDS_NO_DUAL_WIELD}
    return flagged, {int(row["ID"]) for row in weapons} - flagged


def mount_categories(effects, mounts, types):
    """The category bits by item. `effects`: item, effect, spell, trigger, slot. A missing row has 0, as a ground mount."""
    flags = {row["ID"]: int(row["Type"]) for row in types}
    by_spell = {int(row["SourceSpellID"]): flags.get(row["MountTypeID"], 0) & (FLYING | AQUATIC) for row in mounts}
    found = {}
    for item, _, spell, trigger, _ in sorted(effects, key=lambda row: (row[0], row[4], row[1])):
        if trigger == TEACHES and spell:
            found.setdefault(item, by_spell.get(spell, 0))
    return found


def one_table(by_client):
    """One table for all clients: an item that a client has must have the same value in it."""
    merged = {}
    for values in by_client:
        for item, value in values.items():
            if merged.setdefault(item, value) != value:
                raise SystemExit(f"item {item} differs between the clients")
    return merged


def item_list(name, text, items):
    rows = "".join(f"    {item},\n" for item in sorted(items))
    return f"\n/// {text}\n#[rustfmt::skip]\npub(crate) const {name}: &[u32] = &[\n{rows}];\n"


def item_effects(client):
    source = (ROOT / f"crates/sim-data-profile/data/blizzard/item_effects_{client}.rs").read_text()
    return [tuple(map(int, row)) for row in ROW.findall(source)]


def off_hand_list(tables):
    by_client = []
    for table in tables.values():
        flagged, others = free_off_hand_weapons(table.rows("ItemSparse"))
        by_client.append({item: item in flagged for item in flagged | others})
    free = [item for item, is_free in one_table(by_client).items() if is_free]
    return item_list("FREE_OFF_HAND_WEAPONS", "Off-hand weapons that need no Dual Wield for a white slot, sorted.", free)


def mount_lists(tables):
    """A mount that is not in a list is a ground mount."""
    categories = one_table(
        mount_categories(item_effects(client), tables[client].rows("Mount"), tables[client].rows("MountType"))
        for client in MOUNT_CLIENTS
    )
    flying = [item for item, flags in categories.items() if flags & FLYING]
    aquatic = [item for item, flags in categories.items() if flags == AQUATIC]
    return item_list("FLYING_MOUNTS", "Items that teach a flying mount, sorted.", flying) + item_list(
        "AQUATIC_MOUNTS", "Items that teach an aquatic mount, sorted.", aquatic
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    cache = parser.parse_args().cache
    tables = {client: Tables(client, cache, effect_build(client)) for client in CLIENTS}
    rows = {client: table.rows("ItemSubClass") for client, table in tables.items()}
    shown = {place: {client: shown_subclasses(rows[client], place) for client in CLIENTS} for place in CLASSES}
    lists = off_hand_list(tables) + mount_lists(tables)
    header = ["// Written by tools/gen_shown_item_types.py from https://wago.tools/db2:"]
    header += [
        f"// {client} {table.build} {name} sha256 {digest}"
        for client, table in tables.items()
        for name, digest in sorted(table.used.items())
    ]
    OUTPUT.write_text(
        "\n".join(header)
        + "\nuse crate::client_profile::ClientProfile::{self, *};\n\n"
        + "/// The subclasses of an item class with their names in the slot row of a tooltip.\n#[rustfmt::skip]\n"
        + "pub(crate) fn shown_subclasses(client: ClientProfile, class: u8) -> &'static [(u8, &'static str)] {\n"
        + "    match (client, class) {\n"
        + "".join(match_arms(shown))
        + "        _ => &[],\n    }\n}\n"
        + lists
    )


if __name__ == "__main__":
    main()
