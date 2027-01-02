"""The enchant of a raw spell text (`$ec`, clean-room answers 461, 1 and 482)."""

import math
import re

from spell_durations import single

# With this bit in SpellItemEnchantment.Flags the level can be below 25.
LOW_LEVEL = 0x20
ENCHANT = re.compile(r"\$(\d*)ec(\d?)(?:s(\d{0,2}))?", re.I)
# A token that the resolver reads.
READ_ENCHANT = r"\$\d*(?:ec|EC)(?:[iI]?[mxMX]|[dD]|[sS]?\d?(?:[sS]\d{0,2})?)"
# The current row of ItemSquishEra; the table of Forever is empty (VERIFIED, answer 485).
CURRENT_ERA = {"retail": 2, "ptr": 2}


def recipe_enchants(tables):
    """The enchants of each recipe by field name. `ec` is for a text without a quality: the row with Rank 1, else the
    first row. Rank is a plain number, 13 and 14 for a recipe with two ranks. `ec<ItemID>` is for the text at an item
    that the recipe makes, if its enchant is another one."""
    found = {}
    rows = tables.rows("CraftingDataEnchantQuality")
    for row in sorted(rows, key=lambda row: (row["Rank"] != "1", int(row["ID"]))):
        enchant = int(row["SpellItemEnchantmentID"])
        fields = found.setdefault(int(row["CraftingDataID"]), {"ec": enchant})
        if enchant != fields["ec"]:
            fields[f"ec{row['ItemID']}"] = enchant
    return found


def enchant_rows(text, spells):
    """The rows by field name of the first effect with a row, in effect index order."""
    enchants = text.tables.by_id("SpellItemEnchantment")
    recipes = recipe_enchants(text.tables) if text.tables.client != "wowforever" else {}
    kinds = {53, 54, 92, 156, 301}
    if text.tables.client == "wowforever":
        kinds.add(360)
    found = {}
    for spell, index in sorted(key for key in text.effects if key[0] in spells):
        effect = text.effects[spell, index]
        kind = int(effect["Effect"])
        if kind not in kinds or spell in found:
            continue
        value = int(effect["EffectMiscValue_0"])
        fields = recipes.get(value, {}) if kind == 301 else {"ec": value}
        rows = {name: enchants[enchant] for name, enchant in fields.items() if enchant in enchants}
        if rows:
            found[spell] = rows
    return found


def amounts(levels, row):
    """The scaling level comes from the enchant, not from the player. Halves are rounded away from zero, and there is
    no lowest amount (VERIFIED on Retail and PTR, answer 486)."""
    scaling = int(row["ScalingClass"])
    if not scaling:
        return [int(row[f"EffectPointsMin_{i}"]) for i in range(3)]
    lowest = 1 if int(row["Flags"]) & LOW_LEVEL else 25
    level = min(123, max(lowest, int(row["MaxLevel"])))
    curve = levels.scale_curve(scaling, False)
    scale = single(float(levels.curves[curve][level]))
    points = [single(float(row[f"EffectScalingPoints_{i}"])) for i in range(3)]
    products = [single(point * scale) for point in points]
    return [int(math.copysign(math.floor(abs(product) + 0.5), product)) for product in products]


def item_levels(client, row):
    """The limits of `$ecim` and `$ecix`. The client prints the stored numbers if the era of the row is 0 or not
    before the current one, and converts the others (VERIFIED, answer 485). The data has no such row."""
    if 0 < int(row["ItemSquishEraID"]) < CURRENT_ERA.get(client, 0):
        raise ValueError(f"{client}: the item levels of enchant {row['ID']} need the conversion of answer 485")
    return row["ItemLevelMin"], row["ItemLevelMax"]


def enchant_values(text, row):
    values = amounts(text.level_amounts, row)
    values.extend(row[f"EffectArg_{i}"] for i in range(3))
    values.extend(row[key] for key in ("MinLevel", "MaxLevel", "Duration"))
    values.extend(item_levels(text.tables.client, row))
    return ",".join(map(str, values))


def keep_enchants(text, raw):
    """Store the enchants on effect 0. Add `$ec2s1` as `$s1` of the second argument spell."""
    tokens = [(int(m[1] or spell), m) for spell, value in raw for m in ENCHANT.finditer(value)]
    if not tokens:
        return []
    found = enchant_rows(text, {spell for spell, _ in tokens})
    references = []
    for spell, token in tokens:
        if token[2] in {"1", "2", "3"} and token[3] is not None and spell in found:
            arguments = {int(row[f"EffectArg_{int(token[2]) - 1}"]) for row in found[spell].values()}
            references.extend((argument, f"$s{token[3]}") for argument in sorted(arguments))
    rows = text.level_amounts.effect_rows
    for spell, enchants in found.items():
        fields = [f"{name}={enchant_values(text, row)}" for name, row in enchants.items()]
        previous = rows.get((spell, 0), "counts\t")
        rows[spell, 0] = f"{previous} {' '.join(fields)}".replace("\t ", "\t")
    return references
