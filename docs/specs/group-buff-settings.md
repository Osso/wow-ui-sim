# Group-buff settings

Status: implemented simulator model; Rust state on Retail and
Forever only (base gate). Ptr keeps base Lua-local whole-table
storage. Mists, Wrath, Era and Anniversary keep base behavior.

Authority: runtime-selected `AuraUtil` and CooldownViewer consumers
in the Retail and Forever Blizzard UI caches (see Consumer
evidence). No decomp answer covers the rows on Ptr.

## What it must do

- [x] `C_UnitAuras.GetGroupBuffVisualAlerts()` returns a copy of the
      stored `{ spellID, visualValue }` rows;
      `SetGroupBuffVisualAlerts(rows)` stores a copy and dispatches
      `GROUP_BUFF_VISUAL_ALERTS_CHANGED` with the rows.
- [x] `C_UnitAuras.GetHiddenGroupBuffs()` returns a copy of the
      stored spell IDs; `SetHiddenGroupBuffs(ids)` stores a copy and
      dispatches `HIDDEN_GROUP_BUFFS_CHANGED` with the IDs.
- [x] Registration stays in `src/c_api/c_unit_auras.rs` on Retail and
      Forever only (base gate), backed by
      `SimState.group_buff_settings`.
- [x] Ptr keeps base storage of whole tables
      (`unit_auras_state.rs` and the PTR compat bootstrap fallback):
      the setters store the forwarded table unchanged and the
      getters return it, so mixed keyed and array tables round-trip
      unchanged. Ptr registers no Rust group-buff functions and its
      publication and behavior are identical to base.
- [x] Mists, Wrath, Era and Anniversary register none of these
      functions and dispatch none of these events: their caches
      declare no group-buff API, event, or consumer (base behavior).

## Consumer evidence

- VERIFIED (Retail/Forever caches): `AuraUtil.lua` reads
  `GetGroupBuffVisualAlerts()` / `GetHiddenGroupBuffs()` and listens
  for both change events; `Blizzard_CooldownViewer` layout manager
  and `GroupBuffFilter` call the `C_UnitAuras` setters;
  `UnitAuraDocumentation.lua` declares all four functions and both
  events.
- VERIFIED (Ptr base): `unit_auras_state.rs` stored whole forwarded
  tables; the Rust array readers dropped keyed entries
  (`test_patch_12_1_group_buff_bridges`), so Ptr reverts to base.
- VERIFIED (Mists/Wrath/Era/Anniversary): no declaration, no
  consumer, no event literal in base.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Ptr whole-table storage: VERIFIED base behavior.
- Mists/Wrath/Era/Anniversary non-registration: base behavior
  (unchanged by this lane).

## Tests asserting this spec

`tests/keep_models_88.rs`:
`group_buff_settings_round_trip_copies`,
`group_buff_setters_notify_listeners` (Retail/Forever),
`group_buff_ptr_round_trips_whole_tables` (Ptr),
`group_buff_absent_on_mists_wrath_era_anniversary`.
`src/loader/tests/wow_api_globals/startup_globals.rs`:
`test_patch_12_1_group_buff_bridges` (Ptr).
`tests/visible_ui_defects.rs` (`retail_ui32_cooldown`, fixture
`ui32_cooldown.lua`) drives the Retail layout-manager route.
