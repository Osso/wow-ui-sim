#!/usr/bin/env python3
"""Write the texts of the enchantments, the gems and the socket bonuses: `data/blizzard/socket_texts/`.

Usage: gen_socket_texts.py CACHE_DIR [CLIENT...]

Each client has four files and Retail has a fifth one, sorted by ID. The `.tsv` files have the columns of `item_effect_texts.rs`:

- `CLIENT-texts.tsv`: enchantment, scale, text. `{1}` to `{3}` in the text are the amounts. The scale has the curve of
  `item_effect_texts/CLIENT-curves.tsv`, the lowest and the highest level, and the three factors of the curve;
- `CLIENT-gems.tsv`: gem item, `GemProperties.Type` (a mask of socket colors), enchantment;
- `retail-levels.tsv`: enchantment of a gem, an empty column, the lowest level of the item that takes it;
- `CLIENT-bonuses.tsv`: item, an empty column, enchantment of the socket bonus;
- `CLIENT-conditions.rs`: the clauses of each enchantment with conditions, as `Condition` of `socket_texts.rs`.

PTR has the texts of Retail; the program checks this. Era and Forever have no gem. A text keeps its tokens that depend
on the player: `spell_description_resolver.rs::resolve_enchantment_name` reads them. `provenance.json` has the
enchantments that are left out: `$i` of Mists, Wrath and Era outside a socket bonus is not known (answer 660).
"""

import argparse
import json
import re

from gen_item_effect_texts import OUTPUT as EFFECT_TEXTS
from gen_item_effect_texts import MODERN_CLIENTS, ROOT, EffectText, NamedDurations, write_rows
from gen_item_use import effect_build
from spell_enchants import LOW_LEVEL

OUTPUT = ROOT / "data/blizzard/socket_texts"
CLIENTS = ("retail", "mists", "wrath", "era", "wowforever")
# Their builds have no table `GemProperties`.
WITHOUT_GEMS = ("era", "wowforever")
SAME_TEXTS = {"retail": "ptr"}
# VERIFIED on Retail, Forever and Mists (answer 660, d): these letters are for the amounts of the enchantment.
AMOUNT = re.compile(r"\$[knf]([123])")
# VERIFIED there: a letter without a digit from 1 to 3 shows nothing and takes one more character.
NO_AMOUNT = re.compile(r"\$[knf].?")
RANDOM_AMOUNT = "$i"
SPELL = re.compile(r"\$(\d+)|@spelldesc(\d+)")
# VERIFIED (answer 550, 4): the highest level of an enchantment without one of its own.
LAST_LEVEL = {"retail": 123, "ptr": 123, "mists": 100}
AT_LEAST, MORE_THAN = "5", "3"


def gem_rows(tables):
    """`(item, color mask, enchantment)` of each gem."""
    properties = tables.by_id("GemProperties")
    for row in tables.rows("ItemSparse"):
        gem = properties.get(int(row["Gem_properties"]))
        if gem and int(gem["Enchant_ID"]):
            yield int(row["ID"]), int(gem["Type"]), gem["Enchant_ID"]


def level_rows(enchantments):
    for key, row in sorted(enchantments.items()):
        if int(row["ItemLevelMin"]) > 0:
            yield key, "", row["ItemLevelMin"]


def bonus_rows(tables):
    for row in tables.rows("ItemSparse"):
        has_socket = any(int(row[f"SocketType_{place}"]) for place in range(3))
        if has_socket and int(row["Socket_match_enchantment_ID"]):
            yield int(row["ID"]), "", row["Socket_match_enchantment_ID"]


def scale(levels, row):
    """The columns of a scaling enchantment (answer 550, 4), or "" for stored amounts."""
    scaling = int(row["ScalingClass"])
    if not scaling:
        return ""
    lowest = 1 if int(row["Flags"]) & LOW_LEVEL else 25
    highest = int(row["MaxLevel"]) or LAST_LEVEL[levels.client]
    factors = [row[f"EffectScalingPoints_{place}"] for place in range(3)]
    return " ".join([levels.scale_curve(scaling, False), str(lowest), str(highest), *factors])


def enchant_text(text, row, has_random_amount=False):
    """`(scale, text)` of the enchantment, or None if `$i` is not known. `has_random_amount`: `$i` is 0."""
    name = row["Name_lang"]
    if RANDOM_AMOUNT in name and not has_random_amount:
        return None
    slots = AMOUNT.sub(r"{\1}", name.replace(RANDOM_AMOUNT, "0"))
    name = NO_AMOUNT.sub("", slots)
    columns = scale(text.level_amounts, row) if re.search(r"{\d}", name) else ""
    if not columns:
        # VERIFIED (answer 550, 4): the client shows at least 1.
        name = re.sub(r"{(\d)}", lambda m: str(max(1, int(row[f"EffectPointsMin_{int(m[1]) - 1}"]))), name)
    shown = text.resolve(0, name) if "$" in name else name
    return columns, name if "$" in shown else shown


def clauses(row):
    """The clauses of a `SpellItemEnchantmentCondition` in stored order: `(color, other color or None, count)`.
    The colors are 0 meta, 1 red, 2 yellow, 3 blue."""
    for place in range(5):
        color, other = row[f"Lt_operandType_{place}"], row[f"Rt_operandType_{place}"]
        kind = (row[f"Operator_{place}"], other != "0")
        if color == "0":
            continue
        if kind == (AT_LEAST, False):
            yield int(color) - 1, None, int(row[f"Rt_operand_{place}"])
        elif kind == (MORE_THAN, True):
            yield int(color) - 1, int(other) - 1, 1
        else:
            raise ValueError(f"condition {row['ID']}: no text for {kind}")


def condition_rows(tables, enchantments):
    conditions = {key: int(row["Condition_ID"]) for key, row in enchantments.items() if int(row["Condition_ID"])}
    rows = tables.by_id("SpellItemEnchantmentCondition") if conditions else {}
    return [(key, list(clauses(rows[condition]))) for key, condition in conditions.items()]


def rust_conditions(rows):
    """The Rust value of `condition_rows`."""

    def clause(color, other, count):
        return f"({color}, {'None' if other is None else f'Some({other})'}, {count})"

    lines = [f"    ({key}, &[{', '.join(clause(*found) for found in clauses)}]),\n" for key, clauses in rows]
    return "// Written by tools/gen_socket_texts.py.\n&[\n" + "".join(lines) + "]\n"


def check_curves(client, texts):
    known = set(re.findall(r"^(\S+)\t", (EFFECT_TEXTS / f"{client}-curves.tsv").read_text(), re.M))
    if missing := {columns.split(" ")[0] for _, columns, _ in texts if columns} - known:
        raise ValueError(f"{client}: no curve {sorted(missing)}")


def read_client(client, cache):
    """The rows of the four files, the enchantments without a text, and the tables."""
    tables = NamedDurations(client, cache, effect_build(client))
    text = EffectText(tables)
    gems = [] if client in WITHOUT_GEMS else sorted(gem_rows(tables))
    bonuses = sorted(bonus_rows(tables))
    rows = tables.by_id("SpellItemEnchantment")
    wanted = {int(enchantment) for _, _, enchantment in gems + bonuses} & rows.keys()
    in_gems, in_bonuses = ({int(enchantment) for _, _, enchantment in found} for found in (gems, bonuses))
    # VERIFIED (answer 660, d): on Mists `$i` is 0 in a socket bonus; in a gem the caller gives a number.
    zeros = rows.keys() if client in MODERN_CLIENTS else in_bonuses - in_gems
    texts = {key: enchant_text(text, row, key in zeros) for key, row in sorted(rows.items())}
    left_out = [key for key, found in texts.items() if found is None]
    shown = [(key, *found) for key, found in texts.items() if found and found[1]]
    check_curves(client, shown)
    conditions = condition_rows(tables, {key: rows[key] for key in sorted(wanted)})
    files = {"texts": shown, "gems": gems, "bonuses": bonuses, "conditions": conditions}
    if client in MODERN_CLIENTS and gems:
        files["levels"] = list(level_rows({key: rows[key] for key in in_gems & rows.keys()}))
    return files, left_out, tables


def absent_spells(tables, texts):
    """The spells in the stored texts that the client does not have: the client shows no amount for them (answer 660)."""
    used = {int(amount or description) for _, _, text in texts for amount, description in SPELL.findall(text)}
    return sorted(used - tables.by_id("Spell").keys())


def write_client(client, cache):
    files, left_out, tables = read_client(client, cache)
    if twin := SAME_TEXTS.get(client):
        if read_client(twin, cache)[0] != files:
            raise ValueError(f"{twin} has other texts than {client}")
    for name, rows in files.items():
        if name == "conditions":
            (OUTPUT / f"{client}-{name}.rs").write_text(rust_conditions(rows))
        else:
            write_rows(OUTPUT / f"{client}-{name}.tsv", rows)
    print(client, {name: len(rows) for name, rows in files.items()}, "left out:", len(left_out))
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "enchantments left out": left_out,
        "spells that the client does not have": absent_spells(tables, files["texts"]),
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
