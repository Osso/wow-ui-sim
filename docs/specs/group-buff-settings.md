# Group-buff settings

Status: implemented simulator model; Rust state on Retail, PTR
and Forever. Mists, Wrath, Era and Anniversary keep base behavior.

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
- [x] Registration stays in `crates/sim-combat/src/c_api/c_unit_auras.rs` on Retail,
      PTR and Forever, backed by
      `SimState.group_buff_settings`.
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
- VERIFIED (Mists/Wrath/Era/Anniversary): no declaration, no
  consumer, no event literal in base.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model). PTR
  uses the same model: INFERRED.
- Mists/Wrath/Era/Anniversary non-registration: base behavior
  (unchanged by this lane).

## Tests asserting this spec

`tests/keep_models_88.rs`:
`group_buff_settings_round_trip_copies`,
`group_buff_setters_notify_listeners` (Retail/PTR/Forever),
`group_buff_absent_on_mists_wrath_era_anniversary`.
`tests/visible_ui_defects.rs` (`retail_ui32_cooldown`, fixture
`ui32_cooldown.lua`) drives the Retail layout-manager route.
