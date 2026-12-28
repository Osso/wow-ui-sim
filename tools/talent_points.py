"""The amounts that the rank of a talent changes, for gen_item_effect_texts.py (clean room answers 440 and 441).

A row of data/item_effect_texts/<client>-talent-points.tsv is `definition.effect`, the operation, the curve type and the
points `rank:value` of the curve in their order. The effect counts from 1. src/spell_amounts/talent_points.rs reads it.
"""

import collections
from typing import NamedTuple

CLIENTS = ("retail", "ptr", "wowforever")
# VERIFIED (answer 440, a): 0 is the value of the effect, 1 multiplies the value; the others change nothing.
OPERATIONS = {"0", "1"}
LINEAR, BEZIER = "0", "2"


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
