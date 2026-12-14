# Combat-log workaround retirement (lane retire-workarounds-93)

This spec selects a coherent subset of `src/lua_api/workarounds/temporary/combat_log_state.rs` for retirement into the Rust model under `src/c_api/`, for Retail and WoW Forever only. It extends [combat-log history state](combat-log-history-state.md) and [combat-log event filters](combat-log-event-filters.md); it does not change their contracts. Publication on PTR, Mists, Wrath, Era and Anniversary stays equal to base `664d87013b`.

## Selection

### Retired in this lane

- [ ] `C_CombatLog._state` table creation and aliasing move from the Lua bootstrap to Rust registration in `src/c_api/combat_log_history.rs` (Retail and Forever: `C_CombatLog._state` is one fresh table whose `filterSettings` slot starts absent/nil; Forever: `C_CombatLogSecure._state` aliases the same table, as at base). Retail secure-environment publication is unchanged: no `_state` is fabricated there (native presence is UNKNOWN, pending clean-room answer).
- [ ] `C_CombatLogInternal.GetCurrentEventInfo` is registered by Rust on Retail (declaration-backed: `CombatLogInternalDocumentation.lua`, Environment = "All", identical bytes on Retail/Forever/PTR) in addition to the existing Forever registration. The Lua else-branch installs for Internal and for secure `GetCurrentEventInfo` are removed; the secure getter remains installed by Lua only on non-model profiles.
- [ ] Dead Lua fallbacks behind Rust on Retail/Forever are removed for: public `GetEntryCount`, `GetCurrentEntryInfo`, `ShouldShowCurrentEntry`, `GetEntryRetentionTime`, `AreFilteredEventsEnabled`, `GetMessageLimit`; secure `GetEntryCount`, `GetCurrentEntryInfo`, `SeekToNewestEntry`, `SeekToPreviousEntry`, `GetCurrentEventInfo`. Each removal is gated `if not modelCombatLogHistory` (or an equivalent new flag), so PTR and Classic publication is unchanged. No member is added or removed on any profile by these removals: Rust already wins the `rawget == nil` guard at base because `register_globals` runs before the temporary bootstrap.

### Kept in the temporary file (explicitly out of this subset)

- The shared Lua `__wow_combat_log_state` table and all history fields (`entries`, `createdMessages`, cursor scalars, retention/message-limit/filtered defaults) for PTR and the Classic profiles, including the Era/Anniversary/Wrath empty-history validity and advance rules in [classic empty combat-log history](classic-empty-combatlog-history.md).
- Legacy plain globals (`CombatLogAdvanceEntry`, `CombatLogSetCurrentEntry`, and the `CombatLog*` aliases) for non-model profiles; on Retail/Forever they remain owned/deprecated by `Blizzard_DeprecatedCombatLog` and are not republished by the simulator.
- `publishLegacyFilters`, `publishLegacyObjectMatch`, `publishLegacyGlobals` and `publishClassicEmptyHistory` gating for non-model profiles.
- The `CombatLogInbound` fallback for non-selected profiles (Retail/PTR/Forever keep the selected Blizzard owner).
- `StoreMessage`/`createdMessages` handling: unused on Retail/Forever at base (Rust owns `created_messages`); retained only inside the non-model Lua fixture.

## Evidence and consumers

- **VERIFIED (pinned caches):** Retail (70688) and WoW Forever (70707) `CombatLogDocumentation.lua`, `CombatLogSecureDocumentation.lua`, `CombatLogInternalDocumentation.lua`, `Blizzard_CombatLogProcessor.lua` and `Deprecated_CombatLog.lua` are byte-identical between the two profiles; PTR documentation/deprecation files match, while the PTR processor bytes differ (mainline TOC still selects it).
- **VERIFIED (cache census):** the original consumer in both profiles is `Blizzard_CombatLogProcessor` (TOC `AllowLoadGameType: mainline`, `UseSecureEnvironment: 1`). It calls secure `GetCurrentEntryInfo`, `GetCurrentEventInfo`, `GetEntryCount`, `ShouldShowCurrentEntry`, `SeekToNewestEntry`, `SeekToPreviousEntry`, `CreateCombatLogMessage`, `AddEventFilter`, `ClearEventFilters`, and public `GetMessageLimit`, `DoesObjectMatchFilter`. No cached Blizzard consumer reads `C_CombatLogInternal`, `C_CombatLog._state`, `__wow_combat_log_state`, `CombatLogAdvanceEntry` or `IsCombatLogRestricted`; those names appear only in documentation tables or simulator tests. Retirement RED therefore uses the original processor for history/settings behavior and the documented Internal declaration (Environment = "All") for the Internal member; no consumer is modified.
- **VERIFIED (simulator source):** at base, Rust registration (`missing_surface::register_all` inside `register_globals`) runs before `apply_temporary_bootstrap`, so every rawget-guarded Lua definition listed above is unreachable on Retail/Forever. The only live Lua effects on those profiles are the `_state` creation/alias and the Forever secure alias.
- **INFERRED (simulator mapping):** moving `_state` creation to Rust preserves the Lua-visible table identity that `combat_log_history.rs::assert_filter_settings_are_rust_backed` and `apply_filter_settings` already rely on (`C_CombatLog._state.filterSettings` identity). Native `_state` presence remains UNKNOWN until the clean-room answer; this lane claims simulator-source parity only, not native parity.
- **UNKNOWN (native):** whether native Retail exposes `C_CombatLogInternal.GetCurrentEventInfo` to ordinary-environment callers, its taint refusal shape, and its empty-history arity; whether any native `_state` field exists. Questions were sent to the clean-room session via the parent lane; no behavior in this subset depends on inventing answers (Internal getter delegates to the existing Rust current-event implementation; empty results follow the existing simulator mapping).

## Tests asserting this spec

- `tests/combat_log_history.rs::original_processor_refilters_empty_and_host_supplied_history` — Retail/Forever original-processor traversal, empty results, and `_state.filterSettings` identity (existing selector; must stay green).
- `tests/c_namespace_noop_replacements.rs::documented_getters_share_concrete_fixture_entries` — Forever Internal/Secure shared host entries (existing selector; must stay green).
- New selectors in `tests/combat_log_retire_workarounds_93.rs`: Retail Internal getter shares host entries with the secure getter and returns one nil when empty; `_state` is a Rust-created table on Retail (no secure `_state` fabricated) and aliased on Forever; dead Lua fallbacks are absent as Lua closures on Retail/Forever while PTR/Classic publication is unchanged. Each new selector must fail on base (RED bound to base executable/dylib hashes) and pass at the lane head on Retail, Forever and PTR (`1 passed; 0 failed` with `--exact`).

## Out of scope

- PTR/Classic history model, populated replay policy, filter matching semantics, retention pruning, message-limit enforcement, secret/taint refusal shapes beyond existing simulator policy, `IsCombatLogRestricted` producer semantics, and any vendor Lua edit.
- Changing defaults: empty history, retention `300`, message limit `300`, filtered-events disabled remain the existing inferred fixture defaults.
