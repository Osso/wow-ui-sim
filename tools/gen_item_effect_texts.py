#!/usr/bin/env python3
"""Generate the texts of the item effects of each client for the item tooltip.

Usage: python3 tools/gen_item_effect_texts.py CACHE_DIR [CLIENT...]

CACHE_DIR keeps the downloaded DB2 tables. The build is the one of
crates/sim-data-profile/data/item_effects_<client>.rs. Era and Anniversary share the Era files.

data/item_effect_texts/<client>-spells.tsv: spell ID, flag, description of each spell of an item
effect. The flag "h" hides the total cooldown (attribute 6 bit 0).
data/item_effect_texts/<client>-learn.tsv: item ID, flag, item description of each item that
teaches a spell. The flag "c" marks a taught spell that creates an item.
Both are sorted by ID, and a line break in a text is a space. A text whose amounts are not known
is left out: provenance.json counts these spells by reason. "$z", the home of the player, stays.
"""

import argparse
import collections
import json
import re
from pathlib import Path

from classic_db2 import SpellText, Tables, arithmetic, number, strip_conditionals
from gen_item_use import CLIENTS, effect_build

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/item_effect_texts"
ROW = re.compile(r"^\s*\((\d+), (\d+), (-?\d+), (-?\d+), (\d+)\)", re.M)
LEARN = 6
# SpellEffect.Effect: create item, create trade skill item, craft item.
CREATES_ITEM = {"24", "157", "288"}
FOOD_AND_DRINK = {"84", "85"}
RAW_PARTS = (
    ("reference to another text", r"\$@"),
    ("$<variable>", r"\$<"),
    ("${expression}", r"\$\{"),
    ("$? condition", r"\$\?"),
    ("$l plural", r"\$[lL]"),
    ("value of the player", r"\$[A-Zpr][A-Za-z]"),
)


class NamedDurations(Tables):
    """The PTR export has no column names for SpellDuration. Its first column is Duration."""

    def rows(self, table):
        rows = super().rows(table)
        if table == "SpellDuration" and "Duration" not in rows[0]:
            for row in rows:
                row["Duration"] = row[list(row)[1]]
        return rows


class EffectText(SpellText):
    """SpellText for item effects. `doubts` has the reasons why the last text is not certain."""

    TOKEN = re.compile(
        r"\$(?:([*/])(\d+);)?(\d*)([smoatdhnuxbqeSDMAoOTU])([1-9])?(?![A-Za-z])"
    )
    REFERENCE = re.compile(r"\$@spelldesc(\d+)")
    EXPRESSION = re.compile(r"\$\{([^}]*)\}(?:\.(\d))?")

    def __init__(self, tables):
        super().__init__(tables)
        self.doubts = set()
        self.depth = 0
        for effect in self.effects.values():
            # INFERRED: food and drink without a period give their amount each 5 seconds.
            if effect["EffectAura"] in FOOD_AND_DRINK and not float(effect["EffectAuraPeriod"]):
                effect["EffectAuraPeriod"] = "5000"

    def points(self, spell, index):
        """INFERRED: the limits of a spread are whole numbers."""
        points = super().points(spell, index)
        if points is None or points[0] == points[1]:
            return points
        return tuple(float(round(limit)) for limit in points)

    def value(self, spell, code, index):
        found = super().value(spell, code, index)
        if code in "smo" and found is not None:
            effect = self.effects[(spell, index)]
            if float(effect.get("Coefficient") or 0) or float(effect["EffectRealPointsPerLevel"]):
                self.doubts.add("amount scales with a level")
            elif found[0] == 0:
                self.doubts.add("amount of 0")
        if code == "d" and found is not None and self.duration(spell) <= 0:
            self.doubts.add("no duration")
        if code == "o" and found is not None:
            # INFERRED: a total is a whole number, as in the Forever texts.
            return self._plain(float(round(found[0])))
        return found

    def effect_value(self, spell, code, index):
        effect = self.effects.get((spell, index))
        if effect and code == "q":
            return self._plain(float(effect["EffectMiscValue_0"]))
        if effect and code == "e":
            return self._plain(float(effect["EffectAmplitude"]))
        return super().effect_value(spell, code, index)

    def token(self, spell, match, numeric):
        if match[4] != "M":
            return super().token(spell, match, numeric)
        sign, factor, other, _, index = match.groups()
        source, index = int(other or spell), int(index or 1) - 1
        if self.value(source, "m", index) is None:
            return match[0]
        high = self.points(source, index)[1]
        if factor:
            high = high / int(factor) if sign == "/" else high * int(factor)
        return str(abs(high)) if numeric else number(high)

    def resolve(self, spell, text):
        text = strip_conditionals(text)
        if self.depth < 4:
            self.depth += 1
            text = self.REFERENCE.sub(lambda m: self.description(int(m[1])) or m[0], text)
            self.depth -= 1
        text = self.EXPRESSION.sub(lambda m: self.expression(spell, m), text)
        return super().resolve(spell, text)

    def expression(self, spell, match):
        """INFERRED: `${...}.2` has at most two decimals, and `${...}` is a whole number."""
        body = self.TOKEN.sub(lambda m: self.token(spell, m, True), match[1])
        try:
            return number(round(float(arithmetic(body)), int(match[2] or 0)))
        except (ValueError, SyntaxError, KeyError, ZeroDivisionError):
            return match[0]

    def certain_text(self, spell):
        """The text and the reason why it is left out; one of them is empty."""
        self.doubts = set()
        text = one_line(self.description(spell).replace("\\n", " "))
        raw = text.replace("$z", "")
        if "$" in raw:
            return "", raw_part(raw)
        if self.doubts:
            return "", min(self.doubts)
        return text, "" if text else "empty"


def one_line(text):
    return " ".join(text.split())


def raw_part(text):
    """The kind of the first part of `text` that is not resolved."""
    for name, pattern in RAW_PARTS:
        if re.search(pattern, text):
            return name
    token = re.search(r"\$(?:[*/]\d+;)?\d*([A-Za-z])", text)
    return f"${token[1]}" if token else "other"


def write_rows(path, rows):
    path.write_text("".join(f"{key}\t{flag}\t{text}\n" for key, flag, text in rows))


def spell_rows(text, spells, left_out):
    for spell in sorted(spells):
        if spell not in text.spells:
            left_out["no spell row"] += 1
            continue
        description, reason = text.certain_text(spell)
        if reason:
            left_out[reason] += 1
            continue
        misc = text.misc.get(spell)
        yield spell, "h" if misc and int(misc["Attributes_6"]) & 1 else "", description


def learn_rows(tables, taught):
    creators = {
        int(row["SpellID"]) for row in tables.rows("SpellEffect") if row["Effect"] in CREATES_ITEM
    }
    descriptions = {int(row["ID"]): row["Description_lang"] for row in tables.rows("ItemSparse")}
    for item, spell in sorted(taught.items()):
        text = one_line(descriptions.get(item, ""))
        if text and "$" not in text:
            yield item, "c" if spell in creators else "", text


def write_client(client, cache):
    tables = NamedDurations(client, cache, effect_build(client))
    source = (ROOT / f"crates/sim-data-profile/data/item_effects_{client}.rs").read_text()
    effects = [tuple(map(int, row)) for row in ROW.findall(source)]
    spells = {spell for _, _, spell, trigger, _ in effects if trigger != LEARN and spell > 0}
    taught = {}
    for item, effect, spell, trigger, slot in sorted(effects, key=lambda row: (row[0], row[4], row[1])):
        if trigger == LEARN:
            taught.setdefault(item, spell)
    left_out = collections.Counter()
    texts = list(spell_rows(EffectText(tables), spells, left_out))
    learned = list(learn_rows(tables, taught))
    write_rows(OUTPUT / f"{client}-spells.tsv", texts)
    write_rows(OUTPUT / f"{client}-learn.tsv", learned)
    print(client, tables.build, len(texts), "spells,", len(learned), "items", dict(left_out))
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "spells": len(texts),
        "learn items": len(learned),
        "spells left out": dict(left_out.most_common()),
        "sha256": dict(sorted(tables.used.items())),
    }


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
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
