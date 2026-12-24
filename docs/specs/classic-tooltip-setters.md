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

- [ ] `SetEquipmentSet` shows the summary of [tooltip-equipment-set.md](tooltip-equipment-set.md), from the saved set.
- [ ] `SetAchievementByID` takes a number or a pure ASCII-digit string (the stock caller passes a string) and shows the achievement rows of [tooltip-pet-journal-unlock.md](tooltip-pet-journal-unlock.md): name, blank, status, blank, wrapped description. INFERRED.
- [ ] After the lines are set, the matching `OnTooltipSetEquipmentSet` or `OnTooltipSetAchievement` script runs. INFERRED order.
- [ ] An unknown set or achievement ID gives no lines and runs no script. EMULATED.

## Tests asserting this spec

- `tests/classic_tooltip_setters.rs` (Mists)

## Known gaps (current cycle)

- [ ] UNVERIFIED (native): argument types, line order, colors and the unknown-ID result of both methods.
- [ ] UNVERIFIED: the equipment summary lists each slot that has no saved item as missing, and lists no lost saved item.
- [ ] Mists has no records for achievements 7433 and 6566 of the stock pet slot requirements, so their hovers show nothing.
- [ ] Mists `C_PetJournal.GetPetLoadOutInfo` reports no slot as locked, so the stock journal does not show the requirement frames.
