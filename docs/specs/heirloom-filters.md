# Heirloom journal filters

Retail and Forever share collection-status and source filters. All are checked by default. The legacy individual getters/setters and `C_HeirloomInfo` aggregate queries and setters share the same state. The displayed counts and index queries exclude rows whose status or source is unchecked. `A_Admin.SetHeirloomItemSources(json)` supplies the item-ID to source-ID map and resets source checks; unassigned rows have no source restriction. A valid source is one supplied by the host. `SetDefaultFilters` resets collection and source checks.

INFERRED best guess from both pinned `HeirloomInfoDocumentation.lua` (Retail:10,19,43,52; Forever:10,19,52,61) and [Warcraft Wiki API index](https://warcraft.wiki.gg/wiki/API). `Blizzard_Collections/Mainline/Blizzard_HeirloomCollection.lua`:117–158,672–689 uses the default callback and filter functions. Forever's Classic consumer uses the individual getters and displayed count at 115–120,288,686–689.
