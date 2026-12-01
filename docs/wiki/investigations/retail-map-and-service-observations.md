# Retail map and service observations

Three Retail UI consumers depended on empty compatibility results or an absent producer. The simulator now keeps their source observations in Rust; the original UI still decides what to show.

## World-map highlight

**VERIFIED (70783):** `Blizzard_WorldMap_Mainline.toc:3,13` loads the WorldMap XML with `Blizzard_SharedMapDataProviders`; that addon's Mainline TOC line 22 selects `MapHighlightDataProvider.xml`, whose line 3 loads the Lua. `Blizzard_WorldMap.lua:183` adds the provider. Its original pin reads the pointer at `MapHighlightDataProvider.lua:49–54` and applies, shows, or hides the supplied artwork at lines 54–95. The Rust query separates per-map hit regions from the artwork's placement and crop. **VERIFIED (70688; R88h140):** native candidate scans test inclusive rectangles and calculate squared center distance. **INFERRED:** use the nearest supplied center with first-input tie order. **UNKNOWN:** native qualification across both scans and traversal priority. The Maelstrom and Shadowlands fixtures use 70783 `UiMapLink` bounds and `UiMapArt`/link override file IDs; scenario crops do not claim native projection.

**VERIFIED (70783 consumer):** the XML highlight pin does not enable mouse input; its `OnUpdate` still calls `IsMouseOver()` on line 30. **INFERRED (Retail and Forever public ScriptRegion contract):** the region method tests pointer geometry without requiring click or motion eligibility. Hit-grid and event delivery filters are unchanged.

## Dungeon Finder role incentives

**VERIFIED (70783):** `Blizzard_GroupFinder_Mainline.toc:5–7,12,14–15` selects the Mainline LFD panel and its shared reward code. `Mainline/LFDFrame.lua:165–180` asks for each shortage tier and only forwards eligible, nonzero rewards to each marked role. `Shared/LFGFrame.lua:526–543` shows or hides the incentive icon and border. The Rust model owns supplied records per dungeon and tier. **VERIFIED (70688; R88h140):** a valid-but-empty lookup returns eight values, unlike an invalid dungeon or rejected tier. **UNKNOWN:** the native writer and the meaning of the last number.

## Client scene visibility

**VERIFIED (70783):** the eager Mainline `Blizzard_ClientSceneVisManager.toc:2–5` selects the original Lua and XML. Its XML registers the frame scripts; `Blizzard_ClientSceneVisManager.lua:10–26` reacts to both scene events and activates the original unit-frame and cooldown-viewer filters only for a minigame scene. Simulated host updates change active type membership before notifying the existing manager. **VERIFIED (70688; R88h140):** nil means any active type, not only the default scene. **UNKNOWN:** exact native replacement ordering and real-client coexistence.

## Sources

- [Map highlight contract](../../specs/map-pointer-highlights.md)
- [LFG reward writer and role incentive contract](../../specs/lfg-reward-writer.md#dungeon-finder-role-incentives)
- [Client scene visibility contract](../../specs/client-scene-visibility.md)
- `R88h140` native evidence; exact-build original consumer references above.

## See Also

- [[consumer-selection-and-red-proof]] — TOC selection and observable rejection checks.
