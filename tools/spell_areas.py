"""The radius of a spell effect, for gen_item_effect_texts.py."""

# VERIFIED (clean room answer 366, c): the second radius counts before the first one; `$rad` and `$RAD` read one of
# them.
FIRST, SECOND = "EffectRadiusIndex_0", "EffectRadiusIndex_1"
COLUMNS = {"a": (SECOND, FIRST), "A": (SECOND, FIRST), "rad": (FIRST,), "RAD": (SECOND,)}
# An effect or an aura that makes an area trigger, whose size replaces a radius that is not there.
TRIGGER_EFFECTS, TRIGGER_AURAS = {"179", "183", "349"}, {"395"}
# AreaTriggerCreateProperties.ShapeType: the table of the shape and its column. INFERRED: the numbers of the shapes.
SHAPES = {"0": ("AreaTriggerSphere", "MaxRadius"), "4": ("AreaTriggerCylinder", "Radius")}


class SpellAreas:
    def __init__(self, tables):
        self.tables = tables
        self.radii = tables.by_id("SpellRadius")

    def radius(self, effect, code):
        for column in COLUMNS[code]:
            row = self.radii.get(int(effect[column]))
            if row and float(row["Radius"]):
                return float(row["Radius"])
        makes_trigger = effect["Effect"] in TRIGGER_EFFECTS or effect["EffectAura"] in TRIGGER_AURAS
        return self.trigger_radius(int(effect["EffectMiscValue_0"])) if makes_trigger else 0.0

    def trigger_radius(self, trigger):
        shape = self.tables.by_id("AreaTriggerCreateProperties")[trigger]
        table, column = SHAPES[shape["ShapeType"]]
        return float(self.tables.by_id(table)[int(shape["StartShapeID"])][column])
