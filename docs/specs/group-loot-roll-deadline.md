# Group loot roll deadline

`GetLootRollTimeLeft` feeds the original Group Loot timer (`Blizzard_UIPanels_Game/Mainline/GroupLootFrame.lua:421–435` in Camelot 70707). See [loot item hover](tooltip-loot-buyback.md) for the separate item lookup.

## What it must do

- [ ] Use each roll's own start time and `START_LOOT_ROLL` duration in milliseconds.
- [ ] Show elapsed simulation time in the original timer, including overlapping rolls with different start times and durations.
- [ ] Clamp the remaining time to zero. **INFERRED (Forever, R88h141):** The deadline does not cancel or remove the roll; explicit roll completion owns that transition.
- [ ] **INFERRED (Retail simulator lifecycle):** An explicit host end or a due tick removes the roll and sends `CANCEL_LOOT_ROLL(rollID)`, the event the original frame uses to close just that roll (`LootDocumentation.lua:97–105`; `GroupLootFrame.lua:226–235`). Native service dispatch order is UNKNOWN.
- [ ] **INFERRED (Forever, R88h209):** An explicit host end cancels only the matching active roll and rejects later choices for it. `LootDocumentation.lua:97–105` declares the cancel event; `GroupLootFrame.lua:397–409` handles it. Native notification order and late-vote handling are UNKNOWN.
- [ ] Return one number, zero, for an unknown roll ID (**VERIFIED** native 70707 and 70688, R88h141). The simulator clamps an expired stored roll instead of copying the verified native unsigned wrap if a late record is still present.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `group_loot_bars_track_independent_deadlines`.
- `tests/forever_visible_ui_15.rs`: explicit end of each of two rolls, late choice rejection, and normal Need on the other roll.
- `tests/visible_ui_defects.rs`: `retail_loot_roll_dialog_closes_on_end_and_expiry`.

VERIFIED: Retail and Forever `LootDocumentation.lua:11` declares a nullable duration by roll ID; Retail `Blizzard_Game/Mainline/EventImplementation.lua:821–824` restores roll frames at world entry. INFERRED: the existing Forever roll model also returns the supplied original maximum in Retail, or nil for missing rolls. Test: `blizzard_frame_xml_loads::original_world_entry_restores_supplied_roll_durations`. Native refresh timing UNKNOWN.
