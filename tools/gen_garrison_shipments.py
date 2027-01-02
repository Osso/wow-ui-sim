#!/usr/bin/env python3
"""Generate the catalogue of garrison work orders: containers, orders and what they cost.

Usage: tools/gen_garrison_shipments.py [--cache DIR]
Writes crates/sim-data/data/blizzard/garrison_shipments.tsv (format: tools/garrison_rows.py).

  C  container: ID, description, pending text, texture kit, garrison type, building type,
     capacity, medium and large threshold, faction (-1 is both), container of the other faction
  O  order: ID, container, item that it shows, treasure, spell, spell at the end, seconds,
     orders at most, follower that it gives, flags
  R  item that the spell of an order takes: spell, item, count
  U  currency that the spell of an order takes: spell, currency, count
"""

from garrison_rows import line, pick, plain_rows, texture_kit, write_catalogue

ORDERS = (("O", "CharShipment", "ID ContainerID DummyItemID TreasureID SpellID OnCompleteSpellID Duration MaxShipments GarrFollowerID Flags"),)
REAGENT_SLOTS = range(8)


def container_row(tables, row):
    kit = texture_kit(tables, row["UiTextureKitID"])
    rules = pick(row, "GarrTypeID GarrBuildingType BaseCapacity MediumThreshold LargeThreshold Faction CrossFactionID")
    return line("C", [*pick(row, "ID Description_lang PendingText_lang"), kit, *rules])


def reagent_rows(tables, spells):
    for _, row in sorted(tables.by_id("SpellReagents").items()):
        for slot in REAGENT_SLOTS:
            if row["SpellID"] in spells and int(row[f"Reagent_{slot}"]):
                yield line("R", pick(row, f"SpellID Reagent_{slot} ReagentCount_{slot}"))


def currency_rows(tables, spells):
    for _, row in sorted(tables.by_id("SpellReagentsCurrency").items()):
        if row["SpellID"] in spells:
            yield line("U", pick(row, "SpellID CurrencyTypesID CurrencyCount"))


def catalogue(tables):
    for _, row in sorted(tables.by_id("CharShipmentContainer").items()):
        yield container_row(tables, row)
    yield from plain_rows(tables, ORDERS)
    spells = {row["SpellID"] for row in tables.rows("CharShipment")}
    yield from reagent_rows(tables, spells)
    yield from currency_rows(tables, spells)


if __name__ == "__main__":
    write_catalogue(__doc__, "shipments", catalogue)
