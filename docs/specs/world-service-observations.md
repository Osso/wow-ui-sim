# World service observations

Retail and Forever consumers query calling membership in `Blizzard_FrameXMLUtil/Mainline/MapUtil.lua:41` (selected by the `[Family]\\MapUtil.lua` entry). Forever `GameRulesDocumentation.lua:96–103` declares optional `C_GameRules.GetForeverExperiencePreset`; the selected Camelot `NameplatesOverrides.lua:4` uses that value.

## What it must do

- [ ] INFERRED host input: `A_Admin.SetQuestCalling(questID, calling)` accepts a positive integral quest ID and boolean. Unset or removed membership returns false. Ordinary quest and world-quest classification do not imply membership.
- [ ] Forever only: `A_Admin.SetForeverExperiencePresetObservation(preset)` accepts Classic (`0`), Enhanced (`1`), or `nil` to clear. The getter reflects the supplied value. This observation is independent of the pre-login setter, whose connection to the in-game value is unknown.
- [ ] Invalid host inputs fail before mutation. The observations do not emit synthetic native service events.

## Implementation inventory

- `src/c_api/c_quest_log.rs` — calling membership.
- `src/c_api/experience_preset.rs` — Forever preset observation.

## Tests asserting this spec

- `tests/c_factory_m4_contracts.rs` — selected MapUtil decision.
- `tests/wowforever_finite_constants.rs` — selected NameplatesOverrides decision.

## Known gaps (current cycle)

- [ ] Exact native calling membership derivation and event lifecycle.
- [ ] Native pre-login-to-game preset propagation, initial value, and refresh notification.

## Out of scope

- Server-side calling availability or account preset mutation.
