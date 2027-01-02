"""The amounts that the rank of a talent changes, for gen_item_effect_texts.py (clean room answers 440 and 441).

A row of data/blizzard/item_effect_texts/<client>-talent-points.tsv is `definition.effect`, the operation, the curve type and the
points `rank:value` of the curve in their order. The effect counts from 1. src/spell_amounts/talent_points.rs reads it.
"""

import collections
import re
from typing import NamedTuple

CLIENTS = ("retail", "ptr", "wowforever")
# VERIFIED (answer 440, a): 0 is the value of the effect, 1 multiplies the value; the others change nothing.
OPERATIONS = {"0", "1"}
LINEAR, BEZIER = "0", "2"
INCLUDED_TEXT = re.compile(r"\$@spell(?:desc|aura)(\d+)")


class Change(NamedTuple):
    operation: str
    curve_type: str
    points: tuple


def changes(tables):
    """`{(definition, effect from 0): Change}`. VERIFIED: a later row of the same effect replaces the earlier one, and
    the points have the order of OrderIndex. INFERRED: the client reads the rows by ID."""
    types = {row["ID"]: row["Type"] for row in tables.rows("Curve")}
    points = collections.defaultdict(list)
    for row in sorted(tables.rows("CurvePoint"), key=lambda row: int(row["OrderIndex"])):
        points[row["CurveID"]].append((float(row["Pos_0"]), float(row["Pos_1"])))
    found = {}
    for row in sorted(tables.rows("TraitDefinitionEffectPoints"), key=lambda row: int(row["ID"])):
        curve = row["CurveID"]
        change = Change(row["OperationType"], types.get(curve, "none"), tuple(points[curve]))
        found[(int(row["TraitDefinitionID"]), int(row["EffectIndex"]))] = change
    return {key: change for key, change in found.items() if change.operation in OPERATIONS}


def changeable_effects(tables, found):
    """`{(spell, effect from 0)}`: the effects of the spell and the visible spell of a definition. VERIFIED (answer 440,
    c): in the text of a talent the same places of the spells whose texts it contains change too."""
    if not found:
        return set()
    texts = {
        int(row["ID"]): f"{row['Description_lang']} {row['AuraDescription_lang']}" for row in tables.rows("Spell")
    }
    definitions = tables.by_id("TraitDefinition")
    effects = set()
    for definition, effect in found:
        row = definitions[definition]
        spells = [int(row["SpellID"]), int(row["VisibleSpellID"]), *included(row["OverrideDescription_lang"] or "")]
        while spells:
            spell = spells.pop()
            if spell in texts and (spell, effect) not in effects:
                effects.add((spell, effect))
                spells += included(texts[spell])
    return effects


def included(text):
    return [int(spell) for spell in INCLUDED_TEXT.findall(text)]


def is_readable(change):
    """The method depends on the type and the number of points (answer 441). The simulator has the methods that occur:
    lines, and the quadratic Bezier curve."""
    count = len(change.points)
    return change.curve_type == LINEAR and count >= 2 or change.curve_type == BEZIER and count == 3


def point_rows(found):
    for (definition, effect), change in sorted(found.items()):
        if not is_readable(change):
            kind = f"type {change.curve_type} with {len(change.points)} points"
            raise ValueError(f"definition {definition}, effect {effect + 1}: no method for a curve of {kind}")
        points = " ".join(f"{rank:.9g}:{value:.9g}" for rank, value in change.points)
        yield f"{definition}.{effect + 1}\t{change.operation}\t{change.curve_type}\t{points}\n"
