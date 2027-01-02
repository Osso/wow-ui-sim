"""Generate data/blizzard/aura_stat_changes.tsv: the fixed amounts of `C_Spell.GetAuraStatChanges`.

Rows: the Apply Aura effects of SpellEffect at difficulty 0. The aura types and the truncation are VERIFIED
(clean-room answer 647, K). Only PTR has the maximum power type 418 and the stat changes. Amounts that depend on
a level (base points 0) are not written.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/aura_stat_changes.tsv"
CLIENTS = ("retail", "ptr", "wowforever")
APPLY_AURA = "6"
HEALTH_AURA = "34"
POWER_AURA = "35"
MAX_POWER_AURA = "418"
STAT_AURA = "29"
ATTACK_POWER_AURA = "99"
CRIT_AURAS = ("52", "290")
MELEE_HIT_TAKEN_AURA = "184"
STAT_CLIENT = "ptr"


def add_change(changes, client, row):
    aura, amount = row["EffectAura"], int(float(row["EffectBasePointsF"]))
    if aura == HEALTH_AURA:
        changes["health"] += amount
    elif aura == POWER_AURA or (aura == MAX_POWER_AURA and client == STAT_CLIENT):
        powers, power = changes["powers"], int(row["EffectMiscValue_0"])
        powers[power] = powers.get(power, 0) + amount
    elif client != STAT_CLIENT:
        return
    elif aura == STAT_AURA:
        changes["largest stat"] = max(changes["largest stat"], amount)
    elif aura == ATTACK_POWER_AURA:
        changes["attack power"] += amount
    elif aura in CRIT_AURAS:
        changes["crit"] += amount
    elif aura == MELEE_HIT_TAKEN_AURA:
        changes["hit"] -= amount


def spell_cells(changes):
    """Health, powers as `type:amount`, stat, crit, melee hit taken; None without a change."""
    powers = ",".join(f"{power}:{amount}" for power, amount in sorted(changes["powers"].items()) if amount)
    stat = changes["largest stat"] + changes["attack power"]
    amounts = [changes["health"], stat, changes["crit"], changes["hit"]]
    if not powers and not any(amounts):
        return None
    health, *stats = map(str, amounts)
    return [health, powers or "-", *stats]


def client_lines(client, rows):
    found = {}
    for row in rows:
        if row["Effect"] == APPLY_AURA and row["DifficultyID"] == "0":
            empty = {"health": 0, "powers": {}, "largest stat": 0, "attack power": 0, "crit": 0, "hit": 0}
            add_change(found.setdefault(int(row["SpellID"]), empty), client, row)
    cells = ((spell, spell_cells(changes)) for spell, changes in sorted(found.items()))
    return ["\t".join([client, str(spell), *row]) for spell, row in cells if row]


def main():
    cache = cache_argument(__doc__)
    lines = [
        "# Fixed aura amounts of https://wago.tools/db2 (SpellEffect)",
        "# client, spell, health, powers (type:amount), largest stat, crit percent, melee hit chance taken",
    ]
    for client in CLIENTS:
        tables = Tables(client, cache)
        rows = client_lines(client, tables.rows("SpellEffect"))
        lines.append(f"# {client} build {tables.build}, sha256 {tables.used['SpellEffect']}")
        lines += rows
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
