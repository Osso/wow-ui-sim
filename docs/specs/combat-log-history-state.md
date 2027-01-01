# Combat-log history state

All clients expose a shared Rust-backed history model in `src/c_api/combat_log_history.rs`. The model preserves the prior temporary fixture's Lua-visible behavior as **INFERRED** simulator behavior; it does not claim native parity. See the [combat-log history system](../wiki/systems/combat-log-history.md).

## What it must do

- [x] Start with no history. Do not create combat events automatically; accept records only through explicit host input.
- [x] Preserve the prior fixture's empty results: count `0`, one `nil` from secure current-event queries and Forever secure current-entry queries; zero values from Retail secure current-entry when absent (VERIFIED, R88h169), `false` from empty seeks, and `false` from `ShouldShowCurrentEntry`.
- [x] Return each supplied record's values in order. Start traversal at the newest record and move to the previous record when the secure processor requests it.
- [ ] Default seeks apply the selected event filters. `ignoreFilter` traverses all records. VERIFIED (Retail 70688, R88h206): the previous seek scans from the current record and selects the second eligible record. Exhaustion clears the cursor. UNKNOWN: final native Lua sentinel at exhaustion; the simulator keeps its existing Boolean result.
- [ ] VERIFIED (Retail 70688, R88h206): secure `GetEntryCount` counts the filtered records when a filter is active; `ignoreFilter=true` counts all records. The original quick filters use the count to report refilter progress.
- [ ] VERIFIED (clean room answer 311, C): on Retail, PTR and Forever, `C_CombatLogSecure` is not in `_G`, and public `C_CombatLog` does not have its members. INFERRED (simulator restriction policy, R88h206): on Retail, a tainted caller holding an alias cannot read or change history through these members. The simulator reports the refusal through its existing forbidden-action reporter. UNKNOWN: exact native refusal behavior.
- [x] Keep retention time, message limit, filtered-event enablement and current-entry state isolated per simulator environment. `ApplyFilterSettings` does not retain the supplied value in the simulator (no Rust handle, no Lua `_state`/`filterSettings` field); it dispatches the payload to the processor, which stores it on `self` (see Clear and refilter commands). Defaults `300`, `300`, `false` and `0` are **INFERRED** from the previous fixture.
- [x] Run the selected original Blizzard_CombatLogProcessor against empty history and at least two distinct host records on Retail and Forever.
- [x] Keep other profiles on their existing compatibility shims.
- [ ] Mists, Era and Anniversary (equal `Blizzard_CombatLog.lua`) declare the cursor in public `C_CombatLog` (`GetEntryCount`, `GetCurrentEntryInfo`, `GetCurrentEventInfo`, `SeekToNewestEntry`, `SeekToPreviousEntry`; `CombatLogDocumentation.lua`) and do not load `Blizzard_CombatLogProcessor`. Public count and seeks use the public event filters; an absent entry returns no values. **INFERRED** from the `ignoreFilter` arguments and `Classic/Blizzard_CombatLog.lua:574-626`.
- [ ] Mists, Era and Anniversary login loads the original panel: `COMBAT_LOG_EVENT` appends the current event, and each quick filter button shows only its records.
- [ ] Wrath reads the same history through the 3.3.5 globals (`CombatLogGetNumEntries`, `CombatLogSetCurrentEntry`, `CombatLogGetCurrentEntry`, `CombatLogAdvanceEntry`, …). Its records have no `hideCaster` and no raid flags (`CombatLog_OnEvent`). INFERRED from `Blizzard_CombatLog_Refilter`: entry `0` is the newest record, and a negative step goes to the older one.

### Clear and refilter commands

- [ ] **INFERRED:** Apply passes the selected settings to the original processor, and refilter asks that processor to replay the selected history. The two original quick buttons must display different matching records.
- [ ] Clear removes host history before dispatching `COMBAT_LOG_ENTRIES_CLEARED`. The original combat-log driver clears its chat frame. Forever's selected deprecation addon exposes the original `CombatLogClearEntries` alias. The six aliases of absent members stay nil on Retail, PTR and Forever (`CombatLogAddFilter`, `CombatLogResetFilter`, `CombatLogGetCurrentEntry`, `CombatLogGetCurrentEventInfo`, `CombatLogGetNumEntries`, `CombatLogShowCurrentEntry`).
- [ ] **INFERRED:** The Forever color helper uses the four-group predicate, not any shared bit. It must distinguish players and pets with shared affiliation, reaction and control.

**VERIFIED (R88h196, Forever 70707):** Clear notifies synchronously after clearing. Apply and refilter call native notifications inline; Lua delivery timing is UNKNOWN. Both generated `CombatLogDocumentation.lua` files declare the commands at lines 11, 31 and 78; Forever declares the object predicate at line 35.

### Generated messages

- [x] The selected original Retail and Forever processors replay distinct host entries in newest-to-oldest traversal, appending each backfill line with its text and RGB color intact.
- [ ] **INFERRED:** `C_CombatLogSecure.CreateCombatLogMessage` stores newest lines at the front and oldest lines at the back of the Rust message output, and dispatches `COMBAT_LOG_MESSAGE` with the documented argument values. The notification drives the original chat view; the output does not create or change combat history entries.
- **VERIFIED declarations (both pins):** `CombatLogSecureDocumentation.lua:21–33` declares the five arguments and no returns; `CombatLogSharedDocumentation.lua:13–14` declares Newest and Oldest. `Blizzard_CombatLogProcessor.toc:3–8` selects `Blizzard_CombatLogProcessor.lua:103–119`, which sends processed events and backfill lines. `Blizzard_CombatLog.toc:3–8` selects `Mainline/Blizzard_CombatLog.lua:1673–1701`, which selects append or backfill on the original chat view.

## How it works

- [Combat-log history system](../wiki/systems/combat-log-history.md)
- [Combat-log event filter records](combat-log-event-filters.md)

## Implementation inventory

- `src/c_api/combat_log_history.rs`: Rust-owned history records, cursor, and C API publication. `apply_filter_settings` retains nothing; it dispatches `COMBAT_LOG_APPLY_FILTER_SETTINGS` with the supplied value.
- `src/lua_api/globals/missing_surface.rs`: registers the model during the runtime-surface bootstrap.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: per-environment history ownership.
- `tests/combat_log_history.rs`: original processor test for empty and supplied history.

## Tests asserting this spec

`tests/combat_log_history.rs::original_processor_refilters_empty_and_host_supplied_history` covers empty result shapes, delivery of supplied filter settings to the loaded original processor (`__secureenv.CombatLogProcessor:GetFilterSettings()` returns the supplied table after `C_CombatLog.ApplyFilterSettings`), and two distinct host records through the selected original processor's refilter path. `original_processor_respects_distinct_message_limits` also verifies the emitted text, color and order. Exact Retail and Forever results are recorded in the lane report.

- `tests/wrath_unmasked_combatlog.rs`: the original Wrath login, empty refilter and filter buttons over a supplied history.
- `tests/classic_combat_log_panel.rs`: the original Mists, Era and Anniversary panel after login: live messages, two filter buttons, clear, no Lua errors.
- `tests/visible_ui_17_combat_log.rs`: Original My Actions and What Happened to Me controls show different rows exactly once.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native backward exhaustion and whole-event matching; the implemented traversal is an inferred simulator policy.
- [ ] Native event ingestion is not modeled. The simulator uses explicit host-supplied records.
- [ ] Native current event and history cursor are distinct (VERIFIED, Retail 70688, R88h206). The simulator still uses the history cursor for both queries.
- [ ] Retention pruning and secret-value behavior are not modeled by this history slice.

## Out of scope

Automatic combat events and real-client parity for the inferred fixture behavior are out of scope. Open R88bt questions are listed in the lane report.
