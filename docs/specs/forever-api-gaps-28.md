# Forever session and catalog reads

Forever 1.60.1.70707 exposes ten documented functions over the existing simulator models. Pinned references below are under `Blizzard_APIDocumentationGenerated/` in the Forever cache. The model is INFERRED for Forever until native evidence establishes the exact policies.

## What it must do

- [ ] `C_ChatInfo.IsLoggingChat` and `IsLoggingCombat` report the session toggles; the latter reports the independent advanced logging CVar (`ChatInfoDocumentation.lua:363,372`).
- [ ] `C_DateAndTime.AdjustTimeByMonths` adjusts a civil date by signed months, clamps the day to the destination month, and preserves hour and minute (`DateAndTimeDocumentation.lua:43`).
- [ ] `C_DeathInfo.GetDeathReleasePosition` returns the supplied release coordinates for the requested map while dead with an available corpse, separately from corpse coordinates (`DeathInfoDocumentation.lua:26`).
- [ ] `C_TransmogCollection.GetCategoryTotal` counts distinct visuals in the specified category, and `GetCategoryCollectedCount` counts collected visuals in that category (`TransmogItemsDocumentation.lua:317,265`). The counts ignore search and display filters.
- [ ] `C_MythicPlus.GetRewardLevelFromKeystoneLevel` returns the supplied weekly reward item level for that key, or nil when unsupplied (`MythicPlusInfoDocumentation.lua:122`).
- [ ] `C_MountJournal.GetAllCreatureDisplayIDsForMountID` returns supplied nonzero display IDs in provider order, preserving duplicates; an unknown mount returns an empty array (`MountJournalDocumentation.lua:53`).
- [ ] `C_UnitAuras.AddAuraSound` registers the requested unit, spell, sound and trigger; matching aura changes produce playback observations. `RemoveAuraSound` removes only the supplied handle and stops subsequent playback for it (`UnitAuraDocumentation.lua:11,533`). The selected `Blizzard_Deprecated/Shared/Deprecated_12_1_0.lua:22–26` legacy wrapper uses the same registration model.

## How it works

- [Date and time observations](date-and-time-observations.md)
- [Aura sound registration](private-aura-sound-add-context.md) and [removal](private-aura-sound-removal.md)

## Implementation inventory

- `src/c_api/c_chat_info.rs` — session log queries.
- `src/c_api/c_date_and_time/civil_arithmetic.rs` — month arithmetic.
- `src/c_api/c_death_info.rs` — separate release coordinates and admin input.
- `src/c_api/c_transmog_collection.rs` — distinct visual counts.
- `src/c_api/scenario_observations/activity_catalog.rs` — supplied keystone reward projection.
- `src/c_api/c_mount_spell_lookup.rs` — supplied display rows.
- `src/c_api/private_aura_sounds.rs` and `private_aura_sounds/` — registration, removal and playback observations.

## Tests asserting this spec

- `tests/forever_api_gaps_28.rs` — independent two-input selectors.

## Known gaps (current cycle)

- [ ] Native Forever acquisition, absence policies and aura sound restrictions remain UNKNOWN; the simulator currently reuses the existing modeled inputs and rules.

## Out of scope

- New game data catalogs, native sound mixing, and behavior outside Forever.
