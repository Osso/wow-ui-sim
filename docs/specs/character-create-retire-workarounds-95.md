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
- `C_CharacterCreation.SetModelAlpha` / `GetModelAlpha`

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

Race row fields published by the Rust producer, in the VERIFIED
publisher order (clean-room Q1, Retail 70688 / Forever 70707): `raceID`,
`name` (sex-aware), `fileName`, `loreDescription`,
`alternateFormRaceData` (nil in the offline roster), `isAlliedRace`,
`isNeutralRace`, `hasHeritageArmor` (false; no heritage gate modelled),
`enabled` (true), `disabledReason` (VERIFIED computed default 8 Retail /
9 Forever; meanings UNKNOWN), `uiDisplayOrder` (= raceID, the VERIFIED
fallback), `factionName` (INFERRED equal to the internal name),
`factionInternalName`,
`racialAbilities` (fresh merged rows; VERIFIED always-table), and
`createScreenIconAtlas`. Rows are fresh per call (VERIFIED); list order is
the offline roster order (VERIFIED native order is DB2 cursor order,
UNKNOWN guarantee). Example native race values remain UNKNOWN.
`GetFactionForRace` returns `(factionName, factionInternalName)` and zero
values on an unknown ID (VERIFIED). `GetRaceIDFromName` matches ASCII
case-insensitively and returns 0 on a miss (VERIFIED). `SetModelAlpha`
clamps to [0,1] with NaN/out-of-range becoming 0 and `GetModelAlpha`
reads the stored value back (VERIFIED); both return the verified arities.

`startingLevel` is UNKNOWN: no sourced column exists in the profile
exports under `data/character-creation/`, and base `a05aed0517` did not
publish the field, so the Rust publisher omits it to match base. No
value is invented.

The default offline roster preserves the former temporary workaround's
24 race IDs and roster fields (INFERRED: simulator offline scenario, not a
native availability claim); `name`/`fileName`/`loreDescription` come from
the profile JSON catalogs under `data/character-creation/` (VERIFIED
exports). `GetAvailableRaces` publishes only the 24 selectable roster
rows. `GetRaceDataByID`, `GetNameForRace` and `GetFactionForRace` use
the full profile catalog (59 Retail / 58 WowForever IDs): VERIFIED (Q2)
that `GetRaceDataByID` does not apply the list's eligibility filter.
Catalog races outside the roster keep the sparse fallback row base
published for them (`raceID`, `name`, `fileName`, `loreDescription`,
`racialAbilities`; faction falls back to "Alliance"), matching base
`find_race` in `character_create_defaults.rs`. `GetRaceDataByID` miss
returns one nil (VERIFIED). `GetNameForRace` miss routes to the native
error helper with UNKNOWN observable effect; modelled as zero returns
and not asserted beyond that choice. `GetRaceIDFromName` matches the
full catalog in ascending race-ID order (VERIFIED ASCII
case-insensitive file-string match; duplicate file strings resolve to
the lowest ID as a simulator choice).

`GetModelAlpha` and `GetRaceIDFromName` are Glue-only (VERIFIED Retail
secure-publication CSV rows 695 and 699); they are absent in Game and
registered only on Glue screens. WowForever Game publication for both
is UNKNOWN, so they stay absent in Game there too (base behaviour).
`SetModelAlpha` remains unconditionally registered (base publication).
Screen transitions Game -> Glue -> Game set and clear both members.

On Retail and WowForever the temporary Lua definitions of these five
members are removed; on every other profile the temporary Lua fallback
stays byte-identical in behaviour (publication equal to base). PTR
publication therefore stays at base.

## Kept in the temporary workaround (not retired here)

- `__wow_character_create_races` / `__wow_character_create_classes`
  roster globals and class catalog selection helpers (Rust selection
  already reads them; retiring the roster is a separate lane).
- Remaining noop preview/model setters: `ClearCharacterTemplate`,
  `SetCharCustomizeFrame`, `SetCharCustomizeBackground`,
  `PlayClassIdleAnimationOnCharacter`,
  `PlayCustomizationIdleAnimationOnCharacter`, `DestroyAuxModel`
  (VERIFIED registered with zero returns on both builds, but their
  downstream state is UNKNOWN; no modelled state beyond the noop).
- `IsGuildNameValid` (no Retail/Forever shipped consumer found).
- `GetAvailableCustomizations` fake category fallback: Retail/Forever
  already route through the Rust publisher and seen-choices wrapper,
  and the fake remains only as the Forever unseeded delegate. VERIFIED
  (Q8): empty native data returns `{}` not nil; retiring the fake
  delegate changes the existing screen-populates expectation and is
  deferred with that divergence recorded in the lane report.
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
