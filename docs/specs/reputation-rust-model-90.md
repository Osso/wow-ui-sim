# Rust reputation model (keep-models-90)

## What

`src/lua_api/workarounds/temporary/reputation_state.rs` seeded an 11-row
Lua list and Lua `C_Reputation` functions. The real backing model already
exists in `src/c_api/reputation_model.rs` (`ReputationModel` on
`SimState.reputation`, host-fed via `A_Admin.SetReputationFactions`) and in
`src/c_api/c_reputation.rs` / `src/lua_api/globals/faction_probes.rs`.
This lane retires the temporary Lua on every profile whose own
documentation declares the modern surface, instead of only Retail/Forever.

## Scope

- **Model-backed (Retail, PTR, WowForever):** `active()` is
  `Retail | Ptr | WowForever` (VERIFIED identical declarations in
  `ReputationInfoDocumentation.lua` on all three pins; PTR INFERRED
  identical to Retail). The temporary bootstrap is not installed there.
  All 27 documented functions resolve to Rust: the 22 in
  `reputation_model::METHODS` plus `IsFactionParagon`,
  `IsFactionParagonForCurrentPlayer`, `IsMajorFaction`,
  `GetFactionParagonInfo` (faction probes / `c_reputation`) and
  `GetGuildRepExpirationTime` (scenario observations, supplied state).
- **Kept temporary:** Mists, Wrath, Era, Anniversary keep the seeded Lua
  bootstrap unchanged. Era/Anniversary publication is identical to base.
- **Default state is empty.** No faction, guild, paragon, or major-faction
  row is seeded by this lane. Rows come only from explicit host input
  (`A_Admin.SetReputationFactions`, `SimState` fields, shipped scenario).

## Semantics (clean-room, builds Retail 12.1.5.70688 / PTR 12.1.7.70668 /
## Forever 1.60.1.70707, source sha256 af4157fe…b620)

- `GetFactionParagonInfo`: VERIFIED 0 values or exactly 6
  (`currentValue, threshold, rewardQuestID, hasRewardPending,
  tooLowLevelForParagon, paragonStorageLevel`); never 5 on modeled
  profiles. Bad/missing arg raises a Lua error. Legacy profiles keep the
  base 5-value behavior.
- `IsFactionParagon` / `IsFactionParagonForCurrentPlayer` /
  `IsMajorFaction`: VERIFIED one required number, one bool; missing or
  non-numeric arg raises. Unknown ID returns false (major/paragon
  VERIFIED; for-current-player INFERRED). On modeled profiles the Rust
  producers error; legacy profiles keep base behavior.
- Index 0: VERIFIED `ExpandFactionHeader(0)` and
  `CollapseFactionHeader(0)` raise; there is no "0 = all".
  `ToggleFactionAtWar(0)` raises. `SetSelectedFaction(0)` /
  `SetWatchedFactionByIndex(0)` are the sentinel clear used by the
  original ReputationFrame (`:751`, `:832` retail) and are accepted.
  `GetSelectedFaction()` returns 0 only for "nothing selected".
- `ToggleFactionAtWar(sortIndex)`: VERIFIED 1-based sort index, no
  `canToggleAtWar` gate in the handler. Setter gates (record index
  0..999, standing below -3000, player flags) are VERIFIED to exist but
  their inputs are UNKNOWN here, so the model toggles any supplied
  non-header row. Event name is UNKNOWN; `UPDATE_FACTION` remains
  INFERRED.
- Legacy filter: VERIFIED a Faction field-4 byte against a per-build
  threshold, not a `FactionData` field. Column name and threshold are
  UNKNOWN, so no legacy column is fabricated; `show_legacy` stays a
  supplied preference flag only.
- `GetGuildRepExpirationTime()`: VERIFIED no args, one optional number
  (raw stored uint32 with a player, absent without). The player-present
  unset value is UNKNOWN and is not converted to nil here.

## Verification

`tests/keep_models_90.rs` drives the original ReputationFrame via
`ToggleCharacter('ReputationFrame')` with supplied paragon/major/row
state, a constant-producer-rejecting matrix, the index-0/bad-arg errors,
and Rust-producer provenance (`debug.getinfo` source). RED on base is
bound to executable + `libwow_ui_sim_dylib.so` hashes in the lane report.
