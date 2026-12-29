# Documented client functions

Functions of the Retail, PTR and Forever API documentation that need only the state that the simulator has. Evidence: clean-room answer 508, except where a line says something different.

## What it must do

- [ ] VERIFIED: `C_AddOnProfiler.MeasureCall(func, ...)` gives the results of the function and then one table with `elapsedMilliseconds`, `elapsedTicks`, `allocatedBytes`, `deallocatedBytes` and `events`, also with the profiler off. An error of the function goes to the caller.
- [ ] VERIFIED (API documentation): `C_AddOnProfiler.AddMeasuredCallEvent(name)` adds a snapshot to each running measured call, and does nothing without one.
- [ ] VERIFIED: `C_PlayerInfo.GetPlayerCharacterData()` gives the race data of the player: `name` (of the race), `fileName`, `createScreenIconAtlas`, `sex` and `alternateFormRaceData`. INFERRED: the other forms of Worgen (Gilnean) and Dracthyr (Visage), and their icons.
- [ ] VERIFIED: `IsJailersTowerLayerTimeLocked(layer)` gives the lock text of the second row (layers 4 to 6) or of the third row (7 and above). INFERRED: no value without a lock, and no lock at the start.
- [ ] VERIFIED: `RestartGx()` sends `GX_RESTARTED` after the call.
- [ ] VERIFIED: `DoesCurrentLocaleSellExpansionLevels()` is false only for the regions CN, TW and KR.
- [ ] VERIFIED: `C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID()` is 288097.
- [ ] INFERRED: `IsMovieReadable(movieID)` is true for a movie with local content.
- [ ] VERIFIED: `C_Traits.ClearCascadeRepurchaseHistory(configID)` forgets the refunded ranks of that configuration, so a cascade repurchase finds nothing.
- [ ] VERIFIED: `SetCursorVirtualItem(itemInfo, cursorType)` puts an item that the player does not hold on the cursor; item ID zero changes nothing. INFERRED: only the cursor types with an item ID (GuildBank, Toy, ConduitCollectionItem and 20) are accepted, `CURSOR_CHANGED` has the item ID, and `GetCursorInfo` gives nothing.
- [ ] INFERRED: `C_TradeSkillUI.GetProfessionForCursorItem()` gives the profession of a held tool or accessory, nil for each other cursor.

## Known gaps

- The byte counts of a measured call are the net change of the collector's total, not two independent counters.
- The simulator draws no icon for a virtual item.

## Tests asserting this spec

- `tests/documented_client_functions.rs`
- `tests/cursor_slot_compatibility_api.rs`
- `tests/blizzard_progression_lane.rs`
