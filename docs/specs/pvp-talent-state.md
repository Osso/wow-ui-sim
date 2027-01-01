# PvP talent state

`C_SpecializationInfo` exposes PvP talent records, selected IDs, inspected selections, unlock levels, lock state and alert flags. **VERIFIED (R88eq eq1):** Retail returns the documented row values, list and Boolean outputs. **INFERRED (R88eq eq1):** WoW Forever uses host-supplied records with the same result shapes.

## What it must do

- [x] Retail and Forever: `CanPlayerUsePVPTalentUI` returns the supplied ability flag and failure reason. INFERRED shared contract; pinned `SpecializationInfoDocumentation.lua:11` (Retail), `:21` (Forever). The Retail micro-menu uses the flag before constructing PvP talent alerts.

- [x] Return selected talent IDs as a list and inspected selections as an ID or nil.
- [x] Retail, PTR and Forever: `LearnPvpTalent(talentID, slotIndex)` puts an available, unlocked talent in an enabled slot that lists it, takes it out of its former slot, returns true and dispatches the refresh event. Any other call returns false and changes nothing.
- [x] Return integer unlock levels for matching talent/slot rows and nil for missing rows.
- [x] Return supplied `PvpTalentInfo` and `PvpTalentSlotInfo` records through their original consumers.
- [x] Return a Boolean from `IsPvpTalentLocked`; its setter normally returns no values.
- [x] Return two Boolean alert values; their meanings remain unknown.
- [x] Let `A_Admin` supply test rows and state without writes to `env.state()`.
- [x] Dispatch an inferred Player PvP talent refresh event when simulator state changes.
- [x] Dispatch an inferred Inspect Honor refresh event when inspect selection changes.

## How it works

- [C API and Lua API state](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/c_api/c_spec.rs` — PvP state queries, mutations, row publication and host inputs.
- `src/c_api/c_tooltip_info_pvp_talent.rs` — Retail tooltip/slot source and Forever supplied slot records.
- `src/c_api/helpers.rs` — shared untainted-value conversions.
- `src/lua_api/globals/admin.rs` — publishes the PvP host setters.
- `src/lua_api/workarounds/temporary/pvp_talent_defaults.rs` — keeps defaults on profiles without the Rust model.

## Tests asserting this spec

- `tests/pvp_talent_state.rs::retail_supplied_pvp_talent_state_reaches_open_player_spells_panel`
- `tests/pvp_talent_state.rs::forever_supplied_pvp_talent_state_reaches_open_player_spells_panel`
- `tests/forever_pvp_and_guild_requests.rs` — learning on Forever.
- `tests/pvp_talent_native_consumers.rs` — existing Retail consumers and row behavior.

## Known gaps (current cycle)

- [ ] `GetPvpTalentInfo` missing-row public arity is UNKNOWN.
- [x] Without a host record, `GetPvpTalentSlotInfo` gives the slots 0 to 3 with the levels 10, 20, 30 and 40 on Retail and PTR. `enabled` is the level check. `availableTalentIDs` has the talents of the current specialization whose category allows the slot, also in a locked slot. Without a selection there is no `selectedTalentID`. Another integer gives one nil. **VERIFIED** on Retail 12.1.5.70688 (clean room answer 656, Q18); **INFERRED**: the bit of a level row is the slot, and PTR acts as Retail. `GetPvpTalentSlotUnlockLevel` uses the same levels. The tables of Forever are empty, so Forever gives nil without a host record. Test: `tests/tooltip_pvp_talent.rs`.
- [ ] Alert flag meanings and event/update semantics remain UNKNOWN.
- [ ] Forever result details are build-specific and UNKNOWN; the simulator mirrors Retail as INFERRED.

## Out of scope

- Talent progression, persistence, and server-authoritative updates.

## Evidence

- **VERIFIED (R88eq eq1, Retail 12.1.5.70688):** matching unlock rows return integer levels and missing rows return nil; selected IDs are a list; inspect selection is nil or a cached ID; lock query returns a Boolean; the lock setter normally returns no values.
- **INFERRED (R88eq eq1, Retail 12.1.5.70688):** the lock setter truthy path inserts the talent ID and the false path erases it.
- **VERIFIED (R88eq eq1, Retail 12.1.5.70688):** populated `PvpTalentInfo` and `PvpTalentSlotInfo` paths build records. The pinned API documentation cache lists their fields.
- **VERIFIED (R88eq eq1, both builds):** `GetPvpTalentAlertStatus` publishes two Booleans. **UNKNOWN:** their meanings.
- **UNKNOWN (R88eq eq2, both builds):** native PvP talent event names, event order and update paths. **INFERRED:** simulator state changes dispatch `PLAYER_PVP_TALENT_UPDATE`; inspect selection changes dispatch `INSPECT_HONOR_UPDATE` to refresh the selected consumers.
- **VERIFIED (Retail and WoW Forever caches):** `Blizzard_PlayerSpells.toc` loads the PvP talent templates; the active profile TOCs select the Player Spells and Inspect consumers.
- **INFERRED (R88eq eq1, Forever 1.60.1.70707):** the simulator mirrors Retail result behavior for the same registered PvP talent members; their native state and tables are build-specific and UNKNOWN.
