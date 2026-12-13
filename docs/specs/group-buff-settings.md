# Group-buff settings

Status: implemented simulator model; Rust state widened to Ptr and
Mists (Retail/Forever already Rust).
Authority: runtime-selected `AuraUtil` group-buff consumers in the
Retail/Forever/Ptr caches (see Consumer evidence). No decomp answer
covers the rows on Ptr/Mists.

## What it must do

- [x] `C_UnitAuras.GetGroupBuffVisualAlerts()` returns a copy of the
      stored `{ spellID, visualValue }` rows;
      `SetGroupBuffVisualAlerts(rows)` stores a copy and dispatches
      `GROUP_BUFF_VISUAL_ALERTS_CHANGED` with the rows.
- [x] `C_UnitAuras.GetHiddenGroupBuffs()` returns a copy of the
      stored spell IDs; `SetHiddenGroupBuffs(ids)` stores a copy and
      dispatches `HIDDEN_GROUP_BUFFS_CHANGED` with the IDs.
- [x] Registration stays in `src/c_api/c_unit_auras.rs`, now also on
      Ptr and Mists, backed by `SimState.group_buff_settings`. The
      temporary Lua installers (`unit_auras_state.rs` group-buff
      block) and the Ptr compat-bootstrap duplicates are removed.
- [x] Wrath, Era and Anniversary still do not register these
      functions: they never did (the old Lua was gated on
      `retail-12-1-0`, which none of them enable), so no profile
      loses a registration it previously had.

## Consumer evidence

- VERIFIED (Retail/Forever/Ptr caches): `AuraUtil.lua:704` reads
  `GetGroupBuffVisualAlerts()` in
  `GroupBuffMixin:RefreshGroupBuffVisualAlerts`, and listens for the
  change events; `Blizzard_FrameXMLUtil.toc` selects `AuraUtil.lua`
  with `AllowLoad: Game` on every profile.
- INFERRED: the same copy-in/copy-out rows and change events on
  Ptr/Mists. Wrath's cache has no CooldownViewer group-buff
  consumer; Era/Anniversary caches do not select it either.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Ptr/Mists widening: INFERRED (same model, same event names).
- Wrath/Era/Anniversary non-registration: VERIFIED against the old
  `retail-12-1-0` gate and the absence of feature enablement.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`group_buff_settings_round_trip_copies_on_ptr_and_mists`,
`group_buff_setters_notify_listeners_on_ptr_and_mists` (Ptr/Mists
only). RED at base `bc52de85c7` (commit `b603095019`): Lua producer
on Ptr/Mists.
