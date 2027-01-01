# Forever raid targeting, toy use and equipped socket selection

The original Forever 70707 Blizzard consumers invoke these modeled producers; native behavior limits remain UNKNOWN.

## What it must do

- [ ] **INFERRED:** `/targetraid 0` cycles connected raid peers in the existing Retail model's stable name order and refreshes the visible target frame. **VERIFIED:** `Blizzard_ChatFrameBase.toc:18–19` selects `Shared/SlashCommands.lua:534–539`; `TargetScriptDocumentation.lua:168–175` declares `TargetNearestRaidMember`.
- [ ] **INFERRED:** `/usetoy` resolves a full name (ASCII case-insensitive) or item link using the shared toy catalog lookup. For Forever, a present player and an owned, usable toy submit that item's request. An ineligible name does not submit. **VERIFIED:** `Blizzard_ChatFrameBase.toc:18–19,30,39` selects `Mainline/SlashCommandsOverrides.lua:28–33`, which calls `UseToyByName`; publication of that exact name is not found in the pinned generated documentation search.
- [ ] **INFERRED:** EXPANDITEM right-click on a socketed equipped item selects the actual equipment slot and opens the existing socket panel. The displayed item identity and typed, nonzero fixed socket rows follow the supplied equipment record; occupied rows use the equipped item's gem IDs. Unoccupied slots, nonsocketed items and types not supported by the original panel do not open it. **VERIFIED:** `Blizzard_UIPanels_Game.toc:52–60` selects `Camelot/PaperDollFrame.lua:2149–2169` (`SocketInventoryItem`, line 2168) and XML `:46,81,779`; `ItemConstantsDocumentation.lua:550–580` supplies the socket enum and `Blizzard_ItemSocketingUI.lua:7–26,245–290` supplies the supported string keys. The exact legacy global name is not found in the pinned generated documentation search.

## Implementation inventory

- `src/lua_api/globals/targeting_verbs.rs`: existing raid cycle.
- `src/lua_api/globals/font_strings_collection/toy_box.rs`: shared name lookup and request.
- `crates/sim-items/src/c_api/container_socketing.rs`: shared socket selection panel.

## Tests asserting this spec

- `tests/forever_visible_ui_16.rs`: two raid targets, two owned named toy requests, and two equipment slots through their selected Blizzard callbacks.

## Known gaps (current cycle)

- **UNKNOWN:** Native target order and range, named toy publication and settlement, socket inventory global publication, return values, supported socket types, and gem transaction semantics.
- **UNKNOWN:** Native obtainability of the supplied Eye of Midnight and Amulet of the Abyssal Hymn fixtures; they are from the simulator's later-expansion item catalog and not a claim about Forever loot.

## Out of scope

- Toy cooldowns and effects, spatial target ordering, gem settlement, and changes to Retail targeting or toy behavior.

## Retail equipped socket selection

INFERRED: Retail shares the modeled equipment socket selection policy above. The active `Blizzard_UIPanels_Game_Mainline.toc` selects `Mainline/PaperDollFrame.lua:1685` and calls `SocketInventoryItem` for the equipped slot. No generated Retail declaration was found. `retail_visible_ui_audit6::retail_equipment_click_opens_each_socketed_item` reuses the original click fixture for two distinct item slots and a nonsocketed control. Native validation and settlement remain UNKNOWN.
