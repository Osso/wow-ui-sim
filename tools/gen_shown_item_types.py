#!/usr/bin/env python3
"""Write data/shown_item_types.rs: the item subclasses with a name in the slot row of an item tooltip.

Usage: gen_shown_item_types.py CACHE_DIR

A subclass is shown when it has a `DisplayName_lang` and bit 0x1 of `ItemSubClass.DisplayFlags` is clear (clean room
answer 544, 2). CACHE_DIR keeps the downloaded tables as CLIENT-ItemSubClass.csv. The build of a client is the one of its
item effects. Anniversary has the rows of Era.
"""

import argparse

from classic_db2 import Tables
from gen_item_use import ROOT, effect_build

OUTPUT = ROOT / "data/shown_item_types.rs"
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


def shown_subclasses(rows, item_class):
    """The subclass IDs of the class with a shown name, sorted."""
    return sorted(
        int(row["SubClassID"])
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
            yield f"        ({' | '.join(names)}, {item_class}) => &{list(subclasses)},\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    cache = parser.parse_args().cache
    tables = {client: Tables(client, cache, effect_build(client)) for client in CLIENTS}
    rows = {client: table.rows("ItemSubClass") for client, table in tables.items()}
    shown = {place: {client: shown_subclasses(rows[client], place) for client in CLIENTS} for place in CLASSES}
    header = ["// Written by tools/gen_shown_item_types.py from `ItemSubClass` of https://wago.tools/db2:"]
    header += [f"// {client} {table.build} sha256 {table.used['ItemSubClass']}" for client, table in tables.items()]
    OUTPUT.write_text(
        "\n".join(header)
        + "\nuse crate::client_profile::ClientProfile::{self, *};\n\n"
        + "/// The subclasses of an item class with a name in the slot row of a tooltip.\n#[rustfmt::skip]\n"
        + "pub(crate) fn shown_subclasses(client: ClientProfile, class: u8) -> &'static [u8] {\n"
        + "    match (client, class) {\n"
        + "".join(match_arms(shown))
        + "        _ => &[],\n    }\n}\n"
    )


if __name__ == "__main__":
    main()
