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


def default_enchants(tables):
    """The enchant of each recipe for a text without a quality: the row with Rank 1, else the
    first row. Rank is a plain number, 13 and 14 for a recipe with two ranks."""
    found = {}
    rows = tables.rows("CraftingDataEnchantQuality")
    for row in sorted(rows, key=lambda row: (row["Rank"] != "1", int(row["ID"]))):
        found.setdefault(int(row["CraftingDataID"]), int(row["SpellItemEnchantmentID"]))
    return found


def enchant_rows(text, spells):
    """The first effect with a row, in effect index order."""
    enchants = text.tables.by_id("SpellItemEnchantment")
    quality = default_enchants(text.tables) if text.tables.client != "wowforever" else {}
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
        row = enchants.get(quality.get(value) if kind == 301 else value)
        if row:
            found[spell] = row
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


def keep_enchants(text, raw):
    """Store the enchant on effect 0. Add `$ec2s1` as `$s1` of the second argument spell."""
    tokens = [(int(m[1] or spell), m) for spell, value in raw for m in ENCHANT.finditer(value)]
    if not tokens:
        return []
    found = enchant_rows(text, {spell for spell, _ in tokens})
    references = []
    for spell, token in tokens:
        if token[2] in {"1", "2", "3"} and token[3] is not None and spell in found:
            argument = int(found[spell][f"EffectArg_{int(token[2]) - 1}"])
            references.append((argument, f"$s{token[3]}"))
    rows = text.level_amounts.effect_rows
    for spell, row in found.items():
        values = amounts(text.level_amounts, row)
        values.extend(row[f"EffectArg_{i}"] for i in range(3))
        values.extend(row[key] for key in ("MinLevel", "MaxLevel", "Duration"))
        values.extend(item_levels(text.tables.client, row))
        previous = rows.get((spell, 0), "counts\t")
        rows[spell, 0] = f"{previous} ec={','.join(map(str, values))}".replace("\t ", "\t")
    return references
