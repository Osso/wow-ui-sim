# Minimap filter default

Retail `Blizzard_APIDocumentationGenerated/MinimapDocumentation.lua:136-148` declares `C_Minimap.IsFilteredOut(filterType)` with a required `MinimapTrackingFilter` argument and a Boolean result. `Blizzard_WorldMap/Blizzard_WorldMapTemplates.lua:97` reads it from `WorldMapFilterMixin:Get`.

## Best-guess basis (best-guess, native UNKNOWN)

Retail and Forever use the static tracking catalog and per-environment mask in `c_api::c_minimap_tracking`; legacy profiles have no supplied tracking catalog. The mask and filter queries are independent of the view radius.

## Forever static filters

Forever exposes eligible static tracking rows in native order. Their filter bits, texture IDs, class restrictions and signed subtypes come from the 1.60.1.70707 native evidence. The initial mask comes from `minimapTrackedInfov4`, or 2162728 when unavailable, restricted to eligible rows. `IsFilteredOut` tests whether any requested bit is enabled; zero is not filtered out. Changes update the in-memory mask.

Forever 1.60.1.70707 WM77b establishes the CVar default as 2162728. `SetTracking` changes only the selected static bit. `ClearAllTracking` clears static bits 0–24 even without a player, preserving unrelated high bits. Neither operation immediately writes the CVar.

Dynamic tracking spell effects, persistence triggers and notification timing remain unknown; initialization from the CVar does not establish persistence after a change.

## Filter limit and class rows

VERIFIED (answer 462): PTR 12.1.7 and Forever accept filters 0 to 33554431, Retail 12.1.5 accepts 0 to 8388607. `TrainerClass` (8388608) and `VendorAmmo` (16777216) have a row on PTR and Forever and none on Retail. `TrainerClass` has no class limit. INFERRED: `VendorAmmo` is for warrior, hunter and rogue, `VendorPoison` for rogue. The class masks of the rows use bit `1 << class ID`.

## Supplied view radius (INFERRED)

`MinimapDocumentation.lua:127` in both the Retail and Forever pins declares `GetViewRadius`. Both `Blizzard_HybridMinimap.toc:5` select the XML, which includes `Blizzard_HybridMinimap.lua` at line 3. The original `HybridMinimapMixin:UpdateZoom` at lines 99–105 treats the value as a radius in world yards. A positive finite host observation sets this input without changing tracking bits or the map's art data. The simulator preserves its existing 200-yard initial scenario; native zoom/radius mapping and native default remain unknown.

## Hidden quest offers

Both pins declare `C_Minimap.IsTrackingHiddenQuests` in `MinimapDocumentation.lua:193`. The selected original `QuestOfferDataProvider.lua:95` hides a hidden offer when this returns false. **VERIFIED for native Retail 70688 and Forever 70707 (R88h139):** the live mask's Trivial Quests bit is 1024, off by default; no player context stages false. Using the same rule in Retail 70783 is **INFERRED**. This query reads the live tracking mask after initialization, including mutations via `C_Minimap.SetTracking`, not a separate CVar.

## Tests

`blizzard_world_map_loads::world_map_tracking_filters_default_to_visible` builds the original Blizzard filter table, reads two filters through `Get`, and checks invalid input.

`api_gaps_47_consumers::original_quest_offer_tracks_hidden_quest_mask` enables and disables the tracking row and observes the original World Map pin.

`c_api::c_minimap_tracking::tests::class_limits_select_the_poison_ammo_and_trainer_rows` reads the rows of five classes and the filter limit of the client.

## Known gaps

The initial PTR mask uses the Retail value; the native value is UNKNOWN.

Dynamic tracking spell entries and native persistence/notification timing are not established. The initialized-default query is specified in [world-map API inputs](world-map-api-inputs.md).
