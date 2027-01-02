"""Generate data/blizzard/mount_capabilities.tsv: the capabilities of the mount types and their speeds.

Clean room answer 498: `$j1g`, `$j1f` and `$j1s` of an aura text read the first Apply Aura effect of type
32, 207 or 58 of the capability's ModSpellAuraID spell. Wrath is left out: its behavior is unknown.
PlayerConditionID and FlightCapabilityID are not written: the simulator does not read them.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument
from gen_item_use import effect_build

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/mount_capabilities.tsv"
CLIENTS = ("retail", "ptr", "wowforever", "mists")
APPLY_AURA = "6"
SPEED_AURAS = ("32", "207", "58")
NEEDS = ("ReqRidingSkill", "ReqSpellAuraID", "ReqSpellKnownID", "ReqMapID", "ReqAreaID")


def speeds_by_spell(rows):
    """The amounts for ground, flight and swimming by spell."""
    found = {}
    for row in sorted(rows, key=lambda row: int(row["EffectIndex"])):
        if row["Effect"] == APPLY_AURA and row["EffectAura"] in SPEED_AURAS and row["DifficultyID"] == "0":
            amounts = found.setdefault(row["SpellID"], {})
            amounts.setdefault(row["EffectAura"], int(float(row["EffectBasePointsF"])))
    return {spell: [amounts.get(aura, 0) for aura in SPEED_AURAS] for spell, amounts in found.items()}


def client_lines(tables):
    speeds = speeds_by_spell(tables.rows("SpellEffect"))
    capabilities = tables.by_id("MountCapability")
    types = {}
    for row in tables.rows("MountTypeXCapability"):
        types.setdefault(int(row["MountTypeID"]), []).append((int(row["OrderIndex"]), int(row["MountCapabilityID"])))
    for number, row in sorted(capabilities.items()):
        values = [number, row["Flags"], *(row[need] for need in NEEDS)]
        yield ["capability", *values, *speeds.get(row["ModSpellAuraID"], (0, 0, 0))]
    for mount_type, places in sorted(types.items()):
        yield ["type", mount_type, *(number for _, number in sorted(places) if number in capabilities)]


def main():
    cache = cache_argument(__doc__)
    lines = [
        "# Mount capabilities of https://wago.tools/db2 (MountCapability, MountTypeXCapability, SpellEffect)",
        "# client, capability, ID, flags, riding skill, aura, known spell, map (-1: any), area, ground, flight, swim",
        "# client, type, ID, capabilities in their order",
    ]
    for client in CLIENTS:
        tables = Tables(client, cache, effect_build(client))
        rows = ["\t".join(map(str, [client, *line])) for line in client_lines(tables)]
        lines.append(f"# {client} build {tables.build}, sha256 {tables.used['MountCapability']}")
        lines += rows
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
