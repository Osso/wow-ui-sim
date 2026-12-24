# Classic tooltip setters

`GameTooltip:SetEquipmentSet` and `SetAchievementByID` on clients that do not declare `C_TooltipInfo`. Source: `src/lua_api/frame/methods/widgets/tooltip/content.rs`.

## What it must do

### Methods per client

| Client | Method | Stock caller |
|---|---|---|
| Mists | `SetEquipmentSet(setID)` | `Blizzard_CharacterFrame/Cata/PaperDollFrame.lua:3428` |
| Mists | `SetAchievementByID(id)` | `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:753` |
| Wrath | `SetEquipmentSet(name)` | `FrameXML/PaperDollFrame.lua:2320` |

Era and Anniversary register neither method: their TOCs select no caller. Wrath has no `SetAchievementByID` caller.

### Mists

The native facts are VERIFIED for Mists 5.5.4.70631 (clean room answer 195, static analysis). Neither method returns a value.

- [ ] `SetEquipmentSet` takes a set ID, a numeric string or an exact, case-sensitive set name. Another argument type raises a usage error (the usage text of the simulator is UNVERIFIED).
- [ ] The rows of a saved set, without wrap: the name (`HIGHLIGHT_FONT_COLOR`) with `ITEMS_VARIABLE_QUANTITY` (`NORMAL_FONT_COLOR`) on the right, then `ITEMS_EQUIPPED`, `ITEMS_IN_INVENTORY` and `ITEM_SLOTS_IGNORED`, each only with a nonzero count, then one `ITEM_MISSING` per missing slot in reverse slot order.
- [ ] The total is equipped plus inventory plus missing. A saved item that is worn in any slot counts as equipped. An empty saved slot is not missing, and the ranged slot is skipped. When fewer copies are owned than slots save, the lower slot number takes the item (INFERRED). Rings and trinkets use the `*_UNIQUE` slot labels.
- [ ] An unknown set keeps the old content and runs no script.
- [ ] `SetAchievementByID` takes a number or a numeric string. Another argument does nothing. An unknown ID raises `Achievement ID %d not found` and keeps the old content.
- [ ] The rows of an achievement: name, blank, status, blank, wrapped description, with the colors `HIGHLIGHT_FONT_COLOR`, `NORMAL_FONT_COLOR`, `FRIENDLY_STATUS_COLOR`, `NORMAL_FONT_COLOR`, `HIGHLIGHT_FONT_COLOR`.
- [ ] The matching `OnTooltipSetEquipmentSet` or `OnTooltipSetAchievement` script runs on the new lines, before the tooltip shows.

## Tests asserting this spec

- `tests/classic_tooltip_setters.rs` (Mists)

## Known gaps (current cycle)

- [ ] UNKNOWN: where the client searches for a saved item. The simulator searches the modeled bags, and it knows a saved item by its item ID only.
- [ ] The achievement criteria rows are not modeled. The record flags that suppress an achievement tooltip are not modeled.
- [ ] Mists has no records for achievements 7433 and 6566 of the stock pet slot requirements, so their hovers raise the unknown-ID error. The stock journal does not show these frames: Mists `C_PetJournal.GetPetLoadOutInfo` reports no slot as locked.
