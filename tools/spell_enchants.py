"""The enchant of a raw spell text (`$ec`, clean-room answer 461, 1)."""

import math
import re

from spell_durations import single

ENCHANT = re.compile(r"\$(\d*)ec(\d?)(?:s(\d{0,2}))?", re.I)


def first_quality(tables):
    """Rank is a CraftingQuality ID. IDs 1 and 13 both give tier 1."""
    tiers = tables.by_id("CraftingQuality")
    return {
        int(row["CraftingDataID"]): int(row["SpellItemEnchantmentID"])
        for row in tables.rows("CraftingDataEnchantQuality")
        if tiers[int(row["Rank"])]["QualityTier"] == "1"
    }


def enchant_rows(text, spells):
    """The first effect with a row, in effect index order."""
    enchants = text.tables.by_id("SpellItemEnchantment")
    quality = first_quality(text.tables) if text.tables.client != "wowforever" else {}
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
    """The scaling level comes from the enchant, not from the player."""
    scaling = int(row["ScalingClass"])
    if not scaling:
        return [int(row[f"EffectPointsMin_{i}"]) for i in range(3)]
    level = min(123, max(25, int(row["MaxLevel"])))
    curve = levels.scale_curve(scaling, False)
    scale = single(float(levels.curves[curve][level]))
    points = [single(float(row[f"EffectScalingPoints_{i}"])) for i in range(3)]
    return [math.floor(single(point * scale) + 0.5) for point in points]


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
        previous = rows.get((spell, 0), "counts\t")
        rows[spell, 0] = f"{previous} ec={','.join(map(str, values))}".replace("\t ", "\t")
    return references
