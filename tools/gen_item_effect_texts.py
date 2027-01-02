#!/usr/bin/env python3
"""Generate the spell texts of each client: the item effects, the spellbooks and the other texts that the shared
Retail extract does not have or has with other words.

Usage: python3 tools/gen_item_effect_texts.py CACHE_DIR [CLIENT...]

CACHE_DIR keeps the downloaded DB2 tables. The build is the newer one of
crates/sim-data-profile/data/blizzard/item_effects_<client>.rs and spells_<client>.provenance.json. Era and Anniversary share the Era files.

data/blizzard/item_effect_texts/<client>-spells.tsv: spell ID, flag, description of each spell of an item
effect, of the spellbook of each class, of its glyphs and of the pets. The flag "h" hides the total cooldown (attribute 6 bit 0).
data/blizzard/item_effect_texts/<client>-learn.tsv: item ID, flag, item description of each item that
teaches a spell. The flag "c" marks a taught spell that creates an item.
Both are sorted by ID. A text keeps its line breaks (CR LF or LF) and spaces: a line without a tab belongs to the
row before it. A text whose amounts are not known is left out: provenance.json counts these spells by reason, and names
those of a spellbook. "$z", the home of the player, stays.
data/blizzard/item_effect_texts/<client>-talent-points.tsv: the amounts by the rank of a talent, see talent_points.py.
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

from classic_db2 import FUNCTIONS, SpellText, Tables, arithmetic, number, own_rows, without_extra_bracket
from duration_changes import DURATION, PERIOD, DurationChanges
from gen_item_use import CLIENTS, effect_build
from raw_spell_texts import (
    OTHER_TEXT, aura_texts, book_spells, client_names, flyout_spells, glyph_spells, linked_trainer_spells, pet_spells, raw_texts,
    replaced_texts, seeded_auras, shared_spells, spells_of_trait_texts, talent_spells, trainer_spells,
    unread_texts
)
from spell_amounts import AURA_EFFECTS, EXTRA_TICK, MODERN_CLIENTS, SpellAmounts
from spell_areas import SpellAreas
from spell_conditions import MARK, UNDEFINED, Variables, branch_end, last_branches, mark_conditions, variants
from spell_durations import has, single
from spell_enchants import READ_ENCHANT, keep_enchants
from talent_points import CLIENTS as TALENT_CLIENTS, changeable_effects, changes, point_rows

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/blizzard/item_effect_texts"
# A token of a spell in the name of an enchantment (answer 660).
ENCHANTMENT_TOKEN = re.compile(r"\$(?:spell|\d+)@spelldesc\d+|\$\d+[A-Za-z]+\d*")
NAME_TEXT = re.compile(r"@spelldesc(\d+)")
ROW = re.compile(r"^\s*\((\d+), (\d+), (-?\d+), (-?\d+), (\d+)\)", re.M)
LEARN = 6
# SpellEffect.Effect: create item, create trade skill item, craft item.
CREATES_ITEM = {"24", "157", "288"}
# VERIFIED (answers 317, 319, 366): the period in milliseconds of `$o` and `$t` for a row without one, on Retail,
# Forever and Mists. INFERRED on the other clients, and for `$t` of an effect that the spell does not have.
DEFAULT_PERIODS = {True: 5200, False: 5000}
# VERIFIED (answer 360, c): `$s` and `$o` with a spread show the average. On PTR and Forever a setting selects
# it, so their texts keep both limits.
AVERAGE_CLIENTS = {"retail"}
# VERIFIED on Retail (answer 320): the types whose limits stay exact.
EXACT_EFFECTS, EXACT_AURAS = {"915"}, {"2342"}
# VERIFIED (answer 376): the clients with a text for `$@garrabdesc`.
GARRISON_CLIENTS = {"retail", "ptr", "wowforever"}
AMOUNTS = set("smoSMO")
# VERIFIED (answer 366, f): the tokens, also in upper case, whose number selects the form of `$l`.
NUMBERS = set("mosrxhnbuviq")
# Stands for a number that only the simulator has.
LATER_NUMBER = None
RADII = {"a", "A", "rad", "RAD"}
# A token of a raw text that needs the row of an effect: an amount, an amount of an aura, a period, a radius or a number
# of targets.
RAW_AMOUNT = re.compile(r"\$(?:[*/]\d+;)?(\d*)(signw|rad|RAD|[smSMwW]|o(?!w)|O(?!W)|bc|[taAfFxe](?![A-Za-z]))(\d{0,2})")
# `$h`, `$n`, `$u` and `$i`: a value of the spell, without an effect index.
RAW_COUNT = re.compile(r"\$(?:[*/]\d+;)?(\d*)(proccooldown|[hnuivHNUIV])(?![A-Za-z])")
RAW_DURATION = re.compile(r"\$(?:[*/]\d+;)?(\d*)[dD](?![A-Za-z0])")
# VERIFIED (answer 394, 5): `$h.1` has one decimal.
DECIMALS = re.compile(r"\.(\d)")
# VERIFIED on Retail, PTR, Forever and Mists (answer 442, d): `$sw2` is the value of `$s2`, without weapon damage.
WEAPON_FLAG = re.compile(r"(\$(?:[*/]\d+;)?\d*s)w(?![A-Za-z])")
AURA_AMOUNT = re.compile(r"\$(\d*)w(?=\d|\b)")
# A token of another spell, `$12s1` or `$/10;12s1`.
OTHER_SPELL = re.compile(r"\$((?:[*/]\d+;)?)(\d+)(?=[A-Za-z])")
# An amount that the rank of a talent changes, `$#=378285s2;`. The written text has the token `$378285s2`.
# So is a duration that the player changes, `$#=774d;`.
CHANGED = r"\d+(?:[smoSMO]\d+|d)"
TALENT_AMOUNT = rf"\$#=({CHANGED});"
TALENT_TOKEN = re.compile(rf"\${CHANGED}")
# The tokens of a written text whose values need a row.
KEPT_TOKEN = re.compile(rf"{TALENT_TOKEN.pattern}|{READ_ENCHANT}")
# An amount that depends on the player or on the item: see spell_amounts.py.
LEVEL_AMOUNT = rf"(?:\$(?:[*/]\d+;)?#\d+[smoSMO]|\$#={CHANGED};)"
# The damage or the delay of a weapon: `weapon_values.rs` has the value.
WEAPON = r"(?:[mor]w[bs]?|[MOR]W[BS]?)"
WEAPON_TOKEN = re.compile(rf"\${WEAPON}(?![A-Za-z0-9])")
# Only Forever texts: a resistance, the rank of a skill line (`$sk43`), its modifier (`$skm43`), and the share of a
# glancing blow that stays against a target with more defense (`$sgp43:5`).
DEFENSES = r"(?:R(?:A|FR?|N|S)|skm?\d+|sgp\d+:\d+)"
# The attack power, the spell power, the attributes, the maximum health, the level or a value of a weapon in `${...}`;
# the resolver has the value.
POWER = rf"\$(?:@versadmg(?!red)|@(?:[ac]dataelem|traitentryrank)\d+|[RO]?AP|[ro]?ap|apm|SP(?:FR|FI|[HNSA])?|sp|AGI|agi|STA|sta|STR|str|INT|int|SPI|spi|MHP|mhp|pctH|mas|mastery|pl|PL|{DEFENSES}|{WEAPON})(?![A-Za-z0-9])"
# The simulator has the spirit of the player on these clients only.
SPIRIT = re.compile(r"\$(?:SPI|spi)(?![A-Za-z0-9])")
SPIRIT_CLIENTS = {"wowforever", "wrath", "era"}
# A function in `${...}`, in a text of the client with a `$` and also in upper case.
FUNCTION = rf"(?:{'|'.join(FUNCTIONS)})(?=\()"
CLIENT_FUNCTION = re.compile(rf"\$({FUNCTION})", re.I)
# The names behind `$@` whose text depends on the player or is a mark: `references.rs` writes it (answer 376).
NAME = r"\$@(?:(?:spell(?:name|icon|tooltip)|[ac]dataelem)\d+|lootspec|class(?:spec)?|auracaster|expandkey(?=\[)|versadmg(?!red)|switch(?=<))"
# VERIFIED (answers 376, 383): another name fails in the client, and its text stays.
UNKNOWN_NAME = rf"\$@(?!{'|'.join(client_names())})"
FAILED = re.compile(rf"{UNKNOWN_NAME}|{UNDEFINED}")
# VERIFIED (answer 376): a text below this number of other texts is empty.
MAX_DEPTH = 50
# The start of a condition that the resolver tests: see spell_conditions.py.
TESTED = r"\$#\?[\w&|!()<>=.,]+"
# `$ghis:her;`: the resolver knows the sex of the player.
SEX = r"\$[gG][^:;$(]*:[^;$]*;"
# The primary stat, and the level limits for the expansion of the player. Also the resistances, the weapon skills and
# the level of the player outside `${...}`.
PLAYER_TOKEN = rf"\$(?:\d*(?:pri|ctrm(?:in|ax)\d+)|{DEFENSES}|PL)(?![A-Za-z0-9])"
MARKED = re.compile(
    rf"\$z|{WEAPON_TOKEN.pattern}|\$l[^:;$]*:[^;$]*;|{SEX}|{TESTED}|{NAME}|\$@spelldesc\d+|{FAILED.pattern}|{READ_ENCHANT}|{PLAYER_TOKEN}|{LEVEL_AMOUNT}|\$\{{\d+:\d+\}}"
    rf"|\$\{{(?:[-+*/%^(),.\s\d\[\]]|{FUNCTION}|{LEVEL_AMOUNT}|{POWER}|{READ_ENCHANT}|{TESTED})+\}}(?:\.\d)?"
)
LATER = re.compile(rf"{LEVEL_AMOUNT}|{POWER}|{READ_ENCHANT}")
RAW_PARTS = (
    ("reference to another text", r"\$@"),
    ("$<variable>", r"\$<"),
    ("${expression}", r"\$\{"),
    ("$? condition", r"\$\?"),
    ("$l plural", r"\$[lL]"),
    ("value of the player", r"\$[A-Zpr][A-Za-z]"),
)


class NamedDurations(Tables):
    """The PTR export has no column names for SpellDuration. The order is INFERRED from the rows of Retail; column 2 is
    always 0."""

    def rows(self, table):
        rows = super().rows(table)
        if table == "SpellDuration" and "Duration" not in rows[0]:
            for row in rows:
                _, row["Duration"], _, row["MaxDuration"], row["DurationPerResource"] = list(row.values())
        return rows


class EffectText(SpellText):
    """SpellText for item effects. `doubts` has the reasons why the last text is not certain."""

    TOKEN = re.compile(
        r"\$(?:([*/])(\d+);)?(\d*)(proccooldown|procrppm|maxcast|rad|RAD|[smoatdhnuxbqeirfSDMAOTUFHNIR]|[vV](?![A-Za-z]))" + SpellText.INDEX
    )
    REFERENCE = re.compile(r"\$@spell(desc|aura)(\d+)")
    GARRISON_ABILITY = re.compile(r"\$@garrabdesc(\d+)")
    # VERIFIED (answer 366, f): the client ignores the spell in `$104316lWild Imp:Wild Imps;`.
    PLURAL_TOKEN = re.compile(r"\$\d*[lL]([^:;]*):([^;]*);")

    def __init__(self, tables):
        super().__init__(tables)
        self.tables = tables
        self.doubts = set()
        self.depth = 0
        self.areas = SpellAreas(tables)
        self.default_period = DEFAULT_PERIODS[tables.client in MODERN_CLIENTS]
        self.shows_average = tables.client in AVERAGE_CLIENTS
        self.level_amounts = SpellAmounts(self, tables, is_exact)
        # The effects `(spell, place)` with an amount that the rank of a talent changes.
        self.changeable = frozenset()
        # The spells whose texts stay outside the texts that contain them.
        self.outside = set()
        self.has_conditions = True
        restrictions = own_rows(tables, "SpellTargetRestrictions")
        self.counts["i"] = (restrictions, "MaxTargets", 0)
        # VERIFIED on Retail, PTR, Forever and Mists (answer 500, 1), INFERRED on the other clients.
        self.counts["v"] = (restrictions, "MaxTargetLevel", 0)
        self.variables = Variables(tables)
        self.ranges = tables.by_id("SpellRange")
        is_modern = tables.client in MODERN_CLIENTS
        self.duration_changes = DurationChanges(tables, self.effects, self.misc) if is_modern else None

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
        effect = self.effects.get((spell, index))
        return effect and float(effect["EffectAuraPeriod"]) or self.default_period

    def total(self, spell, index):
        """VERIFIED (answer 323): the limits of `$o` are the rounded limits of `$s` by the ticks. The
        ticks are not whole, and all steps are in 32 bits. 25 ticks of 2.8 are 75 (spell 371546)."""
        points = self.points(spell, index)
        if points is None:
            return None
        ticks = self.ticks(spell, index)
        return tuple(single(ticks * single(limit)) for limit in points)

    def ticks(self, spell, index):
        """The duration is the one of `$d` (VERIFIED, answer 397). VERIFIED on Retail and Forever (answers 355, 3a
        and 718, C), INFERRED on PTR and Mists: an attribute adds one."""
        duration, period = self.durations.milliseconds(spell), self.period(spell, index)
        # VERIFIED (answer 371, b): no duration, a passive spell or a negative period have no tick.
        if min(duration, period) <= 0:
            return 0.0
        is_longer = has(self.misc.get(spell), EXTRA_TICK)
        return single(duration / period + is_longer)

    def ticks_text(self, spell, index):
        """`row_text` leaves a "0" out."""
        ticks = self.ticks(spell, index)
        return f"{ticks:.9g}" if ticks else "0.0"

    def value(self, spell, code, index):
        if code == "r":
            return self.hostile_range(spell)
        return super().value(spell, code, index)

    def hostile_range(self, spell):
        """`$r` and `$R`. VERIFIED on Retail, PTR, Forever and Mists (answer 501, 2), INFERRED on the other clients:
        the maximum for a hostile target without its fraction, and 0 without a row. Gap: the range modifiers of the
        player."""
        if spell not in self.spells:
            return None
        misc = self.misc.get(spell)
        row = self.ranges.get(int(misc["RangeIndex"])) if misc else None
        return self._plain(int(float(row["RangeMax_0"]))) if row else self._plain(0)

    def radius(self, spell, code, index):
        """The number of `$a`, `$A`, `$rad` or `$RAD`, or none for a spell without data. VERIFIED (answer
        366, c): an index above the effects of the spell is the first effect, and an effect without a radius has 0."""
        place = self.amount_place(spell, index)
        if self.has_no_amount(spell, place):
            return 0.0
        effect = self.effects.get((spell, place))
        return self.areas.radius(effect, code) if effect else None

    def amount(self, spell, code, index):
        """The limits of `$s`, `$m`, `$M` or `$o`, before a factor. VERIFIED (answer 327, D): the client
        prints an amount of 0."""
        if self.has_no_amount(spell, index):
            return 0.0, 0.0
        limits = (self.total if code in "oO" else self.points)(spell, index)
        if limits is None:
            return None
        return {"m": limits[:1] * 2, "M": limits[1:] * 2}.get(code, limits)

    def effect_value(self, spell, code, index):
        effect = self.effects.get((spell, index))
        if code == "t" and self.has_effects(spell):
            seconds = self.period(spell, index) / 1000
            return (seconds, period_text(seconds))
        if effect and code == "q":
            return self._plain(float(effect["EffectMiscValue_0"]))
        if effect and code == "e":
            return self._plain(float(effect["EffectAmplitude"]))
        return super().effect_value(spell, code, index)

    def token(self, spell, match, numeric):
        """VERIFIED (answer 323): the factor changes both limits. The number for `${...}` is their
        average, with its sign and its fraction (answer 320)."""
        sign, factor, other, code, index = match.groups()
        if code in RADII:
            radius = self.radius(int(other or spell), code, index)
            return match[0] if radius is None else str(radius if numeric else int(radius))
        if code in "fF":
            chain = self.chain_amplitude(int(other or spell), index) * factor_scale(sign, factor)
            return str(chain) if numeric else f"{chain:.{1 if code == 'f' else 0}f}"
        if code in ("procrppm", "maxcast"):
            value = (self.proc_rate if code == "procrppm" else self.highest_level)(int(other or spell))
            return match[0] if value is None else str(value if numeric else int(value))
        if code in "oO" and self.has_no_end(int(other or spell)):
            return "0"
        if code in "oO" and self.has_changing_total(int(other or spell), self.amount_place(int(other or spell), index)):
            return self.talent_amount(int(other or spell), code, self.amount_place(int(other or spell), index), factor)
        if code in "dD" and self.changes_of_duration(int(other or spell)):
            if factor:
                self.doubts.add("factor of a duration that the player changes")
            return f"$#={other or spell}d;"
        if code not in AMOUNTS:
            return super().token(spell, match, numeric)
        source = int(other or spell)
        place = self.amount_place(source, index)
        if (source, place) in self.changeable and self.amount(source, code, place) is not None:
            return self.talent_amount(source, code, place, factor)
        if number := self.level_amount(source, code, place):
            return f"${sign}{factor};#{number}{code}" if factor else f"$#{number}{code}"
        limits = self.amount(source, code, place)
        if limits is None:
            return match[0]
        low, high = (single(limit * factor_scale(sign, factor)) for limit in limits)
        if numeric:
            return str((low + high) / 2)
        return grouped(self.amount_text(code, low, high))

    def talent_amount(self, spell, code, place, factor):
        if factor:
            # No client has such a text.
            self.doubts.add("factor of an amount of a talent")
        self.level_amount(spell, code, place)
        return f"$#={spell}{code}{place + 1};"

    def changes_of_duration(self, spell):
        """The fields of the row; none for a spell without an end."""
        if self.duration_changes is None or self.has_no_end(spell):
            return {}
        return self.duration_changes.fields(spell)

    def changes_of(self, spell, value):
        return self.changes_of_duration(spell) if value == DURATION else self.duration_changes.period_fields(spell)

    def has_changing_total(self, spell, index):
        """The player changes the number of ticks."""
        if self.duration_changes is None or self.points(spell, index) is None or not self.ticks(spell, index):
            return False
        return bool(self.changes_of_duration(spell) or self.duration_changes.period_fields(spell))

    def tick_fields(self, spell, index):
        if not self.has_changing_total(spell, index):
            return {"ticks": self.ticks_text(spell, index)}
        longer = {"longer": "1"} if has(self.misc.get(spell), EXTRA_TICK) else {}
        return {"every": f"{self.period(spell, index):g}"} | longer | self.duration_changes.period_fields(spell)

    def has_no_end(self, spell):
        """A duration of -1, of 0 or none."""
        return self.durations.milliseconds(spell) <= 0

    def chain_amplitude(self, spell, index):
        """VERIFIED (answer 366, a): the chain amplitude of the effect, 1 without the effect."""
        effect = self.effects.get((spell, self.amount_place(spell, index)))
        return single(float(effect["EffectChainAmplitude"])) if effect else 1.0

    def proc_rate(self, spell):
        """`$procrppm`, or none for a rate that depends on the player: haste, class, item level and others change it.
        VERIFIED on Retail, Forever and Mists (answer 460): the row of the spell, and 0 without one."""
        options = own_rows(self.tables, "SpellAuraOptions").get(spell)
        rate = int(options["SpellProcsPerMinuteID"]) if options else 0
        if not rate:
            return 0.0
        if any(int(row["SpellProcsPerMinuteID"]) == rate for row in self.tables.rows("SpellProcsPerMinuteMod")):
            return None
        return single(float(self.tables.by_id("SpellProcsPerMinute")[rate]["BaseProcRate"]))

    def highest_level(self, spell):
        """`$maxcast`. VERIFIED on Retail, PTR, Forever and Mists (answer 501, 1), INFERRED on the other clients: the
        second field of the row, and 0 without a row. The name of the field is INFERRED."""
        row = own_rows(self.tables, "SpellLevels").get(spell)
        return int(row["MaxLevel"]) if row else 0

    def ability_text(self, ability):
        """`$@garrabdesc12`: the text of a garrison ability, which has its own tokens. VERIFIED (answer 376): nothing
        without a row or with a token that fails. INFERRED from the texts: `$a12` is the value of the effect 12, and
        `$h12` its hours."""
        row = self.tables.by_id("GarrAbility").get(ability)
        effects = self.tables.by_id("GarrAbilityEffect")
        columns = {"a": "ActionValueFlat", "h": "ActionHours"}
        value = lambda m: effects[int(m[2])][columns[m[1]]] if int(m[2]) in effects else m[0]
        text = re.sub(r"\$([ah])(\d+)", value, row["Description_lang"] if row else "")
        text = self.EXPRESSION.sub(lambda m: self.expression(0, m), text)
        return "" if "$" in MARKED.sub("", text) else text

    def level_amount(self, spell, code, index):
        """The number of the row of an amount that depends on a level."""
        points = self.points(spell, index)
        if points is None:
            return None
        ticks = None
        if code in "oO":
            ticks = self.ticks_text(spell, index)
        try:
            return self.level_amounts.number(spell, index, points, ticks, code)
        except LookupError as error:
            self.doubts.add(str(error))
            return None

    def named_spell_rows(self, texts):
        """The rows for effect 0 of the spells that `texts` name: the client does not have the spell, or its duration
        in seconds and its counts."""
        rows = {}
        counts = collections.defaultdict(dict)
        for spell, text in texts:
            for _, other in OTHER_SPELL.findall(text):
                if int(other) not in self.spells:
                    rows[(int(other), 0)] = "missing\t"
            text = self.with_known_spells(text)
            for other in RAW_DURATION.findall(text):
                source = int(other or spell)
                if source in self.spells:
                    rows[(source, 0)] = self.duration_row(source)
            for other, code, index in RAW_AMOUNT.findall(text):
                source = int(other or spell)
                if code in "oO" and self.has_changing_total(source, self.amount_place(source, index)):
                    rows[(source, 0)] = self.duration_row(source)
            for other, code in RAW_COUNT.findall(text):
                source = int(other or spell)
                if source in self.spells:
                    counts[(source, 0)][code.lower()] = self.count(source, code.lower())
        for place, fields in counts.items():
            shown = " ".join(f"{code}={value:.9g}" for code, value in sorted(fields.items()))
            rows[place] = " ".join([rows.get(place, "counts\t"), shown]).replace("\t ", "\t")
        return rows

    def duration_row(self, spell):
        """VERIFIED (answer 394, 6): a duration of -1 is -0.001 in `${...}`, and none is 0."""
        milliseconds = self.durations.milliseconds(spell)
        if milliseconds == 0:
            return "endless\t"
        changes = "".join(f" {name}={value}" for name, value in self.changes_of_duration(spell).items())
        return f"{'lasts' if milliseconds > 0 else 'endless'}\td={milliseconds / 1000:.9g}{changes}"

    def keep_changes_of_durations(self):
        """The rows for the effects that change the duration or the period of another row."""
        rows = self.level_amounts.effect_rows
        changing = [(spell, DURATION) for (spell, _), row in rows.items() if row.startswith("lasts")]
        changing += [(spell, PERIOD) for (spell, _), row in rows.items() if " every=" in row]
        for spell, value in changing:
            changes = self.duration_changes.effects(spell, value) if self.changes_of(spell, value) else ()
            for _, other, index in changes:
                if (other, index + 1) not in rows:
                    self.keep_raw_amount(other, index, {"s"})

    def keep_raw_amounts(self, texts):
        """The rows for the effects that `texts` name. An effect without a known amount has no row."""
        self.level_amounts.effect_rows.update(self.named_spell_rows(texts))
        if self.tables.client in MODERN_CLIENTS:
            texts = [*texts, *keep_enchants(self, texts)]
        for (spell, index), codes in self.named_effects(texts).items():
            with contextlib.suppress(LookupError):
                self.keep_raw_amount(spell, index, codes)

    def keep_aura_amounts(self, auras):
        """The rows for `AuraData.points` of the spells `auras`: each effect that applies an aura."""
        for spell, index in self.effects_of(auras):
            if self.applies_aura(spell, index):
                with contextlib.suppress(LookupError):
                    self.keep_raw_amount(spell, index, {"s"})

    def mark_direct_amounts(self, auras):
        """The mark `direct` of an amount that a text of an aura names, but that no aura has."""
        rows = self.level_amounts.effect_rows
        for spell, index in self.effects_of(auras):
            place = (spell, index + 1)
            if place in rows and not self.applies_aura(spell, index):
                rows[place] = f"{rows[place]} direct=1".replace("\t ", "\t")

    def effects_of(self, spells):
        return [(spell, index) for spell in sorted(spells) for index in range(self.effect_counts.get(spell, 0))]

    def applies_aura(self, spell, index):
        effect = self.effects.get((spell, index))
        return effect is not None and int(effect["Effect"]) in AURA_EFFECTS

    def keep_mastery_factors(self):
        """`$mas` (answer 461, 2): the first coefficient that is not 0 of the first mastery spell of each specialization,
        1 without one. In the row for effect 0 of the mastery spell."""
        rows = self.level_amounts.effect_rows
        for spell in {int(row["MasterySpellID_0"]) for row in self.tables.rows("ChrSpecialization")} - {0}:
            effects = sorted((index, row) for (other, index), row in self.effects.items() if other == spell)
            coefficients = (single(float(row["EffectBonusCoefficient"] or 0)) for _, row in effects)
            factor = next(filter(None, coefficients), 1)
            shown = " ".join([rows.get((spell, 0), "counts\t"), f"mas={factor:.9g}"])
            rows[(spell, 0)] = shown.replace("\t ", "\t")

    def named_effects(self, texts):
        """`{(spell, place of the effect): letters}`"""
        letters = collections.defaultdict(set)
        for spell, text in texts:
            text = self.with_known_spells(text)
            for other, code, index in RAW_AMOUNT.findall(text):
                source = int(other or spell)
                place = int(index or 1) - 1 if code in ("t", "x", "e", "bc") else self.amount_place(source, index)
                letters[(source, place)].add(code)
        return letters

    def effect_fields(self, spell, index, codes):
        """The fields of the row that are not for an amount have the name of their token."""
        added = {code: str(self.radius(spell, code, index + 1)) for code in sorted(codes & RADII)}
        for code in codes & {"f", "F"}:
            added[code] = f"{self.chain_amplitude(spell, index + 1):.9g}"
        if "t" in codes:
            added["t"] = f"{self.period(spell, index) / 1000:g}"
        if "x" in codes and (spell, index) in self.effects:
            # `row_text` leaves a "0" out.
            added["x"] = f"{float(self.effects[(spell, index)]['EffectChainTargets']):.1f}"
        if "e" in codes and (spell, index) in self.effects:
            added["e"] = str(single(float(self.effects[(spell, index)]["EffectAmplitude"])))
        if "bc" in codes and (spell, index) in self.effects:
            added["bc"] = str(single(float(self.effects[(spell, index)]["EffectBonusCoefficient"] or 0)))
        return added

    def keep_raw_amount(self, spell, index, codes):
        added = self.effect_fields(spell, index, codes)
        if self.has_no_amount(spell, index):
            self.level_amounts.keep_effect(spell, index, None, added | {"ticks": 1 if codes & {"o", "O"} else None})
        elif (points := self.points(spell, index)) is not None:
            if codes & {"o", "O"}:
                added |= self.tick_fields(spell, index)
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
        read_conditions = mark_conditions if self.has_conditions else last_branches
        text = read_conditions(text)
        text = self.with_known_spells(self.variables.expand(spell, text, read_conditions))
        text = WEAPON_FLAG.sub(r"\1", text)
        self.depth += 1
        text = self.REFERENCE.sub(lambda m: self.other_text(spell, int(m[2]), m[1] == "aura"), text)
        self.depth -= 1
        if self.tables.client in GARRISON_CLIENTS:
            text = self.GARRISON_ABILITY.sub(lambda m: self.ability_text(int(m[1])), text)
        return self.read(spell, text, 0)[0]

    def other_text(self, current, spell, is_aura):
        """`$@spelldesc12` or `$@spellaura12`. VERIFIED (answer 376): nothing for the current spell or for one that the
        client does not have. An item has no aura, so `$w` is the amount of the effect (INFERRED). A failure in the
        other text is not one of this text (VERIFIED, answer 383), so the reference to such a text stays for the
        resolver. It has no aura texts of items, so a text with such an aura is left out."""
        if spell == current or self.depth > MAX_DEPTH or spell not in self.spells:
            return ""
        if is_aura:
            text = self.resolve(spell, AURA_AMOUNT.sub(r"$\1s", self.spells[spell]["AuraDescription_lang"]))
        else:
            text = self.description(spell)
        has_enchant = re.search(READ_ENCHANT, text) and "$" not in MARKED.sub("", text)
        if has_enchant or re.search(TALENT_AMOUNT, text):
            # The amounts depend on the spell of the text (VERIFIED, answer 440, c), which the resolver knows.
            self.outside.add(spell)
        elif not FAILED.search(text):
            return text
        return f"$@spell{'aura' if is_aura else 'desc'}{spell}"

    def description(self, spell):
        """VERIFIED (answer 378, c): the breaks and the spaces of the text stay, also at its ends."""
        return self.resolve(spell, self.spells[spell]["Description_lang"]) if spell in self.spells else ""

    def failing_spells(self):
        """The spells whose own text has a token that fails in the client. Their number is small, and Lua sees the
        failure (answer 383)."""
        for spell, row in self.spells.items():
            text = row["Description_lang"] or ""
            if re.search(UNKNOWN_NAME, text) or self.variables.has_undefined(spell, text):
                yield spell

    def with_known_spells(self, text):
        """VERIFIED (answer 366, b): a token with a spell that the client does not have is of the current spell."""
        known = lambda m: m[0] if not m[3] or int(m[3]) in self.spells else f"${m[2]}"
        return re.sub(rf"({UNDEFINED})|{OTHER_SPELL.pattern}", known, text)

    def read(self, spell, text, last):
        """`text` with its values, from the left to the right, and the last number, for the next `$l`.
        VERIFIED (answer 366, f): only an amount or another number of NUMBERS, and `${...}`, give one. The
        number is LATER_NUMBER, or `(condition, yes, no)` behind a condition."""
        parts, place = [], 0
        while (start := text.find("$", place)) >= 0:
            parts.append(text[place:start])
            part, last, place = self.read_part(spell, text, start, last)
            parts.append(part)
        return "".join(parts) + text[place:], last

    def read_part(self, spell, text, start, last):
        """The value of the part at `start`, the last number behind it, and the place of its end."""
        if text.startswith(MARK, start):
            return self.read_branches(spell, text, start, last)
        if found := re.compile(UNDEFINED).match(text, start):
            return found[0], last, found.end()
        if found := self.EXPRESSION.match(text, start):
            value = self.expression(spell, found)
            return value, last if value == found[0] else printed_number(value), found.end()
        if found := self.PLURAL_TOKEN.match(text, start):
            return self.plural_form(spell, found, last), last, found.end()
        if found := self.TOKEN.match(text, start):
            value = self.token(spell, found, False)
            if value != found[0] and found[4].lower() in NUMBERS:
                last = token_number(found[4], self.token(spell, found, True))
            if found[4] in "hH" and (decimals := DECIMALS.match(text, found.end())):
                return f"{float(value):.{decimals[1]}f}", last, decimals.end()
            return value, last, found.end()
        return "$", last, start + 1

    def read_branches(self, spell, text, start, last):
        """`$#?a1[yes][no]`: each branch starts with the number in front of the condition."""
        first = text.index("[", start)
        second = branch_end(text, first)
        end = branch_end(text, second)
        yes, last_yes = self.read(spell, text[first + 1 : second - 1], last)
        no, last_no = self.read(spell, text[second + 1 : end - 1], last)
        condition = text[start:first]
        last = last_yes if last_yes == last_no else (condition, last_yes, last_no)
        return f"{condition}[{yes}][{no}]", last, end

    def plural_form(self, spell, match, last):
        """A number that only the simulator has leaves the token in the text."""
        if last is LATER_NUMBER:
            return f"$l{match[1]}:{match[2]};"
        if isinstance(last, tuple):
            condition, *numbers = last
            yes, no = (self.plural_form(spell, match, number) for number in numbers)
            return yes if yes == no else f"{condition}[{yes}][{no}]"
        form = match[1] if last == 1 else match[2]
        return self.read(spell, form.strip(), last)[0]

    def expression(self, spell, match):
        """VERIFIED (answers 317, 319): in 32 bits. Below 1000 `${...}.2` has two decimals and
        `${...}` is a whole number; from 1000 the fraction is cut."""
        body = CLIENT_FUNCTION.sub(lambda m: m[1].lower(), match[1])
        body = self.with_numbers(spell, without_extra_bracket(body))
        if SPIRIT.search(body) and self.tables.client not in SPIRIT_CLIENTS:
            self.doubts.add("spirit of the player")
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
        branches are not certain has the last branches only."""
        self.has_conditions = True
        text, reason = self.read_text(spell)
        if reason:
            self.has_conditions = False
            text, reason = self.read_text(spell)
        return text, reason

    def read_text(self, spell):
        self.doubts = set()
        text = self.description(spell)
        raw = MARKED.sub("", text)
        if "$" in raw:
            return "", raw_part(raw)
        if self.doubts:
            return "", min(self.doubts)
        if re.search(rf"{TALENT_AMOUNT}\d|\$#=\d+d;[A-Za-z]", text):
            return "", "digit behind an amount of a talent"
        return re.sub(TALENT_AMOUNT, r"$\1", text), "" if text.strip() else "empty"


def factor_scale(sign, factor):
    """VERIFIED (answer 323, D): "/10" is a multiplication by 1/10 with 32 bits."""
    return single(1 / int(factor)) if sign == "/" else int(factor or 1)


def printed_number(value):
    """The number of the text of `${...}` for `$l`: the nearest whole number."""
    digits = re.fullmatch(r"(?:\$\{)?(-?\d+(?:\.\d+)?)\}?", value)
    return round(abs(float(digits[1]))) if digits else LATER_NUMBER


def token_number(code, value):
    """VERIFIED (answer 366, f): an amount with a fraction gives 2."""
    if value.startswith("$"):
        return LATER_NUMBER
    size = abs(float(value))
    return 2 if code in AMOUNTS and not is_whole(size) else round(size)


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


def raw_part(text):
    """The kind of the first part of `text` that is not resolved."""
    for name, pattern in RAW_PARTS:
        if re.search(pattern, text):
            return name
    token = re.search(r"\$(?:[*/]\d+;)?\d*([A-Za-z])", text)
    return f"${token[1]}" if token else "other"


def write_rows(path, rows):
    """A text can have line breaks. A line without a tab belongs to the row before it, so no text has a tab."""
    rows = list(rows)
    if tabs := [key for key, _, text in rows if "\t" in text]:
        raise ValueError(f"{path.name}: a tab in the text of {tabs}")
    path.write_bytes("".join(f"{key}\t{flag}\t{text}\n" for key, flag, text in rows).encode())


def read_rows(path):
    """The `(key, flag, text)` of a file of `write_rows`."""
    return re.findall(r"^(\d+)\t(.*)\t([^\t]*)\n(?=\d+\t|\Z)", path.read_bytes().decode(), re.M)


def spell_rows(text, spells, replaced, left_out):
    """A spell in `replaced` without a text in the client has an empty row, so it does not show the Retail text."""
    for spell in sorted(spells):
        if spell not in text.spells:
            left_out[spell] = "no spell row"
            continue
        description, reason = text.certain_text(spell)
        has_no_text = spell in replaced and not (text.spells[spell]["Description_lang"] or "").strip()
        if reason and not has_no_text:
            left_out[spell] = reason
            continue
        misc = text.misc.get(spell)
        yield spell, "h" if misc and int(misc["Attributes_6"]) & 1 else "", description


def learn_rows(tables, taught):
    creators = {
        int(row["SpellID"]) for row in tables.rows("SpellEffect") if row["Effect"] in CREATES_ITEM
    }
    descriptions = {int(row["ID"]): row["Description_lang"] for row in tables.rows("ItemSparse")}
    for item, spell in sorted(taught.items()):
        # INFERRED: the text of an item keeps its spaces as the text of a spell.
        text = descriptions.get(item, "")
        if text.strip() and "$" not in text:
            yield item, "c" if spell in creators else "", text


def write_talent_points(tables, found):
    """The count for provenance.json; empty for a client without ranks of talents."""
    if tables.client not in TALENT_CLIENTS:
        return {}
    rows = list(point_rows(found))
    (OUTPUT / f"{tables.client}-talent-points.tsv").write_text("".join(rows))
    return {"talent points": len(rows)}


def enchantment_tokens(tables):
    """The spell tokens in the name of each enchantment."""
    return [" ".join(ENCHANTMENT_TOKEN.findall(row["Name_lang"] or "")) for row in tables.rows("SpellItemEnchantment")]


def text_build(client):
    """The newer build of the item effects and the spell table: an amount needs the effects that the table counts."""
    path = ROOT / f"crates/sim-data-profile/data/blizzard/spells_{client}.provenance.json"
    builds = effect_build(client), json.loads(path.read_text())["build"]
    return max(builds, key=lambda build: [int(part) for part in build.split(".")])


def write_client(client, cache):
    tables = NamedDurations(client, cache, text_build(client))
    source = (ROOT / f"crates/sim-data-profile/data/blizzard/item_effects_{client}.rs").read_text()
    effects = [tuple(map(int, row)) for row in ROW.findall(source)]
    spells = {spell for _, _, spell, trigger, _ in effects if trigger != LEARN and spell > 0}
    taught = {}
    for item, effect, spell, trigger, slot in sorted(effects, key=lambda row: (row[0], row[4], row[1])):
        if trigger == LEARN:
            taught.setdefault(item, spell)
    left_out = {}
    text = EffectText(tables)
    replaced = set(replaced_texts(tables))
    spells.update(replaced, text.failing_spells(), unread_texts(), spells_of_trait_texts(tables))
    book = book_spells(client) | trainer_spells(client) | pet_spells(tables) | glyph_spells(client)
    book |= flyout_spells(client)
    with_helpers = book | linked_trainer_spells(tables)
    spells |= with_helpers - shared_spells()
    spells.update(int(row["SpellID"]) for row in tables.rows("ItemSetSpell"))
    found = changes(tables) if client in TALENT_CLIENTS else {}
    text.changeable = changeable_effects(tables, found)
    auras = aura_texts(tables, spells | with_helpers | talent_spells(tables))
    named = {int(spell) for aura in auras.values() for kind, spell in OTHER_TEXT.findall(aura) if kind == "desc"}
    spells |= named - shared_spells()
    texts = list(spell_rows(text, spells, replaced, left_out))
    enchantments = enchantment_tokens(tables)
    text.outside.update(int(spell) for tokens in enchantments for spell in NAME_TEXT.findall(tokens))
    while added := text.outside - spells - shared_spells():
        spells |= added
        texts += spell_rows(text, added, replaced, left_out)
    texts.sort()
    learned = list(learn_rows(tables, taught))
    write_rows(OUTPUT / f"{client}-spells.tsv", texts)
    write_rows(OUTPUT / f"{client}-learn.tsv", learned)
    write_rows(OUTPUT / f"{client}-auras.tsv", ((spell, "", aura) for spell, aura in auras.items()))
    # With a weapon in the slot such a spell has its raw text.
    generated = {spell for spell, _, shown in texts if not WEAPON_TOKEN.search(shown)}
    raw = [*raw_texts(tables, generated), *auras.items()]
    raw += [(spell, " ".join(KEPT_TOKEN.findall(shown))) for spell, _, shown in texts]
    raw += [(0, tokens) for tokens in enchantments if "$" in text.resolve(0, tokens)]
    shown_auras = auras.keys() | seeded_auras(client) if client in MODERN_CLIENTS else set()
    text.keep_aura_amounts(shown_auras)
    text.keep_raw_amounts(raw)
    text.mark_direct_amounts(shown_auras)
    if client in MODERN_CLIENTS:
        text.keep_changes_of_durations()
        text.keep_mastery_factors()
    text.level_amounts.write(OUTPUT, [row[2] for row in texts])
    talent_points = write_talent_points(tables, found)
    reasons = collections.Counter(left_out.values())
    print(client, tables.build, len(texts), "spells,", len(learned), "items", dict(reasons))
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "spells": len(texts),
        "learn items": len(learned),
        "auras": len(auras),
        "effects of raw texts": len(text.level_amounts.effect_rows),
        "spells left out": dict(reasons.most_common()),
        "book spells left out": {str(spell): left_out[spell] for spell in book & left_out.keys()},
        **talent_points,
        "sha256": dict(sorted(tables.used.items())),
        "game tables": text.level_amounts.sources,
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
