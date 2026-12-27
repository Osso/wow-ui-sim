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
"${1234}" is an amount of 1000 or more and "${280:360}" a range: the client writes them with its
settings, see src/spell_description_resolver/amount_text.rs.
"""

import argparse
import collections
import contextlib
import json
import math
import re
from pathlib import Path

from classic_db2 import FUNCTIONS, SpellText, Tables, arithmetic, number, strip_conditionals
from gen_item_use import CLIENTS, effect_build
from spell_amounts import CLIENTS as LEVEL_CLIENTS
from raw_spell_texts import raw_texts, replaced_texts
from spell_amounts import EXTRA_TICK, POWER_COEFFICIENTS, SpellAmounts, has, single
from spell_conditions import MARK, Variables, mark_conditions, variants

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/item_effect_texts"
ROW = re.compile(r"^\s*\((\d+), (\d+), (-?\d+), (-?\d+), (\d+)\)", re.M)
LEARN = 6
# SpellEffect.Effect: create item, create trade skill item, craft item.
CREATES_ITEM = {"24", "157", "288"}
# VERIFIED (answers 317, 319): the period in milliseconds of `$o` and `$t` for a row without one, on Retail, Forever
# and Mists. INFERRED on the other clients.
MODERN_CLIENTS = {"retail", "ptr", "wowforever"}
DEFAULT_PERIODS = {True: 5200, False: 5000}
# VERIFIED (answer 360, c): `$s` and `$o` with a spread show the average. On PTR and Forever a setting selects
# it, so their texts keep both limits.
AVERAGE_CLIENTS = {"retail"}
# VERIFIED on Retail (answer 320): the types whose limits stay exact.
EXACT_EFFECTS, EXACT_AURAS = {"915"}, {"2342"}
AMOUNTS = set("smoSMO")
# UNKNOWN: the mastery of the player. Such an amount is 0 in the tables; the variables of the spell name it.
MASTERY_AMOUNT = "amount from the mastery of the player"
# A token of a raw text that needs the row of an effect: an amount, an amount of an aura or, on Forever, a period.
RAW_AMOUNT = re.compile(r"\$(\d*)(signw|[smoSMOwWt])(\d{0,2})")
# An amount that depends on the player or on the item: see spell_amounts.py.
LEVEL_AMOUNT = r"\$#\d+[smoSMO]"
# The attack power, the spell power, the agility, the stamina or the level in `${...}`; the resolver has the value.
POWER = r"\$(?:RAP|AP|ap|SP(?:FR|FI|[HNSA])?|sp|AGI|STA|pl)(?![A-Za-z0-9])"
# A function in `${...}`, in a text of the client with a `$` and also in upper case.
FUNCTION = rf"(?:{'|'.join(FUNCTIONS)})(?=\()"
CLIENT_FUNCTION = re.compile(rf"\$({FUNCTION})", re.I)
# INFERRED from the strings SPELL_DURATION_UNTIL_CANCELLED of each client: `$d` of a spell whose duration is -1.
UNTIL_CANCELLED = {client: "until canceled" for client in LEVEL_CLIENTS} | {"mists": "until cancelled"}
# The start of a condition that the resolver tests: see spell_conditions.py.
TESTED = r"\$#\?[as\d&|!]+"
MARKED = re.compile(
    rf"\$z|{TESTED}|\$@spell(?:name|icon)\d+|{LEVEL_AMOUNT}|\$\{{\d+:\d+\}}"
    rf"|\$\{{(?:[-+*/(),. \d\[\]]|{FUNCTION}|{LEVEL_AMOUNT}|{POWER}|{TESTED})+\}}(?:\.\d)?"
)
LATER = re.compile(rf"{LEVEL_AMOUNT}|{POWER}")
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
        r"\$(?:([*/])(\d+);)?(\d*)([smoatdhnuxbqeirSDMAOTU])" + SpellText.INDEX
    )
    REFERENCE = re.compile(r"\$@spelldesc(\d+)")
    # INFERRED: the spell in `$104316lWild Imp:Wild Imps;` has no effect on the plural.
    PLURAL_SPELL = re.compile(r"\$\d+(?=[lL][^:;$]*:[^;]*;)")

    def __init__(self, tables):
        super().__init__(tables)
        self.tables = tables
        self.doubts = set()
        self.depth = 0
        self.default_period = DEFAULT_PERIODS[tables.client in MODERN_CLIENTS]
        self.shows_average = tables.client in AVERAGE_CLIENTS
        has_levels = tables.client in LEVEL_CLIENTS
        self.level_amounts = SpellAmounts(self, tables, is_exact) if has_levels else None
        self.has_conditions = has_levels
        if has_levels:
            self.variables = Variables(tables)
            self.targets = {
                int(row["SpellID"]): row
                for row in tables.rows("SpellTargetRestrictions")
                if row["DifficultyID"] == "0"
            }
            self.ranges = tables.by_id("SpellRange")

    def exact_points(self, spell, index):
        """The limits before the client rounds them, in 32 bits."""
        points = super().points(spell, index)
        effect = self.effects.get((spell, index))
        if points is None or "EffectBasePoints" in effect:
            return points
        base = single(float(effect["EffectBasePointsF"]))
        half = single(single(single(float(effect["Variance"])) * base) * 0.5)
        return single(base - half), single(base + half)

    def points(self, spell, index):
        """VERIFIED on Retail and Forever (answer 320): the client rounds both limits, an exact .5
        to the even number, unless the effect type, the aura type or a coefficient prevents it."""
        limits = self.exact_points(spell, index)
        effect = self.effects.get((spell, index))
        if limits is None or is_exact(effect):
            return limits
        if float(effect.get("Coefficient") or 0):
            return limits
        return tuple(float(round(limit)) for limit in limits)

    def period(self, spell, index):
        """Milliseconds. VERIFIED (answer 319): `$t` and `$o` have the same default."""
        return float(self.effects[(spell, index)]["EffectAuraPeriod"]) or self.default_period

    def total(self, spell, index):
        """VERIFIED (answer 323): the limits of `$o` are the rounded limits of `$s` by the ticks. The
        ticks are not whole, and all steps are in 32 bits. 25 ticks of 2.8 are 75 (spell 371546)."""
        points, duration = self.points(spell, index), self.duration(spell)
        if points is None or duration is None:
            return None
        ticks = self.ticks(spell, index)
        return tuple(single(ticks * single(limit)) for limit in points)

    def ticks(self, spell, index):
        """VERIFIED on Forever, INFERRED on Retail, PTR and Mists (answer 355, 3a): an attribute adds one."""
        extra = self.level_amounts is not None and has(self.misc.get(spell), EXTRA_TICK)
        return single(self.duration(spell) / self.period(spell, index) + extra)

    def value(self, spell, code, index):
        if code in "ir":
            return self.target_value(spell, code)
        found = super().value(spell, code, index)
        if code == "d" and found is not None and self.duration(spell) <= 0:
            self.doubts.add("no duration")
        return found

    def target_value(self, spell, code):
        """`$i` is the largest number of targets and `$r` the largest range."""
        if self.level_amounts is None:
            return None
        if code == "i":
            row, column = self.targets.get(spell), "MaxTargets"
        else:
            misc = self.misc.get(spell)
            row, column = self.ranges.get(int(misc["RangeIndex"])) if misc else None, "RangeMax_0"
        return self._plain(float(row[column])) if row and float(row[column]) else None

    def radius(self, effect, columns):
        """INFERRED from the rows: `$a` is the first radius and `$A` the second. A spell with only one of
        them has it for both letters: 596 says "$a1 yards" and has only the second."""
        for column in columns:
            if row := self.radii.get(int(effect[column])):
                return self._plain(float(row["Radius"]))
        return None

    def amount(self, spell, code, index):
        """The limits of `$s`, `$m`, `$M` or `$o`, before a factor. VERIFIED (answer 327, D): the client
        prints an amount of 0."""
        if self.has_no_amount(spell, index):
            return 0.0, 0.0
        limits = (self.total if code in "oO" else self.points)(spell, index)
        if limits is None:
            return None
        limits = {"m": limits[:1] * 2, "M": limits[1:] * 2}.get(code, limits)
        effect = self.effects[(spell, index)]
        scales = float(effect.get("Coefficient") or 0) or float(effect["EffectRealPointsPerLevel"])
        if scales and self.level_amounts is None:
            self.doubts.add("amount scales with a level")
        elif self.level_amounts is None and sum(limits) == 0 and any(float(effect.get(name) or 0) for name in POWER_COEFFICIENTS):
            # INFERRED (rule of this tool): the 0 is only the base. The part of the spell power or the attack power is missing.
            self.doubts.add("amount from the power of the player only")
        return limits

    def period_or_radius_effect(self, spell, index):
        """INFERRED: an index above the effects of the spell is the first effect, as for an amount (answer 327, A5)."""
        place = index if index < self.effect_counts.get(spell, 0) else 0
        return self.effects.get((spell, place))

    def effect_value(self, spell, code, index):
        if code in "ta":
            effect = self.period_or_radius_effect(spell, index)
        else:
            effect = self.effects.get((spell, index))
        if effect and code == "q":
            return self._plain(float(effect["EffectMiscValue_0"]))
        if effect and code == "t":
            seconds = self.period(spell, int(effect["EffectIndex"])) / 1000
            return (seconds, period_text(seconds))
        if effect and code == "a" and self.level_amounts:
            return self.radius(effect, ("EffectRadiusIndex_0", "EffectRadiusIndex_1"))
        if effect and code == "e":
            return self._plain(float(effect["EffectAmplitude"]))
        return super().effect_value(spell, code, index)

    def token(self, spell, match, numeric):
        """VERIFIED (answer 323): the factor changes both limits. The number for `${...}` is their
        average, with its sign and its fraction (answer 320)."""
        sign, factor, other, code, index = match.groups()
        if code == "A" and self.level_amounts:
            effect = self.period_or_radius_effect(int(other or spell), int(index or 1) - 1)
            found = self.radius(effect, ("EffectRadiusIndex_1", "EffectRadiusIndex_0")) if effect else None
            return found[1] if found else match[0]
        if code in "dD" and not numeric and self.duration(int(other or spell)) == -1 and self.level_amounts:
            return UNTIL_CANCELLED[self.tables.client]
        if code not in AMOUNTS:
            return super().token(spell, match, numeric)
        source = int(other or spell)
        place = self.amount_place(source, index)
        if number := self.level_amount(source, code, place):
            if factor:
                # No client has such a text, so the simulator has no mark for it.
                self.doubts.add("factor of an amount that depends on a level")
            return f"$#{number}{code}"
        limits = self.amount(source, code, place)
        if limits is None:
            return match[0]
        scale = single(1 / int(factor)) if sign == "/" else int(factor or 1)
        low, high = (single(limit * scale) for limit in limits)
        if numeric:
            return str((low + high) / 2)
        return grouped(self.amount_text(code, low, high))

    def level_amount(self, spell, code, index):
        """The number of the row of an amount that depends on a level."""
        points = self.points(spell, index)
        if self.level_amounts is None or points is None:
            return None
        ticks = None
        if code in "oO":
            if self.duration(spell) is None:
                return None
            ticks = f"{self.ticks(spell, index):.9g}"
        try:
            return self.level_amounts.number(spell, index, points, ticks, code)
        except LookupError as error:
            self.doubts.add(str(error))
            return None

    def keep_raw_amounts(self, texts):
        """The rows for the effects that `texts` name. An effect without a known amount has no row."""
        letters = collections.defaultdict(set)
        for spell, text in texts:
            for other, code, index in RAW_AMOUNT.findall(text):
                source = int(other or spell)
                letters[(source, self.amount_place(source, index))].add(code)
        for (spell, index), codes in letters.items():
            with contextlib.suppress(LookupError):
                self.keep_raw_amount(spell, index, codes)

    def keep_raw_amount(self, spell, index, codes):
        if self.has_no_amount(spell, index):
            self.level_amounts.keep_effect(spell, index, None, {"ticks": 1 if codes & {"o", "O"} else None})
        elif (points := self.points(spell, index)) is not None:
            added = {}
            if codes & {"o", "O"} and (self.duration(spell) or 0) > 0:
                added["ticks"] = f"{self.ticks(spell, index):.9g}"
            if "t" in codes and self.tables.client == "wowforever":
                added["period"] = f"{self.period(spell, index) / 1000:g}"
            self.level_amounts.keep_effect(spell, index, points, added)

    def amount_text(self, code, low, high):
        """VERIFIED (answers 320, 323): `$s` moves a maximum that is not whole up to the next whole
        number, and then all numbers are cut. `$S` shows such an average with one decimal."""
        if code == "S" and not (is_whole(low) and is_whole(high)):
            return f"{abs(low + high) / 2:.1f}"
        if low == high:
            return str(whole(low))
        if code == "s":
            high = high if is_whole(high) else math.ceil(high)
        if self.shows_average:
            return str(whole((low + high) / 2))
        return marked(f"{whole(low)}:{whole(high)}")

    def resolve(self, spell, text):
        if self.level_amounts:
            text = self.variables.expand(spell, text)
        text = mark_conditions(text) if self.has_conditions else strip_conditionals(text)
        if self.depth < 4:
            self.depth += 1
            text = self.REFERENCE.sub(lambda m: self.description(int(m[1])) or m[0], text)
            self.depth -= 1
        text = super().resolve(spell, self.PLURAL_SPELL.sub("$", text))
        # INFERRED: two plurals behind one number both use it.
        while (replaced := self.PLURAL.sub(self.plural, text)) != text:
            text = replaced
        return text

    def expression(self, spell, match):
        """VERIFIED (answers 317, 319): in 32 bits. Below 1000 `${...}.2` has two decimals and
        `${...}` is a whole number; from 1000 the fraction is cut."""
        body = CLIENT_FUNCTION.sub(lambda m: m[1].lower(), match[1])
        has_function = body != match[1]
        if self.level_amounts and has_function and "mastery" in self.variables.texts.get(spell, "").lower():
            self.doubts.add(MASTERY_AMOUNT)
        body = self.TOKEN.sub(lambda m: self.token(spell, m, True), body)
        if LATER.search(body) or MARK in body:
            if not is_arithmetic(body):
                self.doubts.add("${expression}")
                return match[0]
            return f"${{{body}}}" + (f".{match[2]}" if match[2] else "")
        try:
            result = arithmetic(body, single)
        except (ValueError, SyntaxError, KeyError, ZeroDivisionError):
            return match[0]
        return marked(int(result)) if result >= 1000 else f"{result:.{match[2] or 0}f}"

    def certain_text(self, spell):
        """The text and the reason why it is left out; one of them is empty. A text whose other
        branches are not certain has the last branches only, but not if a function then hides the missing
        mastery (Rip, 1079)."""
        self.has_conditions = self.level_amounts is not None
        text, reason = self.read_text(spell)
        if reason and self.has_conditions:
            self.has_conditions = False
            needs_mastery = reason == MASTERY_AMOUNT
            text, reason = self.read_text(spell)
            if needs_mastery and re.search(FUNCTION, text):
                return "", MASTERY_AMOUNT
        return text, reason

    def read_text(self, spell):
        self.doubts = set()
        text = one_line(self.description(spell).replace("\\n", " "))
        raw = MARKED.sub("", text)
        if "$" in raw:
            return "", raw_part(raw)
        if self.doubts:
            return "", min(self.doubts)
        return text, "" if text else "empty"


def is_arithmetic(body):
    """Whether the resolver can calculate `body` with each branch, tested with 1 for each amount."""
    try:
        for variant in variants(LATER.sub("1", body)):
            arithmetic(variant)
    except (ValueError, SyntaxError, KeyError, ZeroDivisionError):
        return False
    return True


def is_exact(effect):
    return effect["Effect"] in EXACT_EFFECTS or effect["EffectAura"] in EXACT_AURAS


def whole(value):
    """VERIFIED (answer 319): cut, but less than 0.001 below a whole number gives that number."""
    size = single(abs(value))
    above = math.ceil(size)
    return above if above - size < 0.001 else int(size)


def is_whole(value):
    return abs(single(value) - round(value)) < 0.001


def period_text(seconds):
    """VERIFIED (answer 319): one decimal if the time is not whole in its largest unit."""
    unit = max(unit for unit in (1, 60, 3600, 86400) if unit == 1 or seconds >= unit)
    return f"{seconds:.{0 if seconds / unit % 1 < 0.01 else 1}f}"


def marked(value):
    return f"${{{value}}}"


def grouped(text):
    """Mark a number of 1000 or more; its fraction is cut."""
    is_large = re.fullmatch(r"\d+(\.\d+)?", text) and float(text) >= 1000
    return marked(int(float(text))) if is_large else text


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
    text = EffectText(tables)
    if text.level_amounts:
        spells.update(replaced_texts(tables))
    texts = list(spell_rows(text, spells, left_out))
    learned = list(learn_rows(tables, taught))
    write_rows(OUTPUT / f"{client}-spells.tsv", texts)
    write_rows(OUTPUT / f"{client}-learn.tsv", learned)
    if text.level_amounts:
        text.keep_raw_amounts(raw_texts(tables, {row[0] for row in texts}))
        text.level_amounts.write(OUTPUT, [row[2] for row in texts])
    print(client, tables.build, len(texts), "spells,", len(learned), "items", dict(left_out))
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "spells": len(texts),
        "learn items": len(learned),
        "effects of raw texts": len(text.level_amounts.effect_rows) if text.level_amounts else 0,
        "spells left out": dict(left_out.most_common()),
        "sha256": dict(sorted(tables.used.items())),
        "game tables": text.level_amounts.sources if text.level_amounts else {},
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
