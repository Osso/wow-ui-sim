# Forever basic queries 30

Forever 1.60.1.70707 exposes thirteen documented functions over existing
simulator models. The simulator projects supplied state; native failure and
secret-argument policies remain UNKNOWN. Pinned references below are under
`Blizzard_APIDocumentationGenerated/` in the Forever cache. Parallel
`forever-fix-59` (currency, action cooldown, talent micro-button and guild
ranks notifications) is untouched.

## What it must do

- [ ] `C_PaperDollInfo.GetInspectRatedBGData` reads the selected inspected
  unit's supplied rated-battleground record (`PaperDollInfoDocumentation.lua:146`;
  structure `:481`). `GetInspectRatedSoloShuffleData` (`:155`) and
  `GetInspectRatedBGBlitzData` (`:137`) read the shuffle and blitz records
  (`InspectPVPData` `:469`). Records come from
  `A_Admin.SetInspectRatings(unit, json)`; an unsupplied bracket reads as the
  existing zero record. **INFERRED** for Forever; the Retail producer already
  publishes these names. The selected Forever consumer
  `Blizzard_InspectUI/Mainline/InspectPVPFrame.lua:90,102,107` is excluded for
  Camelot (`AllowLoadGameType mainline`, `ExcludeLoadGameType camelot` in
  `Blizzard_InspectUI.toc`), so tests are direct declared-contract tests.
- [ ] `C_PlayerInfo.GetPetStableCreatureDisplayInfoID(index)` returns the
  supplied stable pet's creature display ID from `stable_reads.pets`
  (`PlayerInfoDocumentation.lua:140`); an absent slot returns 0. **INFERRED**
  field reuse (the Forever `PetInfo.display_id` already backs
  `C_StableInfo` reads). The Cata `PetStable.lua:60` consumer is not selected
  on Camelot (`[AllowLoadGameType cata, mists]`), so the test is direct.
- [x] `C_RestrictedActions.InCombatLockdown` does not exist: the clients register only the global
  `InCombatLockdown`, although `RestrictedActionsDocumentation.lua:45` has the member (VERIFIED,
  clean room answer 724). Test: `restricted_lockdown`.
- [ ] `GetRuneCount(runeIndex)` returns the number of Death Knight runes of
  the requested kind (1 Blood, 2 Unholy, 3 Frost) from the existing rune
  model (`PlayerScriptDocumentation.lua:1015`); non-Death-Knight classes read
  0 and an invalid kind returns no values. **INFERRED** kind mapping from the
  existing `GetRuneCooldown`/`SpendRune` admin model.
- [ ] `C_SpecializationInfo.MatchesCurrentSpecSet(specSetID)` returns true
  when the supplied ID equals the active spec set of the current spec
  (`SpecializationInfoDocumentation.lua:379`). **INFERRED:** the simulator
  has no spec-set catalog, so the current spec's own ID is the active set and
  any other ID does not match. The original consumer
  `Blizzard_Soulbinds/Blizzard_SoulbindsConduitList.lua:135,396` calls it
  per conduit row; tests exercise the direct contract.
- [ ] `C_MythicPlus.GetSeasonBestForMap(mapID)` returns the supplied in-time
  and overtime season-best records for the map
  (`MythicPlusInfoDocumentation.lua:172`; `MapSeasonBestInfo` `:279`), or nil
  per missing side. **INFERRED** for Forever: the existing calendar producer
  is published only under `retail-12-0-7`; Forever reuses the same supplied
  `season_best_per_map` model. The Mainline ChallengesUI consumer is not
  selected on Camelot (`AllowLoadGameType standard, mists`), so tests are
  direct.
- [ ] `GetRealmID()` returns the supplied native realm ID
  (`ConnectionDocumentation.lua:60`) from the existing global-observations
  model; `SelectedRealmName()` returns the player's realm name
  (`ConnectionDocumentation.lua:95`), reusing `GetRealmName`'s value.
  Selected Forever consumers call `GetRealmID`
  (`Blizzard_FriendsFrame/Camelot/FriendsFrame.lua:387,2315` via
  `[Game]` Camelot selection); tests exercise the direct contract.
- [ ] `IsEuropeanNumbers()` / `SetEuropeanNumbers(enabled)` read and write
  one local preference flag (`LocalizationDocumentation.lua:140,164`).
  **INFERRED** session-local toggle; native persistence UNKNOWN.
- [ ] `C_AddOnProfiler.GetTicksPerSecond()` returns the existing modeled
  nanosecond-unit frequency (`AddOnProfilerDocumentation.lua:94`), already
  published on Retail under `retail-12-0-0`.

## How it works

- [Selected Forever consumers](../wiki/investigations/consumer-selection-and-red-proof.md)
- [Profiler clock frequency](profiler-clock-frequency.md)
- [Group Finder queue and service availability](group-finder-queue-availability.md)

## Implementation inventory

- `src/c_api/c_paper_doll_info.rs` — publish the inspected-rating trio on
  Forever (backend `src/c_api/c_pvp/rating_observations.rs`).
- `src/lua_api/globals/missing_surface/player_info.rs` — stable-pet display ID.
- `src/c_api/restricted_actions.rs` — namespaced combat-lockdown probe.
- `src/lua_api/globals/real/runes.rs` — rune-kind counts.
- `src/c_api/c_spec.rs` — current-spec-set comparison.
- `src/c_api/c_mythic_plus.rs` — Forever season-best publication over
  `src/c_api/c_mythic_plus_calendar.rs`.
- `src/lua_api/globals/real/global_observations.rs` — realm ID and European
  numbers preference.
- `src/lua_api/globals/real/player_identity.rs` — selected realm name.
- `src/c_api/c_addon_profiler.rs` — ticks-per-second on Forever.

## Tests asserting this spec

- `src/c_api/forever_api_gaps_30_tests.rs` — independent two-input selectors
  registered from `src/c_api/mod.rs` under Retail and Forever test cfgs.

## Known gaps (current cycle)

- [ ] UNKNOWN: native argument secrecy, missing-record results beyond the
  supplied models, the spec-set catalog, and European-numbers persistence.

## Out of scope

- Selected-client panels excluded on Camelot (InspectUI rated rows,
  ChallengesUI), native realm selection at character select, and any
  parallel lane's families (currency, action cooldown, talent micro-buttons,
  guild rank notifications).
