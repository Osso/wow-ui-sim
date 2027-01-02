"""DB2 access and spell-description resolution for the classic data generators.

Tables come from https://wago.tools/db2 for one client build and are kept in a
cache directory given by the caller.
"""

import argparse
import ast
import csv
import hashlib
import math
import operator
import re
import urllib.request
from pathlib import Path

from spell_conditions import last_branches
from spell_durations import SpellDurations

# The Anniversary client is 1.15.9 and reads the Era files.
BUILDS = {
    "era": "1.15.9.70003",
    "wrath": "3.4.3.53788",
    "mists": "5.5.4.70268",
}

MODERN_BUILDS = {
    "retail": "12.1.5.70575",
    "ptr": "12.1.7.70493",
    "wowforever": "1.60.1.71619",
}

# Retail and PTR: the build of `data/blizzard/blizzard-ui-builds`. Forever: newer tables than its UI files and native lists,
# which are of 1.60.1.70707. See `docs/specs/forever-builds.md`.
MAINLINE_BUILDS = {
    "retail": "12.1.5.70783",
    "ptr": "12.1.7.70493",
    "wowforever": "1.60.1.71619",
}

# Clients with the talent trees and class trainers of Vanilla to Wrath.
TREE_CLIENTS = ("era", "wrath")

CATEGORY_HAS_PROGRESS_BAR = 1
MINING = 186

csv.field_size_limit(10**8)


# Season of Discovery content of the Era tables.
SEASONAL_LINES = {"Engraving", "Runes"}
FIRST_SEASONAL_SPELL = 100000


def is_seasonal(spell, line_name):
    return line_name in SEASONAL_LINES or spell >= FIRST_SEASONAL_SPELL


def race_mask(ability):
    """Races of a SkillLineAbility row; 0 is all."""
    mask = ability.get("RaceMask_0", ability.get("RaceMasks_0", ability.get("RaceMask", 0)))
    return max(int(mask), 0)


def table_file(cache, client, table, build=None):
    """The file of a table in the cache. Two builds of a client can share one cache."""
    return Path(cache) / f"{client}-{build or default_build(client)}-{table}.csv"


def default_build(client):
    return (BUILDS | MAINLINE_BUILDS)[client]


class Tables:
    """CSV tables of one build, downloaded on first use."""

    def __init__(self, client, cache, build=None):
        self.client = client
        self.build = build or default_build(client)
        self.cache = Path(cache)
        self.used = {}
        self._rows = {}

    def rows(self, table):
        if table not in self._rows:
            path = table_file(self.cache, self.client, table, self.build)
            if not path.exists():
                url = f"https://wago.tools/db2/{table}/csv?build={self.build}"
                request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim"})
                self.cache.mkdir(parents=True, exist_ok=True)
                path.write_bytes(urllib.request.urlopen(request, timeout=600).read())
            data = path.read_bytes()
            self.used[table] = hashlib.sha256(data).hexdigest()
            self._rows[table] = list(csv.DictReader(data.decode("utf-8").splitlines(True)))
        return self._rows[table]

    def by_id(self, table, key="ID"):
        return {int(row[key]): row for row in self.rows(table)}

    def header(self, title):
        lines = [f"# {title}", f"# Client build {self.build}, https://wago.tools/db2"]
        lines += [f"# {name} sha256 {digest}" for name, digest in sorted(self.used.items())]
        return lines


def profession_categories(tables, skill_line):
    """IDs of all categories below the root categories of a profession."""
    rows = tables.by_id("TradeSkillCategory")

    def root(row):
        parent = int(row["ParentTradeSkillCategoryID"])
        return root(rows[parent]) if parent else row

    return [category for category, row in rows.items() if int(root(row)["SkillLineID"]) == skill_line]


def category_rows(tables, category_ids):
    """`C` rows of the trade skill categories and their parents.

    Columns: ID, parent, order, name, skill line, progress bar (bit 1 of `Flags`: 1 or 0).
    Era, Anniversary and Wrath have no category table; their recipes have the category 0.
    """
    wanted = set()
    for category in category_ids:
        while category and category not in wanted:
            wanted.add(category)
            category = int(tables.by_id("TradeSkillCategory")[category]["ParentTradeSkillCategoryID"])
    for category in sorted(wanted):
        row = tables.by_id("TradeSkillCategory")[category]
        fields = [category, row["ParentTradeSkillCategoryID"], row["OrderIndex"], row["Name_lang"]]
        fields += [row["SkillLineID"], int(row["Flags"]) & CATEGORY_HAS_PROGRESS_BAR]
        yield "\t".join(["C", *map(str, fields)])


OPERATORS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    # VERIFIED on Mists, INFERRED on the others (answer 366, d): a division by 0 is 0.
    ast.Div: lambda left, right: left / right if right else 0,
    ast.Mod: lambda left, right: math.fmod(left, right) if right else 0,
    ast.Pow: operator.pow,
}
# The functions of `${...}`; `ExpressionFunction` of the resolver has the same list. VERIFIED (clean room answer 366, d):
# the client also has `basehp` and `basemp`, which no text here uses.
FUNCTIONS = {
    "abs": abs,
    "floor": math.floor,
    "ceil": math.ceil,
    "min": min,
    "max": max,
    "clamp": lambda value, low, high: min(max(value, low), high),
    "gt": lambda left, right: int(left > right),
    "lt": lambda left, right: int(left < right),
    "gte": lambda left, right: int(left >= right),
    "lte": lambda left, right: int(left <= right),
    "eq": lambda left, right: int(abs(left - right) < 0.0001),
    "cond": lambda test, yes, no: yes if test else no,
}


def without_extra_bracket(expression):
    """The text in front of a `)` that closes nothing. VERIFIED on Retail, PTR, Forever and Mists (answer 442, f1): the
    client drops the rest without an error. ASSUMPTION on the other clients."""
    depth = 0
    for place, letter in enumerate(expression):
        depth += {"(": 1, ")": -1}.get(letter, 0)
        if depth < 0:
            return expression[:place]
    return expression


def arithmetic(expression, precision=lambda value: value):
    """Evaluate the `${...}` arithmetic of a spell description. `precision` rounds each step."""

    def walk(node):
        if isinstance(node, ast.Constant):
            return precision(node.value)
        if isinstance(node, ast.BinOp):
            return precision(OPERATORS[type(node.op)](walk(node.left), walk(node.right)))
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -walk(node.operand)
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
            return precision(FUNCTIONS[node.func.id](*map(walk, node.args)))
        raise ValueError(expression)

    return walk(ast.parse(expression.strip().replace("^", "**"), mode="eval").body)


def number(value):
    value = abs(round(value, 2))
    return str(int(value)) if value == int(value) else str(value)


def cache_argument(description):
    """The cache folder, the only argument of a generator."""
    parser = argparse.ArgumentParser(
        description=description, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("cache", help="folder of the DB2 tables")
    return parser.parse_args().cache


# A value in `${...}`, and the characters behind it that have no effect.
IGNORED = re.compile(r"(\$(?:[*/]\d+;)?\d*(?:[huniHUNI](?=[1-9])|[A-Za-z]+\d*(?=[~$<])))[^ ,()\[\]^*/%+\-#]+")


def own_rows(tables, table):
    """The rows for no special difficulty, by spell."""
    return {int(row["SpellID"]): row for row in tables.rows(table) if row["DifficultyID"] == "0"}


def effect_counts(rows):
    """`{spell ID: size of its effect list}` of the `SpellEffect` rows of difficulty 0. A spell with
    rows of another difficulty only has 0."""
    counts = {}
    for row in rows:
        spell = int(row["SpellID"])
        size = int(row["EffectIndex"]) + 1 if row["DifficultyID"] == "0" else 0
        counts[spell] = max(counts.get(spell, 0), size)
    return counts


class SpellText:
    """Resolve spell description tokens from SpellEffect and related tables."""

    # After an index any text can follow, `$s1d6`; without one a letter makes another name, `$sp`.
    # The index of an amount can have two digits. UNKNOWN: a 0 after the other letters, so `$a0` stays.
    # VERIFIED (answer 394, 5): `$h`, `$u`, `$n` and `$i` have no index, so a digit behind them stays.
    # INFERRED (answer 460: the longest name of the client counts, and the rest is text): `$467350ds` is `$d` and an "s".
    INDEX = r"(?:(?<=d)(?=s(?![A-Za-z]))|((?<=[smoSMO])\d{1,2}|(?<![huniHUNI])[1-9])|(?<=[huniHUNI])(?![A-Za-z])|(?![A-Za-z0]))"
    TOKEN = re.compile(r"\$(?:([*/])(\d+);)?(\d*)([smoatdhnuxbSD])" + INDEX)

    EXPRESSION = re.compile(r"\$\{([^}]*)\}(?:\.(\d))?")
    PLURAL = re.compile(r"(?<![#\d])(\d+)([^0-9$]*?)\$[lL]([^:;]*):([^;]*);")
    GENDER = re.compile(r"\$[gG]([^:;]*):[^;]*;")

    def __init__(self, tables):
        self.spells = tables.by_id("Spell")
        self.radii = tables.by_id("SpellRadius")
        self.effects = {
            (int(row["SpellID"]), int(row["EffectIndex"])): row
            for row in tables.rows("SpellEffect")
            if row["DifficultyID"] == "0"
        }
        self.effect_counts = effect_counts(tables.rows("SpellEffect"))
        self.misc = own_rows(tables, "SpellMisc")
        self.durations = SpellDurations(tables, self.misc)
        options = own_rows(tables, "SpellAuraOptions")
        # The rows, the column, and the value of the client for a spell without a row (VERIFIED, answer 394, 5).
        self.counts = {
            "h": (options, "ProcChance", 101),
            "n": (options, "ProcCharges", 0),
            "u": (options, "CumulativeAura", 0),
            "proccooldown": (options, "ProcCategoryRecovery", 0),
        }

    def amount_place(self, spell, index):
        """The place, from 0, of the effect of `$s1`. VERIFIED on Retail, PTR, Mists and Forever (clean
        room answer 327, A), INFERRED on the other clients: `$s`, `$s0` and an index above the effects
        of the spell are the first effect."""
        place = max(int(index or 0) - 1, 0)
        return place if place < self.effect_counts.get(spell, 0) else 0

    def has_no_amount(self, spell, place):
        """Whether the client shows 0 because the spell does not have the effect (INFERRED, answer 327,
        A6). False for a spell that the tables do not have, or have for another difficulty only: its amount is
        not known."""
        return self.has_effects(spell) and (spell, place) not in self.effects

    def has_effects(self, spell):
        """Whether the effects of the spell are known. A spell can have none."""
        return spell in self.spells and self.effect_counts.get(spell) != 0

    def points(self, spell, index):
        effect = self.effects.get((spell, index))
        if effect is None:
            return None
        # Era, Anniversary and Mists have both columns; there the F column is empty.
        if "EffectBasePoints" not in effect:
            base = float(effect["EffectBasePointsF"])
            spread = abs(base) * float(effect["Variance"]) / 2
            return (base - spread, base + spread)
        base = float(effect["EffectBasePoints"])
        die = float(effect["EffectDieSides"])
        return (base + min(die, 1), base + die)

    def count(self, spell, code):
        """The number of `$h`, `$n`, `$u`, `$i` or `$v`, or the seconds of `$proccooldown`. A stored 0 stays 0."""
        rows, column, unset = self.counts[code]
        stored = int(rows[spell][column]) if spell in rows else unset
        return stored / 1000 if code == "proccooldown" else stored

    def value(self, spell, code, index):
        """One token value as (number for arithmetic, display text)."""
        if code in "sm":
            points = self.points(spell, index)
            if points is None:
                return None
            low, high = points
            text = number(low) if low == high or code == "m" else f"{number(low)} to {number(high)}"
            return (abs(low), text)
        if code == "d":
            if spell not in self.spells:
                return None
            return self.durations.milliseconds(spell) / 1000, self.durations.text(spell)
        if code in self.counts:
            if spell not in self.spells:
                return None
            # VERIFIED (answer 460, 2): only the text of `$proccooldown` is cut, not its value in `${...}`.
            count = abs(self.count(spell, code))
            return float(count), number(int(count))
        if code == "x":
            effect = self.effects.get((spell, index))
            return self._plain(float(effect["EffectChainTargets"])) if effect else None
        return self.effect_value(spell, code, index)

    def effect_value(self, spell, code, index):
        effect = self.effects.get((spell, index))
        if effect is None:
            return None
        period = float(effect["EffectAuraPeriod"]) / 1000
        if code == "b":
            return self._plain(float(effect["EffectPointsPerResource"]))
        if code == "t":
            return self._plain(period) if period else None
        if code == "a":
            radius = self.radii.get(int(effect["EffectRadiusIndex_0"]))
            return self._plain(float(radius["Radius"])) if radius else None
        if code == "o":
            points = self.points(spell, index)
            if not period or points is None:
                return None
            return self._plain(points[0] * max(self.durations.milliseconds(spell), 0) / 1000 / period)
        return None

    @staticmethod
    def _plain(value):
        return (abs(value), number(value))

    def token(self, spell, match, numeric):
        sign, factor, other, code, index = match.groups()
        code = code.lower()
        source = int(other or spell)
        place = self.amount_place(source, index) if code in "smo" else int(index or 1) - 1
        if code in "smo" and self.has_no_amount(source, place):
            return "0"
        found = self.value(source, code, place)
        if found is None:
            return match.group(0)
        value, text = found
        if factor:
            value = value / int(factor) if sign == "/" else value * int(factor)
            text = number(value)
        return str(value) if numeric else text

    def with_numbers(self, spell, body):
        """The body of a `${...}`. VERIFIED (answer 397): the characters behind a name have no effect, up to the end of
        the part, as in `${$u1+1}`, `${$w1~}` and `${$m2$*2}`."""
        body = IGNORED.sub(r"\1", body)
        return self.TOKEN.sub(lambda m: self.token(spell, m, True), body)

    def expression(self, spell, match):
        body = self.with_numbers(spell, match.group(1))
        try:
            return number(arithmetic(body))
        except (ValueError, SyntaxError, KeyError, ZeroDivisionError):
            return match.group(0)

    def resolve(self, spell, text):
        text = last_branches(text)
        text = self.EXPRESSION.sub(lambda m: self.expression(spell, m), text)
        text = self.TOKEN.sub(lambda m: self.token(spell, m, False), text)
        text = self.PLURAL.sub(self.plural, text)
        return self.GENDER.sub(r"\1", text)

    @staticmethod
    def plural(match):
        count, between, one, many = match.groups()
        return f"{count}{between}{one if count == '1' else many}"

    def description(self, spell):
        row = self.spells.get(spell)
        if row is None:
            return ""
        text = self.resolve(spell, row["Description_lang"]).strip()
        return text.replace("\r", "").replace("\t", " ").replace("\n", "\\n")
