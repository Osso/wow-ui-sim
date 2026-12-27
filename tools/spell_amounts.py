"""Amounts of spell effects that depend on the level of the player or of the item.

`gen_item_effect_texts.py` uses this module. For each client in CLIENTS it writes two files:

- `<client>-amounts.tsv`: number, kind, `name=value` fields. A text has the marker `$#<number><letter>`.
- `<client>-curves.tsv`: name, values separated by spaces. The first value is for level 0; `-` is a
  level without a row.

Mists also has `mists-cast-times.tsv`: spell, empty flag, `cast=minimum,maximum,last level` of each spell
whose cast time grows with the level of the player. The cost of the spell uses it too.

The rules are those of clean room answers 322 (Retail, PTR, Forever) and 323 A (Mists). The function
that calculates an amount is `amount` in `src/spell_amounts.rs`; the limits of the level, the mods of
the content tuning and the curve are already in the row.
"""

import collections
import csv
import hashlib
import re
import struct
import urllib.request

CLIENTS = {"retail", "ptr", "wowforever", "mists"}
# Game tables: FileDataID and the clients that have it with rows.
GAME_TABLES = {
    "SpellScaling": (1391660, CLIENTS),
    "CombatRatingsMultByILvl": (1391670, CLIENTS - {"mists"}),
    "StaminaMultByILvl": (1980632, CLIENTS - {"mists"}),
}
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

# Attribute words of SpellMisc and their bits.
AUTO_ATTACK_AMOUNT = (0, 0x80000)
ITEM_LEVEL_AMOUNT = (11, 0x4)
MISTS_NOT_ROUNDED = (12, 0x200000)
MISTS_BASE_LEVEL = (14, 0x20000000)
ITEM_LEVEL_LIMIT = (15, 0x10000000)
FOREVER_NOT_SCALED = (15, 0x2000)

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


def has(misc, attribute):
    word, bit = attribute
    return bool(misc) and bool(int(misc[f"Attributes_{word}"]) & bit)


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
        self.is_exact = is_exact
        self.rows = {}
        self.curves = {}
        self.game_tables = {}
        self.sources = {}
        # Forever has no table SpellScaling, and no effect with a coefficient.
        self.scaling = {} if self.client == "wowforever" else self.by_spell("SpellScaling")
        self.levels = self.by_spell("SpellLevels")
        if self.client != "mists":
            self.tunings = tables.by_id("ContentTuning")
            self.mod_rows = tables.by_id("ExpectedStatMod")

    def by_spell(self, table):
        rows = self.tables.rows(table)
        return {int(row["SpellID"]): row for row in rows if row.get("DifficultyID", "0") == "0"}

    def number(self, spell, index, points, ticks):
        """The number of the row for the effect. None: the amount does not depend on a level.
        `ticks` is for `$o`; `points` are the limits of an amount without a scale."""
        effect, misc = self.text.effects[(spell, index)], self.text.misc.get(spell)
        found = self.by_coefficient(spell, effect, misc) or self.by_level(spell, effect, misc, points)
        if found is None:
            return None
        kind, fields = found
        fields["ticks"] = ticks
        used = [f"{name}={value}" for name, value in fields.items() if value not in (None, 0, "0")]
        return self.rows.setdefault("\t".join([kind, " ".join(used)]), len(self.rows) + 1)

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
        if int(scaling["NerfMaxLevel"]):
            raise LookupError("amount with a second low-level factor")
        cast = cast_times(scaling)
        scaling_class = int(scaling["Class"])
        return {
            "curve": self.budget_curve("Superior_0") if by_item else self.mists_curve(scaling_class),
            "level": "item" if by_item else None,
            "min": minimum,
            "max": maximum,
            "cast": ",".join(map(str, cast)) if cast[1] and cast[2] else None,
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

    def by_level(self, spell, effect, misc, points):
        points_text = effect.get("EffectBasePointsF")
        skips = self.client == "mists" or self.client == "wowforever" and has(misc, FOREVER_NOT_SCALED)
        stat = None if skips else scaled_stat(effect, misc)
        if stat and float(points_text):
            fields = {"points": points_text, "variance": effect["Variance"]}
            return "expected", fields | self.tuning(stat, misc) | {"exact": int(self.is_exact(effect))}
        if not float(effect["EffectRealPointsPerLevel"]):
            return None
        levels = self.levels.get(spell, {})
        return "level", {
            "low": f"{points[0]:g}",
            "high": f"{points[1]:g}",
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
            file, clients = GAME_TABLES[table]
            if self.client not in clients:
                raise LookupError(f"no {table}")
            url = GAME_TABLE_URL.format(file=file, build=self.tables.build)
            path = self.tables.cache / f"{self.client}-{table}.txt"
            if not path.exists():
                request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim"})
                path.write_bytes(urllib.request.urlopen(request, timeout=600).read())
            data = path.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            self.sources[table] = {"FileDataID": file, "url": url, "sha256": digest}
            rows = list(csv.reader(data.decode("utf-8").splitlines(), delimiter="\t"))
            self.game_tables[table] = [numbered_unknowns(rows[0]), *rows[1:]]
        return self.game_tables[table]

    def write(self, output, texts):
        """Only the rows that `texts` show, and their curves."""
        shown = {int(number) for text in texts for number in re.findall(r"\$#(\d+)", text)}
        rows = "".join(f"{number}\t{row}\n" for row, number in self.rows.items() if number in shown)
        (output / f"{self.client}-amounts.tsv").write_text(rows)
        used = set(re.findall(r"(?:curve|multiplier)=(\S+)", rows))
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


def cast_times(scaling):
    return [int(scaling[name]) for name in ("CastTimeMin", "CastTimeMax", "CastTimeMaxLevel")]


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


def single(value):
    """The nearest 32-bit float."""
    return struct.unpack("f", struct.pack("f", value))[0]
