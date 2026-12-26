# Combat-log event filter records

Stage Retail/PTR/Forever/Mists AddEventFilter and sibling ClearEventFilters in `src/c_api/c_combat_log/filter_records.rs`. The retained records also drive original quick-filter replay through the inferred simulator matcher on Retail and Forever. [Consumer selection and RED discipline](../wiki/investigations/consumer-selection-and-red-proof.md) govern acceptance.

## What it must do

- [x] Original TOC-selected secure Blizzard_CombatLogProcessor SetFilterSettings/ApplyFilterSettings adds supplied filter records and replaces them after clear; empty settings clear them all on Retail, PTR and Forever.
- [ ] VERIFIED on Retail, PTR and Forever (clean room answer 311, C): `C_CombatLog` does not have `AddEventFilter`, `ClearEventFilters`, `GetCurrentEntryInfo`, `GetCurrentEventInfo`, `GetEntryCount`, `SeekToNewestEntry`, `SeekToPreviousEntry` and `ShouldShowCurrentEntry`. They and `CreateCombatLogMessage` belong to `C_CombatLogSecure`, which only the secure environment has.
- [ ] On Mists, public C_CombatLog and C_CombatLogSecure each retain independent filter records; public clear does not erase secure records. Independence is simulator staging policy, not established native behavior.
- [ ] Preserve argument order, count, nil positions and values without coercion or inferred defaults. A simulator-only diagnostic returns a fresh packed-record snapshot for the supplied namespace; it is not a WoW API.
- [ ] Do not reset filtered-event enablement when clearing filter records: these are distinct state domains.

- [ ] INFERRED: Alternatives are ORed. A rule matches when the event name and both supplied endpoint selectors match. Nil omits a selector; an empty event string selects no event. Numeric selectors use the documented object groups; string selectors match GUIDs.

## How it works

- [Lua API subsystem](../lua-api.md)
- [Original-consumer proof rules](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_combat_log/filter_records.rs`: namespace filter-record ownership and diagnostic query.
- `src/c_api/c_combat_log.rs`: the object-group predicate that matching uses.
- `src/lua_api/env_init/mod.rs`: register before secure environment capture and legacy alias creation.
- `src/lua_api/workarounds/temporary/combat_log_state.rs`: legacy no-op Add and enablement-resetting Clear of Era, Anniversary and Wrath only.
- `src/lua_api/workarounds/temporary/startup_service_capability_defaults.rs`: remove replaced secure-clear no-op.

## Tests asserting this spec

`tests/combat_log_event_filters.rs`, selector `combat_log_event_filters::original_processor_replaces_and_clears_filter_records`, compiles for Retail, PTR and Forever. It loads the real dependency closure, checks secure function provenance and executes the original method without overrides.

### Static contradiction table (each listed selector stands alone)

| Selector | Required observations | Constant producer contradicted by | No-op producer contradicted by |
| --- | --- | --- | --- |
| `combat_log_event_filters::original_processor_replaces_and_clears_filter_records` | secure 2 distinct rows -> 1 different row -> 1 empty-event row -> 0; public 1 -> 0 with secure unchanged | one fixed snapshot cannot satisfy counts 2, 1, 0 and different event/GUID values; constant add/clear return values do not alter required state | add no-op fails first 2-row observation; clear no-op accumulates 3 rows instead of replacement 1, or leaves 1 after empty settings; public add/clear no-op fails 1 -> 0 |

case032/033 settings-identity checks are **preservation only**, not independent producer RED. **VERIFIED (WoW Forever 1.60.1 simulator):** the exact original-consumer selector passes after the filter-record provider is registered. This proves simulator behavior, not native event matching or restrictions.

## Known gaps (current cycle)

- [x] Exercise the original processor on Forever and assert separate public/secure records, replacement, empty-setting clear, nil preservation and snapshot isolation.
- [x] Fix the Retail secure-namespace identity mismatch: register filter records on the secure environment's C_CombatLogSecure table, so the original consumer and diagnostic use the same namespace identity.
- [ ] Run the exact selector on PTR; current PTR proof is compile-only.
- [x] Run stock Retail and Forever startup and compare the full JSON message/count maps with their `[]` baselines.

## Retail object classification

`C_CombatLog.DoesObjectMatchFilter` is not a whole-event filter. **VERIFIED (70688, R88h138):** a shared special bit matches immediately. Otherwise, at least one shared bit must exist in each of affiliation, reaction, control, and type. A missing group is not a wildcard and zero matches nothing. **INFERRED (70783):** Retail uses that predicate with the five masks declared by the pinned `CombatLogConstantsDocumentation.lua:68–72`. The simulator accepts signed bit-library words and unsigned enum words; exact native coercion is UNKNOWN.

The `original_combat_log_colors_require_a_match_in_each_flag_group` selector loads `Blizzard_CombatLogBase` and calls the selected color function. The friendly party player gets its configured red; the party pet with the same affiliation, reaction, and control gets the default gray. An any-overlap, exact-equality, or constant predicate cannot satisfy both observations.

## Out of scope

Cached `CombatLogSecureDocumentation.lua` declares AddEventFilter and ClearEventFilters with `HasRestrictions = true`, `Environment = SecureOnly`, but **no Arguments, Returns or SecretArguments declarations**. Public `CombatLogDocumentation.lua` does not declare these members. Therefore argument validation/coercion/arity, return values, secret handling and restriction enforcement are **UNKNOWN**, not inferred from the lack of declarations. Accepting opaque arguments and returning no values is staging policy, not native parity. Consumer evidence supplies only nil/string event lists and nil/number/GUID source/destination selectors; no undocumented rejection rules are introduced.

UNKNOWN: Native whole-event matching, history ingestion/traversal and public/secure native sharing. The [history contract](combat-log-history-state.md) distinguishes simulator matching from native behavior. Mists/Era/Anniversary reject the mainline-only TOC despite cached files; Wrath rejects mainline and has no cached processor.
