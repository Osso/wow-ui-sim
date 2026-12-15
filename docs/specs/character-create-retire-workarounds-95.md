# Character-create race lookups retire temporary Lua defaults

Lane `retire-workarounds-95` replaces part of
`src/lua_api/workarounds/temporary/character_create_defaults.rs` with Rust
modelled state in `src/c_api/c_character_creation.rs` /
`src/c_api/c_character_creation/race_catalog.rs` for Retail and WowForever.
Consistent with [selection state](character-create-selection-state.md),
[blocked races](character-create-blocked-races.md), and
[allied race achievements](character-create-allied-race-achievements.md):
host-supplied rows, fresh tables per call, no invented eligibility.

## Subset retired on Retail and WowForever

- `C_CharacterCreation.GetAvailableRaces`
- `C_CharacterCreation.GetRaceDataByID`
- `C_CharacterCreation.GetFactionForRace`
- `C_CharacterCreation.GetNameForRace`
- `C_CharacterCreation.GetRaceIDFromName`

VERIFIED (shipped Lua): Retail
`Blizzard_CharacterCreate/Blizzard_CharacterCreate.lua:1636,1777,1818,2365`
and Forever `Camelot/Blizzard_CharacterCreate.lua:1772,1937,1976,3263` call
the first three through the original `UpdateState`, `UpdateRaceButtons`,
`GetAllValidRaces`, and `SelectOtherRaceAvailable` openers. Retail and
Forever `Blizzard_GlueXML/Mainline/CharacterServices.lua:354` calls
`GetRaceDataByID(GetRaceIDFromName(raceFilename))` in `GetPopupText`;
`racialAbilities` (Retail `:1192`, Forever `:1308-1313`) and
`isAlliedRace`/`hasHeritageArmor` (same file `:341`, comment block) read the
published row.

Race row fields published by the Rust producer: `raceID`, `name`
(sex-aware via the existing race-text catalog), `fileName`,
`factionInternalName`, `isNeutralRace`, `isAlliedRace`, `enabled`,
`disabledReason`, `createScreenIconAtlas`, `loreDescription`,
`racialAbilities` (fresh merged rows from the existing
`publish_racial_traits` merge; VERIFIED always-table from clean-room R67,
Forever/Retail comparison pending at spec time).

The default offline roster preserves the former temporary workaround's
24 race IDs and roster fields (INFERRED: simulator offline scenario, not a
native availability claim); `name`/`fileName`/`loreDescription` come from
the profile JSON catalogs under `data/character-creation/` (VERIFIED
exports). `GetRaceDataByID` miss returns one nil (VERIFIED R67 normal
path). `GetFactionForRace` and `GetNameForRace` miss behaviour and
`GetRaceIDFromName` matching/miss behaviour follow the clean-room answers
recorded in the lane report; unknown values stay UNKNOWN and are not
asserted beyond the documented fallback.

On Retail and WowForever the temporary Lua definitions of these five
members are removed; on every other profile the temporary Lua fallback
stays byte-identical in behaviour (publication equal to base). PTR
publication therefore stays at base.

## Kept in the temporary workaround (not retired here)

- `__wow_character_create_races` / `__wow_character_create_classes`
  roster globals and class catalog selection helpers (Rust selection
  already reads them; retiring the roster is a separate lane).
- Noop preview/model setters: `ClearCharacterTemplate`,
  `SetCharCustomizeFrame`, `SetCharCustomizeBackground`, `SetModelAlpha`,
  `PlayClassIdleAnimationOnCharacter`,
  `PlayCustomizationIdleAnimationOnCharacter`, `DestroyAuxModel`
  (native argument/state semantics UNKNOWN; no modelled state).
- `IsGuildNameValid` (no Retail/Forever shipped consumer found).
- `GetAvailableCustomizations` fake category fallback for legacy
  profiles (Retail/Forever already route through the Rust publisher and
  the seen-choices wrapper).
- Legacy-only blocks: name-validation guess, submit guesses, creation
  selection/policy/background/template/class-restriction/blocked-race
  Lua for non-Retail/Forever profiles.
- `ClearPreviewChoices` patches (user-approved guesses, not native
  evidence), PTR Lua facing/altered-form/trial-boost/preview fallbacks,
  and the non-Retail frame-seeding `patch()` wrappers.

## Tests asserting this spec

- `tests/character_create_retire_workarounds_95.rs` — original-consumer
  openers (`UpdateState`, race buttons, `SelectOtherRaceAvailable`,
  `GetPopupText` path) plus fresh-table and miss checks; PTR preservation
  selector.
