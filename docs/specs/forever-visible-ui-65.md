# Forever trainer services and hit modifiers (ui65)

Two original Forever panels could not display supplied host data
because the simulator exposed no host setter for the underlying state:

1. **Class trainer** — `ClassTrainerFrame` (`Blizzard_TrainerUI`)
   lists rows from `GetNumTrainerServices()` /
   `GetTrainerServiceInfo(i)` and refreshes on `TRAINER_UPDATE`.
   `TrainerState.services` starts empty and had no Lua setter, so a
   supplied trainer could never populate the panel. The panel opens
   through `TRAINER_SHOW`: Camelot `EventRouting.lua` maps it to
   `GameEvent.HandleTrainerShow` (`ClassTrainerFrame_LoadUI()` +
   `ShowUIPanel(ClassTrainerFrame)`).
2. **Character Hit chance** — Camelot `PaperDollFrame_SetHitChance`
   sums `GetCombatRatingBonus(CR_HIT_*)` with
   `GetHitModifier()` / `GetOffhandHitModifier()` /
   `GetRangedHitModifier()` / `GetSpellHitModifier()`. The four
   modifier fields exist on `CharacterStats` but had no Forever Lua
   host setter, so a supplied modifier could never reach the Hit row.

Reputation was dropped from this lane and is out of scope here.

**VERIFIED consumer:** `ClassTrainerFrame_Update` reads
`GetTrainerServiceInfo` six returns `(name, serviceType, texture,
reqLevel, subText, category)` at `Blizzard_TrainerUI.lua:469`;
`ClassTrainerFrame_InitServiceButton` compares `serviceType` against
`"available"`, `"unavailable"`, and `"used"` at `:664-750`; the frame
registers for `TRAINER_UPDATE` at `:142` and rebuilds on that event at
`:280-287`. **VERIFIED:** Camelot `PaperDollFrameStats.lua:519-554`
sums the four hit modifiers with the matching combat-rating bonuses.
**VERIFIED:** Camelot `EventRouting.lua` registers `TRAINER_SHOW` to
`GameEvent.HandleTrainerShow`, which loads the trainer UI and shows
the panel. Native trainer-row derivation, event order on open, and
hit-modifier units remain **UNKNOWN**. Clean-room answer
`private-forever-ui65/answer.md` (sha256 `454af196…7ea`, 2026-12-14):
**VERIFIED** the four hit getters return the raw stored float with no
scaling, and the offhand/ranged getters return 0 with no player;
units, no-gear default and change events are **UNKNOWN** natively.
**VERIFIED** `GetTrainerServiceInfo` is 1-based and can return six
values; the 6th is **INFERRED** a string-or-nil label, and whether it
is a category is **UNKNOWN**. Units, the
`TRAINER_UPDATE`-only-when-loaded dispatch, and
`COMBAT_RATING_UPDATE` for hit are **INFERRED** simulator policy
following the ui63 defense-input precedent and the consumer's event
registration.

## What it must do

- [x] `A_Admin.SetTrainerServices(rows)` (Forever and PTR) replaces
  `TrainerState.services` and clears the selection. Each row requires
  `name` (non-empty); `spellID`, `icon`, `cost` are optional
  non-negative integers (default 0); `subText` defaults to empty;
  `serviceType` must be `"available"`, `"unavailable"`, or `"used"`
  (default `"available"`); `requiredLevel` is an optional integer
  ≥ 1; `category` is an optional non-empty string grouped by the
  original panel; optional `requiredSkill` (`name`, `rank`, `met`)
  and `abilityRequirements` (`name`, `met` rows) feed the requirement
  getters; `isProfession` defaults to false. Invalid fields (including
  an empty or non-string `category`) raise
  `A_Admin.SetTrainerServices: invalid <field>` before any change:
  rows stay unchanged after a failed call. Fires `TRAINER_UPDATE`
  only when the trainer frame global is loaded (the LoD bootstrap has
  registered its handler); a closed panel picks the rows up on open
  via `OnShow` → `ClassTrainerFrame_Update`.
- [x] `GetTrainerServiceInfo(i)` returns the sixth `category` value
  on Forever only: the supplied category, or nil when the row
  supplies none. On Retail and every non-Forever profile the sixth
  return stays nil (base behavior) even with supplied rows present;
  the `category` field itself is `client-wowforever`-gated. All other
  returns are unchanged.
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
  existing producers and surfaces byte-identical to base for trainer
  behavior.
- [x] No fabrication: absent host state changes no output. Trainer
  services stay empty and hit modifiers stay zero until supplied.

## How it works

- [Forever character-panel defense stats](forever-visible-ui-63.md)
  — dodge/parry/defense host-input precedent for hit modifiers.
- [Forever Skills and Titles host inputs](forever-visible-ui-64.md)
  — `SetSkillLines` row-validation precedent for trainer rows.

## Implementation inventory

- `src/c_api/trainer_service.rs` — Forever `register_admin`
  (`SetTrainerServices`), row readers, and the Forever-only
  `category` field on `TrainerService`.
- `src/lua_api/globals/real/trainer_services.rs` — sixth
  `GetTrainerServiceInfo` return: supplied category on Forever,
  unconditional nil off Forever.
- `crates/sim-items/src/lua_api/globals/admin_equipment.rs` — four hit-modifier
  setters sharing `set_hit_field`.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — hit inputs carried
  by `DefenseInputs` across recomputes.
- `src/lua_api/globals/admin.rs` — Forever-only setter registration
  (trainer admin in the supplied-queries chain; hit setters beside
  the ui63 defense setters).

## Tests asserting this spec

- `tests/forever_ui65.rs` —
  `supplied_trainer_services_show_in_class_trainer_frame`,
  `supplied_trainer_services_second_case`,
  `invalid_trainer_category_does_not_mutate_rows`,
  `hit_row_refreshes_to_supplied_modifier`,
  `hit_modifiers_are_independent_and_survive_equip`. Supply rows
  first, then fire `TRAINER_SHOW` (handled by Camelot
  `EventRouting.lua` → `HandleTrainerShow`) and assert visible rows;
  replacement and invalid-category cases follow through the same
  setter. Hit cases use `ToggleCharacter('PaperDollFrame')` Hit row
  + hover.
- `tests/trainer_service_tooltip.rs` —
  `original_class_trainer_rows_show_supplied_services_costs_and_tooltips`
  (Retail + Forever) and
  `retail_trainer_category_return_stays_nil_after_shared_setter`
  (Retail regression: sixth return stays nil with supplied rows).
- RED at base `4d3fd4be76` is bound per run to the final test-file
  sha256 and the binary sha256 in the handoff evidence; each Forever
  selector failed at its setter-existence assert. GREEN at head: all
  five pass on Forever.

## Known gaps

- [ ] **UNKNOWN:** native trainer service derivation, native
  `TRAINER_UPDATE`/`TRAINER_SHOW` order on open, native
  `GetTrainerServiceInfo` category semantics when categories are
  disabled, and native hit-modifier units and refresh event. The
  dispatch and units above are **INFERRED** simulator policy.

## Out of scope

Retail/PTR/Mists/Wrath producer changes; `GetTrainerGreetingText` /
`SetTrainerGreetingText` (no consumer in the cached Forever manifest;
removed from this lane); new Forever API publication beyond the
trainer setter and hit setters above; `OpenTrainer` publication (not
declared by Forever documentation); default trainer rows; reputation.
