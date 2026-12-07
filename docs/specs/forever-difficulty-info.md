# Forever difficulty information

WoW Forever's `GetDifficultyInfo(difficultyID)` reads a supplied scenario catalog. Retail continues to use the pinned Difficulty DB2 export. Both profiles use the selected Blizzard `DifficultyUtil` and `PVPUtil` owners rather than the temporary startup utility tables.

## What it must do

- [ ] `A_Admin.SetDifficultyInfoObservations(json)` (Forever only) atomically replaces the catalog with the JSON array of observations. An empty array is the initial catalog and clears supplied records.
- [ ] Each record supplies `difficultyID` (unsigned 32-bit integer), nonempty `name` and `instanceType`, boolean `isHeroic`, `isChallengeMode`, `displayHeroic`, `displayMythic`, `isLFR` and `isUserSelectable`, and optional unsigned integer `toggleDifficultyID`, `minPlayers`, `maxPlayers`. Duplicate IDs, malformed records and min greater than max are invalid.
- [ ] `GetDifficultyInfo` returns the eleven fields in the documented order, with nil for absent optional fields. No observation means zero results in the simulator.
- [ ] The original `DifficultyUtil.GetMaxPlayers` returns different values for supplied catalog entries, and Retail continues to return the pinned rows.

Example input:

```lua
A_Admin.SetDifficultyInfoObservations([=[[
  {"difficultyID":710001,"name":"Small scenario","instanceType":"party",
   "isHeroic":true,"isChallengeMode":false,"displayHeroic":true,
   "displayMythic":false,"isLFR":false,"minPlayers":3,"maxPlayers":5,"isUserSelectable":true}
]]=])
```

VERIFIED: both pinned `Blizzard_APIDocumentationGenerated/InstanceDocumentation.lua:60–82` declare the eleven results. `Blizzard_FrameXMLUtil/DifficultyUtil_Shared.lua:101` (Retail) and `:105` (Forever) select result ten, caching it per difficulty ID. Hosts must supply rows before the original consumer caches them. No Forever difficulty catalog or flag derivation is inferred. Native miss arity is unverified; zero results is the simulator's empty observation contract.

### Local difficulty selection

- [ ] **VERIFIED (Forever 70707 declarations):** `InstanceDocumentation.lua:199,209,220` declares the dungeon, legacy raid and raid selectors. The raid selectors also accept an optional `force` flag.
- [ ] **INFERRED:** Outside an instance, each selector updates the corresponding local preference for IDs in the original menu family. This does not change the observed instance or constitute server acceptance. `force` and dynamic in-instance switching remain unmodeled.
- [ ] The original Unit Popup buttons select normal and heroic dungeons, different primary raid difficulties, and different legacy raid sizes. Legacy size matching reads the supplied catalog.

## How it works

- [Instance model and API architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/forever_difficulty_info.rs` — validated Forever catalog and query.
- `src/lua_api/globals/real/difficulty_info.rs` — unchanged Retail DB2 query.
- `src/lua_api/globals/real/instance_legacy.rs` — local difficulty selection shared with Retail.

## Tests asserting this spec

- `tests/difficulty_info.rs` — original selected utility, distinct counts, full result tuples and atomic replacement.
- `tests/startup_api_glue.rs` — no pre-Game utility-provider assertion is weakened.
- `tests/forever_startup_services.rs` — selected original Unit Popup actions and the resulting preferences.

## Known gaps (current cycle)

- [ ] Native Forever catalog source, miss and invalid-input arity, and client data-refresh policy remain unverified.

INFERRED: `IsLegacyDifficulty` (Forever `InstanceDocumentation.lua:180`) reads optional `isLegacy` per observation; absent rows or flags return nil. The original `Blizzard_UnitPopup/Mainline/UnitPopup.lua:7` normalizes the supplied legacy heroic ID.

## Out of scope

- Native instance-difficulty selection policy, catalog discovery, and refreshing the original Lua utility's private cache.
