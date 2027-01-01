# Group loot roll deadline

`GetLootRollTimeLeft` feeds the original Group Loot timer (`Blizzard_UIPanels_Game/Mainline/GroupLootFrame.lua:421–435` in Camelot 70707). See [loot item hover](tooltip-loot-buyback.md) for the separate item lookup.

## What it must do

- [x] Store the roll before dispatching `START_LOOT_ROLL(rollID, durationMs, nil)` so the handler can query the roll by ID immediately. **VERIFIED (Retail 70688 serializer, R88h270 §3):** the absent handle occupies the third position. **INFERRED for Forever:** the simulator uses the same event shape.
- [ ] `RollOnLoot` for an item that binds when picked up, except a pass, fires `CONFIRM_LOOT_ROLL(rollID, rollType)`, or `CONFIRM_DISENCHANT_ROLL` for a disenchant, and the stock question sends the choice with `ConfirmLootRoll`. INFERRED from the stock handlers and dialogs. `bindOnPickup` of `A_Admin.StartLootRoll` decides; its default is the binding of the linked item, and true without one. Tests: `tests/classic_loot_history.rs`, `tests/mists_loot_panel.rs`.
- [ ] Use each roll's own start time and `START_LOOT_ROLL` duration in milliseconds.
- [ ] Show elapsed simulation time in the original timer, including overlapping rolls with different start times and durations.
- [ ] Clamp the remaining time to zero. The original timer paint does not retire a roll (**VERIFIED**, R88h236).
- [ ] **INFERRED simulator lifecycle (Retail and Forever):** An explicit host end or a due tick removes the roll and sends `CANCEL_LOOT_ROLL(rollID)`. The event closes the matching original frame (`LootDocumentation.lua:97–105`; Forever `GroupLootFrame.lua:397–409`). A late Forever choice cannot change the simulator's choice record. This is distinct from settlement and the five-second Need-result animation. Native notification order, item link lifetime and late-vote acceptance are **UNKNOWN**.
- [ ] Return one number, zero, for an unknown roll ID (**VERIFIED** native 70707 and 70688, R88h141). The simulator clamps an expired stored roll instead of copying the verified native unsigned wrap if a late record is still present.

## Tests asserting this spec

- `tests/keep_models_80.rs` — event argument count and roll identity during dispatch.
- `tests/forever_audit6_consumers.rs`: `group_loot_bars_track_independent_deadlines`.
- `tests/forever_visible_ui_15.rs`: explicit end and natural expiry of each of two rolls, late choice rejection, and normal Need on the other roll.
- `tests/visible_ui_defects.rs`: `retail_loot_roll_dialog_closes_on_end_and_expiry`.

VERIFIED: Retail and Forever `LootDocumentation.lua:11` declares a nullable duration by roll ID; Retail `Blizzard_Game/Mainline/EventImplementation.lua:821–824` restores roll frames at world entry. INFERRED: the existing Forever roll model also returns the supplied original maximum in Retail, or nil for missing rolls. Test: `blizzard_frame_xml_loads::original_world_entry_restores_supplied_roll_durations`. Native refresh timing UNKNOWN.
