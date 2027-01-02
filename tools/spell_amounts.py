"""Amounts of spell effects that depend on the level of the player or of the item.

`gen_item_effect_texts.py` uses this module. For each client it writes two files:

- `<client>-amounts.tsv`: key, kind, `name=value` fields. The key is the number in the marker
  `$#<number><letter>` of a generated text, or `<spell>.<effect>` for an effect that a raw text names.
- `<client>-curves.tsv`: name, values separated by spaces. The first value is for level 0; `-` is a
  level without a row.

Mists also has `mists-cast-times.tsv`: spell, empty flag, `cast=minimum,maximum,last level` of each spell
whose cast time grows with the level of the player. The cost of the spell uses it too.

The rules are those of clean room answers 322 (Retail, PTR, Forever), 323 A (Mists) and 355 (the part
of the spell power and the attack power, all four). INFERRED: Wrath and Era have the rules of Mists. The function
that calculates an amount is `amount` in `src/spell_amounts.rs`; the limits of the level, the mods of
the content tuning and the curve are already in the row.
"""

import collections
import csv
import hashlib
import re
import urllib.request

from spell_durations import has, single

MODERN_CLIENTS = {"retail", "ptr", "wowforever"}
# The clients that have the table SpellScaling. Forever, Wrath and Era do not have it, and no effect of them has
# a coefficient of that table.
SCALING_CLIENTS = {"retail", "ptr", "mists"}
# Game tables: FileDataID and the clients that have it with rows.
GAME_TABLES = {
    "SpellScaling": (1391660, SCALING_CLIENTS),
    "CombatRatings": (1391669, MODERN_CLIENTS),
    "CombatRatingsMultByILvl": (1391670, MODERN_CLIENTS),
    "StaminaMultByILvl": (1980632, MODERN_CLIENTS),
    "ItemSocketCostPerLevel": (1391643, MODERN_CLIENTS | {"mists"}),
}
# The number of `$#12s`, also behind a factor: `$/77;#12s`.
MARKER_NUMBER = re.compile(r"\$(?:[*/]\d+;)?#(\d+)")
GAME_TABLE_URL = "https://wago.tools/api/casc/{file}?version={build}"

SPELL_DAMAGE, AUTO_ATTACK = "CreatureSpellDamage", "CreatureAutoAttackDps"
HEALTH, MANA, ARMOR = "PlayerHealth", "PlayerMana", "ArmorConstant"
PRIMARY, SECONDARY = "PlayerPrimaryStat", "PlayerSecondaryStat"


def by_type(**types):
    return {int(kind): globals()[stat] for stat, kinds in types.items() for kind in kinds.split()}


# VERIFIED on Retail and Forever (answer 322, A).
EFFECT_STATS = by_type(SPELL_DAMAGE="2 7 9 17 58", HEALTH="10 75", MANA="8")
EFFECTS_WITHOUT_MISC = {30, 62}
AURA_EFFECTS = {6, 27, 35, 65, 119, 128, 129, 143, 174, 202, 271}
AURA_STATS = by_type(
    SPELL_DAMAGE="3 13 15 43 53 59 62 102 131 180",
    HEALTH="8 14 34 69 84 97 115 135 161 230 250 301",
    MANA="64",
    PRIMARY="29 99 124",
    SECONDARY="189",
    ARMOR="22 83 123 465",
)
AURAS_WITHOUT_MISC = {24, 35, 73, 85, 162, 418}

# Answers 355, 5a and 362, b: the types with a part from the power of the player. VERIFIED on Retail, PTR and
# Mists, INFERRED on Forever. The list of Mists does not have the absorbs.
POWER_EFFECTS = {2, 9, 10, 17, 31, 58, 67, 75, 121}
POWER_AURA_EFFECTS = AURA_EFFECTS - {271}
POWER_AURAS = {3, 8, 15, 43, 53, 62, 69, 70, 301}
ABSORB_AURAS = {69, 301}
# 355, 1c (VERIFIED): the types with the spell power of damage; the others have the one of healing.
DAMAGE_EFFECTS = {2, 9, 17, 31, 58, 62, 121}
DAMAGE_AURAS = {3, 15, 43, 53, 70}
# 355, 5e (VERIFIED): no spell power.
WEAPON_PERCENT = 31

# Attribute words of SpellMisc and their bits.
AUTO_ATTACK_AMOUNT = (0, 0x80000)
NO_POWER = (3, 1 << 29)
EXTRA_TICK = (5, 0x200)
NO_SPELL_POWER = (6, 1 << 29)
POWER_WITHOUT_MODIFIERS = (14, 0x4)
MAIN_HAND = (3, 1 << 10)
MASTERY_AMOUNT = (8, 1 << 29)
OFF_HAND = (3, 1 << 24)
ITEM_LEVEL_AMOUNT = (11, 0x4)
MISTS_NOT_ROUNDED = (12, 0x200000)
MISTS_BASE_LEVEL = (14, 0x20000000)
ITEM_LEVEL_LIMIT = (15, 0x10000000)
FOREVER_NOT_SCALED = (15, 0x2000)
PTR_ONE_VARIANCE = (15, 0x2000)
FOREVER_LOW_RANK = (16, 0x10)

POWER_COEFFICIENTS = ("EffectBonusCoefficient", "BonusCoefficientFromAP")

CURRENT_EXPANSION, ANY_EXPANSION = -3, -2
EXPANSIONS = {"retail": (11, 90, 80), "ptr": (11, 90, 80), "wowforever": (0, 60, 60)}
# ScalingClass: the column of the game table SpellScaling, and of the budget by item level.
CLASS_COLUMNS = {
    -1: "Item", -2: "Consumable", -3: "Gem1", -4: "Gem2", -5: "Gem3", -6: "Health", -7: "Item",
    -8: "DamageReplaceStat", -9: "DamageSecondary", -10: "Mana Consumable",
}
# VERIFIED on Retail, PTR and Forever (answer 327, C): the columns with a fraction. Mists reads the whole
# numbers. INFERRED: the names of the columns of the classes -8 and -9.
BUDGET_COLUMNS = {-8: "DamageReplaceStatF", -9: "DamageSecondaryF"}
MULTIPLIERS = {-7: "CombatRatingsMultByILvl", -6: "StaminaMultByILvl"}


def can_have_power(client, effect):
    kind, aura = int(effect["Effect"]), int(effect["EffectAura"])
    auras = POWER_AURAS if client in MODERN_CLIENTS else POWER_AURAS - ABSORB_AURAS
    return kind in POWER_EFFECTS or kind in POWER_AURA_EFFECTS and aura in auras


def scaled_stat(effect, misc):
    """The column of ExpectedStat for an effect with coefficient 0, or none."""
    kind, aura = int(effect["Effect"]), int(effect["EffectAura"])
    no_misc = int(effect["EffectMiscValue_0"]) == 0
    stat = EFFECT_STATS.get(kind)
    if kind in EFFECTS_WITHOUT_MISC and no_misc:
        stat = MANA
    elif kind in AURA_EFFECTS:
        stat = AURA_STATS.get(aura) or (MANA if aura in AURAS_WITHOUT_MISC and no_misc else None)
    return AUTO_ATTACK if stat and has(misc, AUTO_ATTACK_AMOUNT) else stat


class SpellAmounts:
    def __init__(self, text, tables, is_exact):
        self.text, self.tables, self.client = text, tables, tables.client
        self.is_modern = self.client in MODERN_CLIENTS
        self.is_exact = is_exact
        self.rows = {}
        self.effect_rows = {}
        self.curves = {}
        self.game_tables = {}
        self.sources = {}
        self.scaling = self.by_spell("SpellScaling") if self.client in SCALING_CLIENTS else {}
        self.levels = self.by_spell("SpellLevels")
        self.categories = self.by_spell("SpellCategories")
        if self.is_modern:
            self.tunings = tables.by_id("ContentTuning")
            self.mod_rows = tables.by_id("ExpectedStatMod")

    def by_spell(self, table):
        rows = self.tables.rows(table)
        return {int(row["SpellID"]): row for row in rows if row.get("DifficultyID", "0") == "0"}

    def number(self, spell, index, points, ticks, code):
        """The number of the row for the effect. None: the amount does not depend on the player or the
        item. `ticks` is for `$o`; `points` are the limits of an amount without a scale."""
        kind, fields = self.row(spell, index, points)
        if code not in "mM":
            fields.pop("wider", None)
        if kind == "level" and not fields.keys() - {"low", "high"}:
            return None
        return self.rows.setdefault(row_text(kind, fields | {"ticks": ticks}), len(self.rows) + 1)

    def keep_effect(self, spell, index, points, added):
        """The row of an effect that a raw text names; without `points` the amount is 0."""
        kind, fields = self.row(spell, index, points) if points else ("level", {})
        self.effect_rows[(spell, index + 1)] = row_text(kind, fields | added)

    def row(self, spell, index, points):
        effect, misc = self.text.effects[(spell, index)], self.text.misc.get(spell)
        kind, fields = (
            self.by_coefficient(spell, effect, misc)
            or self.by_expected_stat(effect, misc)
            or self.by_level(spell, effect, points)
        )
        parts = self.power(spell, effect, misc) | self.mastery(effect, misc) | self.second_variance(effect, misc)
        return kind, fields | parts

    def mastery(self, effect, misc):
        """Answer 366, e: the coefficient for the mastery of the player."""
        coefficient = single(float(effect["EffectBonusCoefficient"] or 0)) if has(misc, MASTERY_AMOUNT) else 0
        return {"mastery": f"{coefficient:.9g}"} if coefficient else {}

    def second_variance(self, effect, misc):
        """355, 2c and 362, a: `$m` and `$M` get the variance again. VERIFIED on Retail and, without the
        bit, on PTR; Mists has no such step, and the bit is on in the rows of Forever. VERIFIED: the effects are
        the ones that can have a part of the power, so not the skill of 85857 ("by 150, up to 225")."""
        has_step = self.client == "retail" or self.client == "ptr" and not has(misc, PTR_ONE_VARIANCE)
        applies = has_step and can_have_power(self.client, effect)
        variance = float(effect["Variance"] or 0) if applies else 0
        return {"wider": f"{single(variance):.9g}"} if variance else {}

    def power(self, spell, effect, misc):
        """Answer 355: the coefficients for the spell power and the attack power."""
        if not can_have_power(self.client, effect):
            return {}
        kind, aura = int(effect["Effect"]), int(effect["EffectAura"])
        heals = kind not in DAMAGE_EFFECTS and aura not in DAMAGE_AURAS
        spell_power, attack_power = (single(float(effect[name] or 0)) for name in POWER_COEFFICIENTS)
        stops_damage = has(misc, NO_POWER) or has(misc, NO_SPELL_POWER)
        if kind == WEAPON_PERCENT or stops_damage and not heals:
            spell_power = 0
        if attack_power < 0 or has(misc, NO_POWER) or heals and not self.is_modern:
            attack_power = 0
        if not spell_power and not attack_power:
            return {}
        return {
            "sp": f"{spell_power:.9g}",
            "ap": f"{attack_power:.9g}",
            "heal": int(heals),
            "schools": int(misc["SchoolMask"]) if spell_power and not heals else None,
            "defense": self.defense(spell) if attack_power else None,
            # VERIFIED (answer 360, b): the attack power of the off hand.
            "offhand": int(bool(attack_power) and has(misc, OFF_HAND) and not has(misc, MAIN_HAND)),
            "always": int(self.has_power_without_modifiers(effect, misc)),
            "rank": self.rank(spell, misc),
        }

    def rank(self, spell, misc):
        """360, e (VERIFIED on Forever): the level after which the part gets smaller. PTR has the bit too,
        but no curve for it."""
        is_low_rank = self.client == "wowforever" and has(misc, FOREVER_LOW_RANK)
        return int(self.levels.get(spell, {}).get("MaxLevel", 0)) if is_low_rank else None

    def defense(self, spell):
        return int(self.categories[spell]["DefenseType"]) if spell in self.categories else None

    def has_power_without_modifiers(self, effect, misc):
        """355, 4d: whether a link shows the part too. VERIFIED on Retail, PTR and Forever; never on the others."""
        if not self.is_modern:
            return False
        has_base = float(effect["EffectBasePointsF"]) or float(effect["Coefficient"] or 0)
        return not has_base or has(misc, POWER_WITHOUT_MODIFIERS)

    def by_coefficient(self, spell, effect, misc):
        scaling = self.scaling.get(spell)
        if not float(effect["Coefficient"] or 0):
            return None
        if scaling is None:
            raise LookupError("coefficient without a scale")
        fields = {"coefficient": effect["Coefficient"], "variance": effect["Variance"]}
        if self.client == "mists":
            return "mists", fields | self.mists_scale(spell, scaling, misc)
        scaling_class = int(effect["ScalingClass"])
        minimum, maximum = int(scaling["MinScalingLevel"]), int(scaling["MaxScalingLevel"])
        by_item = has(misc, ITEM_LEVEL_AMOUNT)
        if by_item and maximum:
            minimum = 0 if has(misc, ITEM_LEVEL_LIMIT) else maximum
        fields |= {
            "curve": self.scale_curve(scaling_class, by_item),
            "multiplier": self.multiplier(scaling_class),
            "level": "item" if by_item else None,
            "min": minimum,
            "max": maximum,
        }
        return "scaled", fields

    def scale_curve(self, scaling_class, by_item):
        if scaling_class not in CLASS_COLUMNS:
            raise LookupError("amount without a scaling class")
        if by_item:
            return self.budget_curve(BUDGET_COLUMNS.get(scaling_class, "SuperiorF_0"))
        if self.client == "mists":
            return self.mists_curve(scaling_class)
        return self.game_curve("SpellScaling", CLASS_COLUMNS[scaling_class])

    def multiplier(self, scaling_class):
        """The first part of the names of four curves: one for each type of item."""
        table = MULTIPLIERS.get(scaling_class)
        if table is None:
            return None
        for kind in ("Armor", "Weapon", "Trinket", "Jewelry"):
            self.game_curve(table, f"{kind} Multiplier")
        return table

    def mists_scale(self, spell, scaling, misc):
        minimum, maximum = int(scaling["MinScalingLevel"]), int(scaling["MaxScalingLevel"])
        base_level = int(self.levels[spell]["BaseLevel"]) if spell in self.levels else 0
        if has(misc, MISTS_BASE_LEVEL) and base_level:
            minimum = maximum = base_level
        item_level = int(scaling["ScalesFromItemLevel"])
        if item_level > 0:
            minimum = maximum = item_level
        by_item = item_level > 0 or has(misc, ITEM_LEVEL_AMOUNT)
        nerf_level = int(scaling["NerfMaxLevel"])
        is_lower = nerf_level and float(scaling["NerfFactor"]) != 1
        cast = cast_times(scaling)
        scaling_class = int(scaling["Class"])
        return {
            "curve": self.budget_curve("Superior_0") if by_item else self.mists_curve(scaling_class),
            "level": "item" if by_item else None,
            "min": minimum,
            "max": maximum,
            "cast": ",".join(map(str, cast)) if cast[1] and cast[2] else None,
            # VERIFIED (answer 323, A3): the second factor for a low level.
            "nerf": scaling["NerfFactor"] if is_lower else None,
            "nerf_level": nerf_level if is_lower else None,
            "exact": int(has(misc, MISTS_NOT_ROUNDED)),
        }

    def mists_curve(self, scaling_class):
        """VERIFIED (answer 323, A1): 1 to 11 are the class IDs, -1 to -6 the columns without a name."""
        order = ("Warrior Paladin Hunter Rogue Priest Death_Knight Shaman Mage Warlock Monk Druid").split()
        if 1 <= scaling_class <= len(order):
            return self.game_curve("SpellScaling", order[scaling_class - 1].replace("_", " "))
        place = {-7: -1}.get(scaling_class, scaling_class)
        if not -6 <= place <= -1:
            raise LookupError("amount without a scaling class")
        return self.game_curve("SpellScaling", f"Unknown{-place}")

    def by_expected_stat(self, effect, misc):
        points_text = effect.get("EffectBasePointsF")
        skips = not self.is_modern or self.client == "wowforever" and has(misc, FOREVER_NOT_SCALED)
        stat = None if skips else scaled_stat(effect, misc)
        if stat and float(points_text):
            fields = {"points": points_text, "variance": effect["Variance"]}
            return "expected", fields | self.tuning(stat, misc) | {"exact": int(self.is_exact(effect))}
        return None

    def by_level(self, spell, effect, points):
        limits = {"low": f"{points[0]:.9g}", "high": f"{points[1]:.9g}"}
        if not float(effect["EffectRealPointsPerLevel"]):
            return "level", limits
        levels = self.levels.get(spell, {})
        return "level", limits | {
            "per": effect["EffectRealPointsPerLevel"],
            "max": int(levels.get("MaxLevel", 0)),
            "base": int(levels.get("BaseLevel", 0)),
        }

    def tuning(self, stat, misc):
        """VERIFIED (answer 322, B): the limits of the level, the expansion and the mods. The maximum
        0 is a real limit."""
        tuning = int(misc["ContentTuningID"]) if misc else 0
        row = self.tunings.get(tuning)
        if row is None:
            return {"curve": self.stat_curve(stat, ANY_EXPANSION)}
        expansion = int(row["ExpansionID"])
        if expansion == CURRENT_EXPANSION:
            expansion = EXPANSIONS[self.client][0]
        return {
            "curve": self.stat_curve(stat, expansion),
            "limits": f"{self.limit(row, 'Min')},{self.limit(row, 'Max')}",
            "mods": self.mods(tuning, stat),
        }

    def limit(self, row, name):
        _, current, previous = EXPANSIONS[self.client]
        added = {0: 0, 1: 1, 2: current, 3: previous}[int(row[f"{name}LevelScalingOffset"])]
        return int(row[f"{name}LevelSquish"]) + added

    def mods(self, tuning, stat):
        column = {AUTO_ATTACK: "CreatureAutoAttackDPSMod"}.get(stat, f"{stat}Mod")
        product = 1.0
        for row in self.tables.rows("ContentTuningXExpected"):
            if int(row["ContentTuningID"]) != tuning:
                continue
            if row["MinMythicPlusSeasonID"] != "0" or row["MaxMythicPlusSeasonID"] != "0":
                raise LookupError("amount of a season")
            product = single(product * single(float(self.mod_rows[int(row["ExpectedStatModID"])][column])))
        return None if product == 1.0 else f"{product:.9g}"

    def stat_curve(self, stat, expansion):
        """The first row by ID with a fitting expansion and no content set. That order is INFERRED."""
        name = f"{stat}.{expansion}"
        if name not in self.curves:
            values = {}
            for row in sorted(self.tables.rows("ExpectedStat"), key=lambda row: int(row["ID"])):
                if int(row["ExpansionID"]) in (ANY_EXPANSION, expansion) and row["ContentSetID"] == "0":
                    values.setdefault(int(row["Lvl"]), row[stat])
            self.curves[name] = values
        return name

    def budget_curve(self, column):
        if column not in self.curves:
            rows = self.tables.rows("RandPropPoints")
            self.curves[column] = {int(row["ID"]): row[column] for row in rows}
        return column

    def game_curve(self, table, column):
        name = f"{table}.{column}".replace(" ", "")
        if name not in self.curves:
            header, *rows = self.game_table(table)
            place = header.index(column)
            self.curves[name] = {int(row[0]): row[place] for row in rows}
        return name

    def game_table(self, table):
        if table not in self.game_tables:
            self.game_tables[table], self.sources[table] = read_game_table(self.tables, table)
        return self.game_tables[table]

    def write(self, output, texts):
        """Only the numbered rows that `texts` show, the rows of the effects, and their curves."""
        shown = {int(number) for text in texts for number in MARKER_NUMBER.findall(text)}
        rows = "".join(f"{number}\t{row}\n" for row, number in self.rows.items() if number in shown)
        rows += effect_text(self.effect_rows)
        (output / f"{self.client}-amounts.tsv").write_text(rows)
        used = set(re.findall(r"(?:curve|multiplier)=(\S+)", rows))
        if self.client == "mists":
            # `data/blizzard/socket_texts` reads the curves of the gems too.
            used |= {self.mists_curve(scaling) for scaling in (-3, -4, -5)}
        names = [name for name in sorted(self.curves) if name in used or name.split(".")[0] in used]
        curves = "".join(f"{name}\t{curve_text(self.curves[name])}\n" for name in names)
        (output / f"{self.client}-curves.tsv").write_text(curves)
        if self.client == "mists":
            (output / "mists-cast-times.tsv").write_text("".join(self.growing_cast_times()))

    def growing_cast_times(self):
        for spell, scaling in sorted(self.scaling.items()):
            minimum, maximum, last_level = cast_times(scaling)
            if maximum and last_level > 1 and minimum != maximum:
                yield f"{spell}\t\tcast={minimum},{maximum},{last_level}\n"


def effect_text(effect_rows):
    return "".join(f"{spell}.{effect}\t{row}\n" for (spell, effect), row in sorted(effect_rows.items()))


def row_text(kind, fields):
    used = [f"{name}={value}" for name, value in fields.items() if value not in (None, 0, "0")]
    return "\t".join([kind, " ".join(used)])


def cast_times(scaling):
    return [int(scaling[name]) for name in ("CastTimeMin", "CastTimeMax", "CastTimeMaxLevel")]


def read_game_table(tables, table):
    """The header and the rows of a game table, and the record of its source."""
    file, clients = GAME_TABLES[table]
    if tables.client not in clients:
        raise LookupError(f"no {table}")
    url = GAME_TABLE_URL.format(file=file, build=tables.build)
    path = tables.cache / f"{tables.client}-{table}.txt"
    if not path.exists():
        request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim"})
        path.write_bytes(urllib.request.urlopen(request, timeout=600).read())
    data = path.read_bytes()
    source = {"FileDataID": file, "url": url, "sha256": hashlib.sha256(data).hexdigest()}
    rows = list(csv.reader(data.decode("utf-8").splitlines(), delimiter="\t"))
    return [numbered_unknowns(rows[0]), *rows[1:]], source


def numbered_unknowns(header):
    """The game table of Mists has six columns with the name `Unknown`."""
    counts = collections.Counter()
    for place, name in enumerate(header):
        if name == "Unknown":
            counts[name] += 1
            header[place] = f"Unknown{counts[name]}"
    return header


def curve_text(values):
    texts = (values.get(level) for level in range(max(values) + 1))
    return " ".join("-" if text is None else f"{float(text):.9g}" for text in texts)
