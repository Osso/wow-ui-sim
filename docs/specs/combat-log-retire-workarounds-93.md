# Combat-log workaround retirement (lane retire-workarounds-93)

This spec selects a coherent subset of `src/lua_api/workarounds/temporary/combat_log_state.rs` for retirement into the Rust model under `src/c_api/`, for Retail and WoW Forever only. It extends [combat-log history state](combat-log-history-state.md) and [combat-log event filters](combat-log-event-filters.md); it does not change their contracts. Publication on PTR, Mists, Wrath, Era and Anniversary stays equal to base `664d87013b`, and Forever `C_CombatLogInternal` publication also stays exactly at base (see Evidence).

## Selection

### Retired in this lane

- [ ] Fabricated Lua state fields are removed on Retail/Forever: the temporary bootstrap no longer creates the `__wow_combat_log_state` global, `C_CombatLog._state`, the Forever secure `_state` alias, or any `filterSettings` Lua slot. The Rust `apply_filter_settings` retains nothing and writes no Lua field; it only dispatches `COMBAT_LOG_APPLY_FILTER_SETTINGS` with the supplied value, as at base.
- [ ] Dead Lua fallbacks behind Rust on Retail/Forever are removed for: public `GetEntryCount`, `GetCurrentEntryInfo`, `ShouldShowCurrentEntry`, `GetEntryRetentionTime`, `AreFilteredEventsEnabled`, `GetMessageLimit`; secure `GetEntryCount`, `GetCurrentEntryInfo`, `SeekToNewestEntry`, `SeekToPreviousEntry`, `GetCurrentEventInfo`. Each removal is gated `if not modelCombatLogHistory` (plus `publishLegacySecureCurrentEvent` for the secure getter), so PTR and Classic publication is unchanged. No member is added or removed on any profile by these removals: Rust already wins the `rawget == nil` guard at base because `register_globals` runs before the temporary bootstrap.

### Kept in the temporary file (explicitly out of this subset)

- The shared Lua `__wow_combat_log_state` table, its `_state` alias and all history fields (`entries`, `createdMessages`, cursor scalars, retention/message-limit/filtered defaults) for PTR and the Classic profiles, including the Era/Anniversary/Wrath empty-history validity and advance rules in [classic empty combat-log history](classic-empty-combatlog-history.md).
- Legacy plain globals (`CombatLogAdvanceEntry`, `CombatLogSetCurrentEntry`, and the `CombatLog*` aliases) for non-model profiles; on Retail/Forever they remain owned/deprecated by `Blizzard_DeprecatedCombatLog` and are not republished by the simulator.
- `publishLegacyFilters`, `publishLegacyObjectMatch`, `publishLegacyGlobals` and `publishClassicEmptyHistory` gating for non-model profiles.
- The `CombatLogInbound` fallback for non-selected profiles (Retail/PTR/Forever keep the selected Blizzard owner).
- `StoreMessage`/`createdMessages` handling: unused on Retail/Forever at base (Rust owns `created_messages`); retained only inside the non-model Lua fixture.

## Evidence and consumers

- **VERIFIED (pinned caches):** Retail cache build 70783 (`.wow-ui-sim-blizzard-ui-provenance` line 4: `version=12.1.5.70783`) and WoW Forever cache build 70707, while the clean-room evidence builds are Retail 70688 and Forever 70707 — label each build by source. Retail/Forever-cache `CombatLogDocumentation.lua`, `CombatLogSecureDocumentation.lua`, `CombatLogInternalDocumentation.lua`, `Blizzard_CombatLogProcessor.lua` and `Deprecated_CombatLog.lua` are byte-identical between the retail and Forever caches; PTR documentation/deprecation files match, while the PTR processor bytes differ (mainline TOC still selects it).
- **VERIFIED (cache census):** the original consumer in both profiles is `Blizzard_CombatLogProcessor` (TOC `AllowLoadGameType: mainline`, `UseSecureEnvironment: 1`). It calls secure `GetCurrentEntryInfo`, `GetCurrentEventInfo`, `GetEntryCount`, `ShouldShowCurrentEntry`, `SeekToNewestEntry`, `SeekToPreviousEntry`, `CreateCombatLogMessage`, `AddEventFilter`, `ClearEventFilters`, and public `GetMessageLimit`, `DoesObjectMatchFilter`. No cached Blizzard consumer reads `C_CombatLogInternal`, `C_CombatLog._state`, `__wow_combat_log_state`, `CombatLogAdvanceEntry` or `IsCombatLogRestricted`; those names appear only in documentation tables or simulator tests.
- **VERIFIED (simulator source):** at base, Rust registration (`missing_surface::register_all` inside `register_globals`) runs before `apply_temporary_bootstrap`, so every rawget-guarded Lua definition listed above is unreachable on Retail/Forever. The only live Lua effects on those profiles are the `_state` creation/alias and the Forever secure alias.
- **VERIFIED-negative (clean-room, Retail 70688/Forever 70707):** no Lua-visible `_state`, `filterSettings` or diagnostic field exists natively on either namespace; the settings value cannot be read back from Lua; there is no native `C_CombatLogInternal` table (documentation-only namespace). Publication of Internal therefore stays at base: Forever keeps its existing Rust registration, Retail gains none.
- **VERIFIED (clean-room):** public and secure `GetCurrentEventInfo` are the same native function; a tainted caller gets zero returns and no error. **UNKNOWN (clean-room):** empty-history and success-tuple arity of `GetCurrentEventInfo`; where `ApplyFilterSettings` stores its value; whether a second call replaces or accumulates it. This lane asserts none of those: it retains no settings value and fabricates no read-back field. The build-gate byte that switches public member blocks at runtime is likewise UNKNOWN and is not modeled here.

## Tests asserting this spec

- `tests/combat_log_history.rs::original_processor_refilters_empty_and_host_supplied_history` — Retail/Forever original-processor traversal and empty results; its settings check asserts delivery through the original consumer: after `ApplyFilterSettings`, the loaded `__secureenv.CombatLogProcessor:GetFilterSettings()` returns the supplied table, and no `_state` field is fabricated (existing selector; must stay green; a no-op `ApplyFilterSettings` fails it).
- `tests/c_namespace_noop_replacements.rs::documented_getters_share_concrete_fixture_entries` — Forever Internal/Secure shared host entries (existing selector; must stay green; base Forever publication preserved).
- New selectors in `tests/combat_log_retire_workarounds_93.rs`: no fabricated `_state`/`__wow_combat_log_state` on Retail/Forever (RED at base, where both exist); public/secure `GetCurrentEventInfo` agree on host entries; dead Lua fallbacks absent as Lua closures on Retail/Forever; Forever Internal base publication preserved; PTR preservation (`ptr_publication_stays_equal_to_base`). The model-only selectors compile out on PTR (0 cases run there); the PTR preservation selector passes at base and at the lane head on PTR (`1 passed; 0 failed` with `--exact`). The RED selectors must fail on base (bound to base executable/dylib hashes) and pass at the lane head on Retail and Forever (`1 passed; 0 failed` with `--exact`).

## Out of scope

- PTR/Classic history model, populated replay policy, filter matching semantics, retention pruning, message-limit enforcement, secret/taint refusal shapes beyond existing simulator policy, `IsCombatLogRestricted` producer semantics, the runtime build-gate byte, and any vendor Lua edit.
- Changing defaults: empty history, retention `300`, message limit `300`, filtered-events disabled remain the existing inferred fixture defaults.
