"""Generate data/aura_stat_changes.tsv: the fixed amounts of `C_Spell.GetAuraStatChanges`.

Rows: the Apply Aura effects of SpellEffect at difficulty 0. INFERRED: which aura types count, that amounts of
one kind add up, and that `maxStatChange` is the largest change of one stat or of the attack power.
Amounts that depend on a level (base points 0) are not written.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument

OUTPUT = Path(__file__).resolve().parent.parent / "data/aura_stat_changes.tsv"
CLIENTS = ("retail", "ptr", "wowforever")
APPLY_AURA = "6"
HEALTH_AURAS = ("34", "230", "250")
POWER_AURA = "35"
STAT_AURA = "29"
ATTACK_POWER_AURA = "99"
CRIT_AURAS = ("52", "290")
MELEE_HIT_TAKEN_AURA = "184"


def change_kind(aura, misc):
    """The kind of the change, and the power type or the stat."""
    if aura in HEALTH_AURAS:
        return "health", ""
    if aura in CRIT_AURAS:
        return "crit", ""
    kinds = {POWER_AURA: "power", STAT_AURA: "stat"}
    if aura in kinds:
        return kinds[aura], misc
    return {ATTACK_POWER_AURA: "stat", MELEE_HIT_TAKEN_AURA: "hit"}.get(aura), "attack power"


def changes_by_spell(rows):
    found = {}
    for row in rows:
        amount = float(row["EffectBasePointsF"])
        if row["Effect"] != APPLY_AURA or row["DifficultyID"] != "0" or not amount:
            continue
        kind, key = change_kind(row["EffectAura"], row["EffectMiscValue_0"])
        if kind:
            amounts = found.setdefault(int(row["SpellID"]), {}).setdefault(kind, {})
            amounts[key] = amounts.get(key, 0) + amount
    return found


def spell_line(changes):
    """Health, powers as `type:amount`, stat, crit, melee hit taken."""
    single = {kind: max(changes.get(kind, {"": 0}).values(), key=abs) for kind in ("health", "stat", "crit", "hit")}
    powers = ",".join(f"{power}:{amount:g}" for power, amount in sorted(changes.get("power", {}).items()))
    return [f"{single['health']:g}", powers or "-", *(f"{single[kind]:g}" for kind in ("stat", "crit", "hit"))]


def main():
    cache = cache_argument(__doc__)
    lines = [
        "# Fixed aura amounts of https://wago.tools/db2 (SpellEffect)",
        "# client, spell, health, powers (type:amount), largest stat, crit percent, melee hit chance taken",
    ]
    for client in CLIENTS:
        tables = Tables(client, cache)
        changes = changes_by_spell(tables.rows("SpellEffect"))
        lines.append(f"# {client} build {tables.build}, sha256 {tables.used['SpellEffect']}")
        lines += ["\t".join([client, str(spell), *spell_line(row)]) for spell, row in sorted(changes.items())]
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
