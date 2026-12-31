# Classic tooltip setters

The content setters of `GameTooltip` on clients that do not declare `C_TooltipInfo`. Source: `src/lua_api/frame/methods/widgets/tooltip/content.rs` and `native_setters.rs`.

## What it must do

### The end of each content setter (Mists, Era, Anniversary)

VERIFIED for Mists 5.5.4.70631 (clean room answer 345, part 1), INFERRED for Era and Anniversary. Wrath shows the tooltip at once, also without an owner. On Retail, PTR and Forever these setters are stock Lua.

- [ ] A setter clears the tooltip (`OnTooltipCleared` only if it had rows), adds the rows, runs its `OnTooltipSet*` script and then does what the Lua `Show` does. A hidden tooltip is still hidden while that script runs.
- [ ] `OnShow` runs only for a hidden tooltip with an owner and rows. Without an owner, `Show` hides: the new rows go and `OnTooltipCleared` runs again.
- [ ] `SetPetAction` and `SetPossession` of a command add their rows below the present rows.
- [ ] INFERRED: a setter whose source is empty, for example `SetInventoryItem` of an empty slot, clears and hides the tooltip but keeps the owner, because the stock paper doll then calls `SetText`.

| Setter | Result | Without data | Bad argument |
|---|---|---|---|
| `SetItemByID(itemID)` | `false`; true only for a timed line, which no item has here | the row `RETRIEVING_ITEM_INFO` in `ERROR_COLOR`, `OnTooltipSetItem`, `Show` | `Usage: <name>:SetItemByID(ID)` |
| `SetSpellByID(spellID)` | true (INFERRED) | clears, then hides; `false`; no script | `Invalid spell ID in <name>:SetSpellByID`, also for a negative ID |
| `SetUnit(unit)` | true (INFERRED) | no GUID: no change, `false`; no unit data: clears, then hides, `false` | `Usage: <name>:SetUnit("unit"[, hideStatus])` |
| `SetHyperlink(link)` | nothing | an item as `SetItemByID`; an ID of zero or less: no change | `Usage: <name>:SetHyperlink(link)` |

- [ ] An item or spell ID can be a numeric string.
- [ ] `SetSpellBookItem(slot, "spell")` runs `OnTooltipSetSpell` (INFERRED on all of these clients and on Wrath). `GetSpell` then gives the name and ID of the spell of the slot. On Mists it is the replacing spell of a glyph ([spell overrides](spell-overrides.md)), also after `SetSpellByID` of the base (VERIFIED: answers 241 and 638; the numeric base INFERRED). Tests: `a_glyph_replaces_a_known_spell_while_a_socket_has_it`, `tests/classic_class_trainer.rs`.
- [ ] `SetHyperlink` of the item that the visible tooltip shows hides the tooltip. The item ID decides (INFERRED).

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
- `tests/tooltip_setter_show.rs` (Mists, Era, Anniversary)

## Known gaps (current cycle)

- [ ] `SetHyperlink` raises no `Unknown link type` and no `Invalid Item Hyperlink.`: the parser cannot tell an unknown type from a type without a model, so such a link changes nothing.
- [ ] Mists hides the tooltip also for the link of the shown currency, enchant or mount. The tooltip does not keep these.
- [ ] Offline players have no `PLAYER_OFFLINE` row.
- [ ] UNKNOWN: where the client searches for a saved item. The simulator searches the modeled bags, and it knows a saved item by its item ID only.
- [ ] The achievement criteria rows are not modeled. The record flags that suppress an achievement tooltip are not modeled.
- [ ] Mists has no records for achievements 7433 and 6566 of the stock pet slot requirements, so their hovers raise the unknown-ID error. The stock journal does not show these frames: Mists `C_PetJournal.GetPetLoadOutInfo` reports no slot as locked.
