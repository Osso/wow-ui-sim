# Active Azerite item

`C_AzeriteItem.HasActiveAzeriteItem` reports whether a Heart-of-Azeroth record exists, consistent with `FindActiveAzeriteItem`. `A_Admin.SetActiveAzeriteItem(json)` supplies that existing record (itemLocation, currentXp, maxXp, powerLevel, unlimitedPowerLevel, unlimitedUnlocked, atMaxLevel, enabled); JSON null clears it.

INFERRED best guess from pinned Retail and Forever `AzeriteItemDocumentation.lua`:67, [Warcraft Wiki API index](https://warcraft.wiki.gg/wiki/API), and `Blizzard_FrameXML/AzeriteEmpoweredItemDataSource.lua`:74 (the original data source treats an equipped item as a preview if there is no active Heart).
