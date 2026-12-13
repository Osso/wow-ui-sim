# Group-buff settings

Status: implemented simulator model; Rust state on Retail, Ptr and
Forever only. Mists has no declaration and keeps base behavior.

Authority: runtime-selected `AuraUtil` and CooldownViewer consumers
in the Retail, Ptr and Forever Blizzard UI caches (see Consumer
evidence). No decomp answer covers the rows on Ptr.

## What it must do

- [x] `C_UnitAuras.GetGroupBuffVisualAlerts()` returns a copy of the
      stored `{ spellID, visualValue }` rows;
      `SetGroupBuffVisualAlerts(rows)` stores a copy and dispatches
      `GROUP_BUFF_VISUAL_ALERTS_CHANGED` with the rows.
- [x] `C_UnitAuras.GetHiddenGroupBuffs()` returns a copy of the
      stored spell IDs; `SetHiddenGroupBuffs(ids)` stores a copy and
      dispatches `HIDDEN_GROUP_BUFFS_CHANGED` with the IDs.
- [x] Keyed tables forwarded by the Ptr `CooldownManagerLayout_*`
      delegates (`{[spellID] = true | row}`) round-trip: the array
      readers also accept hash entries, and the getters re-emit
      them. A keyed-only entry must not vanish.
- [x] Registration stays in `src/c_api/c_unit_auras.rs` on Retail,
      Ptr and Forever, backed by `SimState.group_buff_settings`.
- [x] Mists, Wrath, Era and Anniversary register none of these
      functions and dispatch none of these events: their caches
      declare no group-buff API, event, or consumer.

## Consumer evidence

- VERIFIED (Retail/Ptr/Forever caches, 26/30/30 hits):
  `AuraUtil.lua` reads `GetGroupBuffVisualAlerts()` /
  `GetHiddenGroupBuffs()` and listens for both change events;
  `Blizzard_CooldownViewer` layout manager and `GroupBuffFilter`
  call the `C_UnitAuras` setters; `UnitAuraDocumentation.lua`
  declares all four functions and both events.
- VERIFIED (Mists/Wrath/Era/Anniversary caches, 0 hits each): no
  declaration, no consumer, no event literal. Mists therefore
  reverts to base (the lane's earlier Mists widening is removed).

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Ptr Rust registration: VERIFIED declaration + consumers.
- Mists/Wrath/Era/Anniversary non-registration: VERIFIED (0 hits).
- Keyed round-trip shape: VERIFIED (`startup_globals.rs`
  `test_patch_12_1_group_buff_bridges`; the delegates forwarded
  `C_UnitAuras._groupBuffVisualAlerts` verbatim before this lane).

## Tests asserting this spec

`tests/keep_models_88.rs`:
`group_buff_settings_round_trip_copies` (Retail/Ptr/Forever),
`group_buff_setters_notify_listeners` (Retail/Ptr/Forever),
`group_buff_keyed_tables_round_trip` (Ptr delegates),
`group_buff_absent_on_mists_wrath_era_anniversary`.
`src/loader/tests/wow_api_globals/startup_globals.rs`:
`test_patch_12_1_group_buff_bridges` (Ptr).
Reachability through the CooldownViewer layout path: UNVERIFIED —
the layout manager itself is not exercised end-to-end; the Ptr
delegate + Rust readers are the tested seam.
