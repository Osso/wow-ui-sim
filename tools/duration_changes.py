"""What changes the duration and the period of a spell in a text on Retail, PTR and Forever: clean room answers 713, B
and 718, C.

The fields of a row `lasts` of gen_item_effect_texts.py: `haste=1`, `flat=` and `percent=` with the effects
`spell.effect` (the effect from 1) that change the duration, and `foreign=1` if they also do so in the text of an aura
of another unit. The fields of an effect whose total (`$o`) can change: `every=` with the period in milliseconds,
`longer=1` for one more tick, and `haste=1`, `flat=` and `percent=` for the period. crates/sim-base/src/spell_description_resolver/duration.rs reads them.
"""

import collections

from spell_durations import has

# The aura types that change a value of spells, and the numbers of the changed values in EffectMiscValue_0.
BY_MASK, BY_LABEL = {"107": "flat", "108": "percent"}, {"219": "flat", "218": "percent"}
DURATION, PERIOD = "1", "19"
# Attributes of SpellMisc.
UNCHANGED, HASTED, SPELL_HASTE, HASTE = (3, 0x20000000), (8, 0x20000), (5, 0x2000), (8, 0x400000)
FOREIGN = (14, 0x4)
# The aura types that haste needs in a spell without a period.
HASTED_AURAS = {"179", "183", "218", "353"}
MASKS = range(4)


class DurationChanges:
    def __init__(self, tables, effects, misc):
        self.misc = misc
        self.options = {int(row["SpellID"]): row for row in tables.rows("SpellClassOptions")}
        self.labels = collections.defaultdict(set)
        for row in tables.rows("SpellLabel"):
            self.labels[int(row["SpellID"])].add(row["LabelID"])
        self.by_set, self.by_label = collections.defaultdict(list), collections.defaultdict(list)
        self.hasted = set()
        for (spell, index), effect in sorted(effects.items()):
            self.add(spell, index, effect)

    def add(self, spell, index, effect):
        aura = effect["EffectAura"]
        if int(effect["EffectAuraPeriod"]) or aura in HASTED_AURAS:
            self.hasted.add(spell)
        value = effect["EffectMiscValue_0"]
        if value not in (DURATION, PERIOD):
            return
        if aura in BY_MASK and spell in self.options:
            self.by_set[(value, self.options[spell]["SpellClassSet"])].append((BY_MASK[aura], spell, index, effect))
        if aura in BY_LABEL:
            self.by_label[(value, effect["EffectMiscValue_1"])].append((BY_LABEL[aura], spell, index))

    def has_haste(self, spell):
        misc = self.misc.get(spell)
        return spell in self.hasted and has(misc, HASTED) and self.has_hasted_period(spell)

    def has_hasted_period(self, spell):
        """INFERRED for `$o`: the attributes that haste needs for the duration, without the one of the duration."""
        misc = self.misc.get(spell)
        return has(misc, SPELL_HASTE) or has(misc, HASTE)

    def effects(self, spell, value=DURATION):
        """`(field, changing spell, effect from 0)`"""
        found = {change for label in self.labels.get(spell, ()) for change in self.by_label[(value, label)]}
        if spell in self.options:
            own = self.options[spell]
            same_set = self.by_set[(value, own["SpellClassSet"])]
            found |= {change[:3] for change in same_set if shares_bit(own, change[3])}
        return sorted(found)

    def fields(self, spell):
        """Empty for a duration that nothing changes."""
        if has(self.misc.get(spell), UNCHANGED):
            return {}
        effects = self.effects(spell)
        fields = with_effects(self.has_haste(spell), effects)
        if effects and has(self.misc.get(spell), FOREIGN):
            fields["foreign"] = "1"
        return fields

    def period_fields(self, spell):
        """Empty for a period that nothing changes."""
        if has(self.misc.get(spell), UNCHANGED):
            return {}
        return with_effects(self.has_hasted_period(spell), self.effects(spell, PERIOD))


def with_effects(has_haste, effects):
    fields = {"haste": "1"} if has_haste else {}
    for field, other, index in effects:
        fields[field] = ",".join(filter(None, (fields.get(field), f"{other}.{index + 1}")))
    return fields


def shares_bit(options, effect):
    return any(int(options[f"SpellClassMask_{i}"]) & int(effect[f"EffectSpellClassMask_{i}"]) for i in MASKS)
