#!/usr/bin/env python3
"""Write the texts of the gems and of the socket bonuses: `data/socket_texts/`.

Usage: gen_socket_texts.py CACHE_DIR [CLIENT...]

Each client has three files, sorted by ID, with the columns of `item_effect_texts.rs`:

- `CLIENT-texts.tsv`: enchantment, an empty column, text;
- `CLIENT-gems.tsv`: gem item, `GemProperties.Type` (a mask of socket colors), enchantment;
- `CLIENT-bonuses.tsv`: item, an empty column, enchantment of the socket bonus.

PTR has the texts of Retail; the program checks this. Era, Anniversary and Forever have no gem. An enchantment whose
amount depends on the player is left out, and `provenance.json` has its ID.
"""

import argparse
import json
import re

from gen_item_effect_texts import ROOT, EffectText, NamedDurations, write_rows
from gen_item_use import effect_build
from spell_enchants import amounts

OUTPUT = ROOT / "data/socket_texts"
CLIENTS = ("retail", "mists", "wrath")
SAME_TEXTS = {"retail": "ptr"}
AMOUNT = re.compile(r"\$k([123])")


def gem_rows(tables):
    """`(item, color mask, enchantment)` of each gem."""
    properties = tables.by_id("GemProperties")
    for row in tables.rows("ItemSparse"):
        gem = properties.get(int(row["Gem_properties"]))
        if gem and int(gem["Enchant_ID"]):
            yield int(row["ID"]), int(gem["Type"]), gem["Enchant_ID"]


def bonus_rows(tables):
    for row in tables.rows("ItemSparse"):
        has_socket = any(int(row[f"SocketType_{place}"]) for place in range(3))
        if has_socket and int(row["Socket_match_enchantment_ID"]):
            yield int(row["ID"]), "", row["Socket_match_enchantment_ID"]


def enchant_text(text, row):
    """The name of the enchantment with its amounts, or None if an amount depends on the player."""
    name = row["Name_lang"]
    if AMOUNT.search(name):
        values = amounts(text.level_amounts, row)
        name = AMOUNT.sub(lambda match: str(values[int(match[1]) - 1]), name)
    shown = text.resolve(0, name) if "$" in name else name
    return None if "$" in shown else shown


def read_client(client, cache):
    """The rows of the three files, the enchantments without a text, and the tables."""
    tables = NamedDurations(client, cache, effect_build(client))
    text = EffectText(tables)
    gems, bonuses = sorted(gem_rows(tables)), sorted(bonus_rows(tables))
    rows = tables.by_id("SpellItemEnchantment")
    wanted = {int(enchantment) for _, _, enchantment in gems + bonuses} & rows.keys()
    texts = {key: enchant_text(text, rows[key]) for key in sorted(wanted)}
    left_out = [key for key, shown in texts.items() if shown is None]
    shown = [(key, "", value) for key, value in texts.items() if value]
    return {"texts": shown, "gems": gems, "bonuses": bonuses}, left_out, tables


def write_client(client, cache):
    files, left_out, tables = read_client(client, cache)
    if twin := SAME_TEXTS.get(client):
        if read_client(twin, cache)[0] != files:
            raise ValueError(f"{twin} has other texts than {client}")
    for name, rows in files.items():
        write_rows(OUTPUT / f"{client}-{name}.tsv", rows)
    print(client, {name: len(rows) for name, rows in files.items()}, "left out:", len(left_out))
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "enchantments left out": left_out,
        "sha256": dict(sorted(tables.used.items())),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    parser.add_argument("clients", metavar="CLIENT", nargs="*", help=", ".join(CLIENTS))
    args = parser.parse_args()
    if unknown := set(args.clients) - set(CLIENTS):
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    OUTPUT.mkdir(exist_ok=True)
    path = OUTPUT / "provenance.json"
    provenance = json.loads(path.read_text()) if path.exists() else {}
    for client in args.clients or CLIENTS:
        provenance[client] = write_client(client, args.cache)
    path.write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
