#!/usr/bin/env python3
"""Generate the garrison building catalogue: buildings, plots, specializations and site levels.

Usage: tools/gen_garrison_buildings.py [--cache DIR]
Writes crates/sim-data/data/blizzard/garrison_buildings.tsv (format: tools/garrison_rows.py).

  B  building: ID, Horde name, Alliance name, description, tooltip, garrison type, building type,
     level, build seconds, currency, currency cost, gold cost, Horde and Alliance texture kit,
     icon, followers at most, work orders, ability, flags
  P  plot: ID, name, plot type, two upgrade requirements
  O  building that fits on a plot: plot, building
  N  plot instance: ID, name, plot
  Z  specialization: ID, name, tooltip, building type, type, building level, icon, parameter
  L  site level: ID, site, garrison level, map, town hall x, y, upgrade movie, texture kit,
     building level at most, upgrade cost, upgrade gold cost
  I  plot of a site level: ID, site level, plot instance, marker x, y, marker size
  A  picture of a building on such a plot: building, plot of the site level, offset x, y, atlas
  T  garrison type: ID, expansion, flags, two maps
  M  map of a garrison: ID, name
"""

from garrison_rows import atlas, line, pick, plain_rows, texture_kit, write_catalogue

PLAIN_ROWS = (
    ("P", "GarrPlot", "ID Name PlotType UpgradeRequirement_0 UpgradeRequirement_1"),
    ("O", "GarrPlotBuilding", "GarrPlotID GarrBuildingID"),
    ("N", "GarrPlotInstance", "ID Name GarrPlotID"),
    ("Z", "GarrSpecialization", "ID Name_lang Tooltip_lang BuildingType SpecType RequiredUpgradeLevel IconFileDataID Param_0"),
    ("I", "GarrSiteLevelPlotInst", "ID GarrSiteLevelID GarrPlotInstanceID UiMarkerPos_0 UiMarkerPos_1 UiMarkerSize"),
    ("T", "GarrType", "ID ExpansionID Flags MapIDs_0 MapIDs_1"),
)
BUILDING = "ID HordeName_lang AllianceName_lang Description_lang Tooltip_lang GarrTypeID BuildingType UpgradeLevel BuildSeconds CurrencyTypeID CurrencyQty GoldCost"
SITE_LEVEL = "ID GarrSiteID GarrLevel MapID TownHallUiPos_0 TownHallUiPos_1 UpgradeMovieID"


def building_row(tables, row):
    kits = [texture_kit(tables, row[f"{side}UiTextureKitID"]) for side in ("Horde", "Alliance")]
    return line("B", [*pick(row, BUILDING), *kits, *pick(row, "IconFileDataID MaxAssignments ShipmentCapacity GarrAbilityID Flags")])


def site_level_row(tables, row):
    kit = texture_kit(tables, row["UiTextureKitID"])
    return line("L", [*pick(row, SITE_LEVEL), kit, *pick(row, "MaxBuildingLevel UpgradeCost UpgradeGoldCost")])


def picture_row(tables, row):
    columns = pick(row, "GarrBuildingID GarrSiteLevelPlotInstID MapOffset_0 MapOffset_1")
    return line("A", [*columns, atlas(tables, row["UiTextureAtlasMemberID"])])


GARRISON_MAP = 1 << 26  # `Map.Flags_0`, clean-room answer 523-C


def garrison_map_rows(tables):
    for _, row in sorted(tables.by_id("Map").items()):
        if int(row["Flags_0"]) & GARRISON_MAP:
            yield line("M", pick(row, "ID MapName_lang"))


def catalogue(tables):
    for tag_row, table in ((building_row, "GarrBuilding"), (site_level_row, "GarrSiteLevel"), (picture_row, "GarrBuildingPlotInst")):
        for _, row in sorted(tables.by_id(table).items()):
            yield tag_row(tables, row)
    yield from plain_rows(tables, PLAIN_ROWS)
    yield from garrison_map_rows(tables)


if __name__ == "__main__":
    write_catalogue(__doc__, "buildings", catalogue)
