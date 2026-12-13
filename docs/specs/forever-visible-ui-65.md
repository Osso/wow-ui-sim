# Forever trainer services, greeting, and hit modifiers (ui65)

Three original Forever panels could not display supplied host data
because the simulator exposed no host setter for the underlying state:

1. **Class trainer** — `ClassTrainerFrame` (`Blizzard_TrainerUI`,
   bootstrap `ClassTrainerFrame_LoadUI` + `ShowUIPanel`) lists rows from
   `GetNumTrainerServices()` / `GetTrainerServiceInfo(i)` and refreshes
   on `TRAINER_UPDATE`. `TrainerState.services` starts empty and had no
   Lua setter, so a supplied trainer could never populate the panel.
2. **Trainer greeting** — `GetTrainerGreetingText()` was nil on Forever
   (the legacy global exists only in the Mists/Retail trainer surfaces
   that Forever does not register), so the greeting read failed.
3. **Character Hit chance** — Camelot `PaperDollFrame_SetHitChance`
   sums `GetCombatRatingBonus(CR_HIT_*)` with
   `GetHitModifier()` / `GetOffhandHitModifier()` /
   `GetRangedHitModifier()` / `GetSpellHitModifier()`. The four
   modifier fields exist on `CharacterStats` but had no Forever Lua
   host setter, so a supplied modifier could never reach the Hit row.

**VERIFIED consumer:** `ClassTrainerFrame_Update` reads
`GetTrainerServiceInfo` six returns `(name, serviceType, texture,
reqLevel, subText, category)` at `Blizzard_TrainerUI.lua:469`;
`ClassTrainerFrame_InitServiceButton` compares `serviceType` against
`"available"`, `"unavailable"`, and `"used"` at `:664-750`; the frame
registers for `TRAINER_UPDATE` at `:142` and rebuilds on that event at
`:280-287`. **VERIFIED:** Camelot `PaperDollFrameStats.lua:519-554`
sums the four hit modifiers with the matching combat-rating bonuses.
Native trainer-row derivation, event order on open, and hit-modifier
units remain **UNKNOWN** (clean-room query sent; parent confirmed no
native evidence). Units, the `TRAINER_UPDATE`-only-when-loaded
dispatch, and `COMBAT_RATING_UPDATE` for hit are **INFERRED**
simulator policy following the ui63 defense-input precedent and the
consumer's event registration.

## What it must do

- [x] `A_Admin.SetTrainerServices(rows)` (Forever only) replaces
  `TrainerState.services` and clears the selection. Each row requires
  `name` (non-empty); `spellID`, `icon`, `cost` are optional
  non-negative integers (default 0); `subText` defaults to empty;
  `serviceType` must be `"available"`, `"unavailable"`, or `"used"`
  (default `"available"`); `requiredLevel` is an optional integer
  ≥ 1; `category` is an optional non-empty string grouped by the
  original panel; optional `requiredSkill` (`name`, `rank`, `met`)
  and `abilityRequirements` (`name`, `met` rows) feed the requirement
  getters; `isProfession` defaults to false. Invalid fields raise
  `A_Admin.SetTrainerServices: invalid <field>` before any change.
  Fires `TRAINER_UPDATE` only when the trainer frame global is loaded
  (the LoD bootstrap has registered its handler); a closed panel
  picks the rows up on open via `OnShow` → `ClassTrainerFrame_Update`.
- [x] `GetTrainerServiceInfo(i)` returns the sixth `category` value:
  the supplied category, or nil when the row supplies none. All other
  returns are unchanged.
- [x] `A_Admin.SetTrainerGreetingText(text)` (Forever only) supplies
  the greeting; `nil` clears it. `GetTrainerGreetingText()` (Forever
  only) returns the supplied text, or nil with no supplied text. No
  greeting is fabricated.
- [x] `A_Admin.SetHitModifier(percent)`,
  `SetOffhandHitModifier(percent)`, `SetRangedHitModifier(percent)`,
  and `SetSpellHitModifier(percent)` (Forever only) supply the four
  hit modifiers in percentage points (finite; may be negative). Each
  fires `COMBAT_RATING_UPDATE` so the open Camelot stat pane
  refreshes. Supplied values survive `CharacterStats::compute`
  recomputes from equip like the ui63 defense inputs (carried in
  `DefenseInputs`).
- [x] Scope: setters, state fields, and producer overrides are
  `client-wowforever`-gated. Retail, PTR, Mists, and Wrath keep their
  existing producers and surfaces.
- [x] No fabrication: absent host state changes no output. Trainer
  services stay empty, the greeting stays nil, and hit modifiers stay
  zero until supplied.

## How it works

- [Forever character-panel defense stats](forever-visible-ui-63.md)
  — dodge/parry/defense host-input precedent for hit modifiers.
- [Forever Skills and Titles host inputs](forever-visible-ui-64.md)
  — `SetSkillLines` row-validation precedent for trainer rows.

## Implementation inventory

- `src/c_api/trainer_service.rs` — Forever `register_admin`
  (`SetTrainerServices` / `SetTrainerGreetingText`), row readers,
  `category` on `TrainerService`, `greeting_text` on `TrainerState`,
  `get_trainer_greeting_text`.
- `src/lua_api/globals/real/trainer_services.rs` — sixth
  `GetTrainerServiceInfo` return and Forever `GetTrainerGreetingText`
  registration.
- `src/lua_api/globals/admin_equipment.rs` — four hit-modifier
  setters sharing `set_hit_field`.
- `src/lua_api/state_types/character_world.rs` — hit inputs carried
  by `DefenseInputs` across recomputes.
- `src/lua_api/globals/admin.rs` — Forever-only setter registration
  (trainer admin in the supplied-queries chain; hit setters beside
  the ui63 defense setters).

## Tests asserting this spec

- `tests/forever_ui65.rs` —
  `supplied_trainer_services_show_in_class_trainer_frame`,
  `supplied_trainer_services_second_case`,
  `supplied_trainer_greeting_reads_back`,
  `hit_row_refreshes_to_supplied_modifier`,
  `hit_modifiers_are_independent_and_survive_equip`. Two supplied
  values per defect through `ClassTrainerFrame_LoadUI` +
  `ShowUIPanel(ClassTrainerFrame)` visible rows and
  `ToggleCharacter('PaperDollFrame')` Hit row + hover.
- RED at base `4d3fd4be76`: all five cases failed with
  `trainer setter must exist on Forever`,
  `GetTrainerGreetingText must exist on Forever`, and
  `melee/offhand hit setter must exist on Forever` after the panels
  opened. GREEN at head: all five pass on Forever.

## Known gaps

- [ ] **UNKNOWN:** native trainer service derivation, native
  `TRAINER_UPDATE`/`TRAINER_SHOW` order on open, native
  `GetTrainerServiceInfo` category semantics when categories are
  disabled, native hit-modifier units and refresh event, and native
  greeting derivation. The dispatch and units above are **INFERRED**
  simulator policy.

## Out of scope

Retail/PTR/Mists/Wrath producer changes; new Forever API publication
(`GetTrainerGreetingText` is published by the Retail secure-publication
table and read by the selected trainer consumer; Forever declares no
`_G` trainer greeting in its documentation set, so registration is
gated to the Forever trainer globals path and audited against the
Forever allowlist); `OpenTrainer` publication (not declared by
Forever documentation); default trainer rows.
