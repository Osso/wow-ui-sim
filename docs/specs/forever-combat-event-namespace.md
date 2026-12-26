# Forever current combat-event getter publication

Forever publishes the current-event getter of the [history model](combat-log-history-state.md) only in `C_CombatLogSecure` of the secure environment, not in `C_CombatLog`, `C_CombatLogInternal` or the deprecated global. See the [addon comparison investigation](../wiki/investigations/forever-addon-comparison.md).

## What it must do

- [x] A fresh Forever environment exposes neither `C_CombatLog.GetCurrentEventInfo` nor `CombatLogGetCurrentEventInfo`.
- [x] Loading the unchanged `Blizzard_DeprecatedCombatLog` publisher with `loadDeprecationFallbacks` enabled does not create either missing getter; reapplying simulator bootstrap does not resurrect them.
- [x] `C_CombatLogSecure.GetCurrentEventInfo` reads the supplied entries, follows the current-entry navigation, and returns nil after clearing entries.
- [ ] `C_CombatLogInternal` does not exist: VERIFIED absent in 70707, and no stock file calls it.
- [x] EpicDamageMeter's unmodified capability predicate selects the meter API on Forever.
- [x] Other profiles retain their existing public getter and deprecated-global compatibility behavior.

## How it works

- [Cached addon comparison](../forever-addon-comparison.md) — investigation scope and evidence boundaries.
- `src/c_api/combat_log_history.rs` registers no public member for Forever. No post-vendor global deletion or addon flag override occurs.

## Implementation inventory

- `src/c_api/combat_log_history.rs` — the getter of `C_CombatLogSecure`.
- `tests/c_namespace_noop_replacements.rs` — direct, actual deprecated-publisher, capability-selection, and shared-fixture regressions.

## Tests asserting this spec

Existing grouped `integration` target:

- `forever_combat_namespace::direct_environment_selects_meter_without_legacy_getter`
- `forever_combat_namespace::deprecated_publisher_does_not_restore_legacy_getter`
- `forever_combat_namespace::the_secure_getter_follows_the_supplied_history`
- Existing `combat_log_globals_have_stable_stub_behavior` and `combat_log_namespaces_iterate_seeded_entries_and_messages` retain profile-specific expectations.

The existing unit `installs_shared_combat_log_state_and_navigation` uses the getter appropriate to its profile.

## Evidence

Pinned Forever 1.60.1.69913 source cache:

- `Blizzard_APIDocumentationGenerated/CombatLogDocumentation.lua`: public `C_CombatLog` does not declare the getter.
- `CombatLogInternalDocumentation.lua`: `C_CombatLogInternal.GetCurrentEventInfo`, environment `All`. The client does not register it.
- `CombatLogSecureDocumentation.lua`: `C_CombatLogSecure.GetCurrentEventInfo`, environment `SecureOnly`.
- `Blizzard_DeprecatedCombatLog/Deprecated_CombatLog.lua:18`: the global merely aliases the public member; it does not manufacture an implementation when the member is nil.
- `Blizzard_CombatLogProcessor/Blizzard_CombatLogProcessor.lua:105`: authored consumer of the secure getter.

Cached EpicDamageMeter file `8930362`, SHA-256 `46e66770c867f57a51de4726f858bfc6b88dfa2e7935312023d80e494700ab22`, `Core/Constants.lua`: checks the legacy getter's absence before selecting `C_DamageMeter` on non-Retail clients. This is the consumer motivation, not authority for removing other APIs.

## Development proof

At `9862dc7b3`, the three new Forever tests pass, as do the two existing shared combat-log tests under both Forever and Retail (7 executions total). Initial RED was 0/3. Moving the fixture getter alone reached 1/3: the generic namespace synthesizer still invented the missing public member. Declaring that member absent at C API registration completed GREEN 3/3.

Retail is the executed representative of the unchanged non-Forever publication branch; other non-Forever profiles were not separately run. The existing unit navigation test was updated for the profile-specific getter but not executed in this slice. A cancelled diagnostic has no proof credit. Commands, revisions, and full logs: `/tmp/forever-combat-namespace-development-ledger.json`.

## Known gaps (current cycle)

Independent final verification at `572f1c23c` passes the bounded publication/fixture contract, including the profile-sensitive navigation unit. The actual cached EpicDamageMeter package starts without Lua errors and its modern consumer completes 60 updates with two visible named rows. This is seeded-data evidence, not native combat or secure-environment conformance. See the [follow-up proof record](../forever-addon-comparison.md#follow-up-verification).

## Out of scope

- Real combat history, combat-event production, payload secrecy, and taint refusal of the secure getter on Forever.
- Removing other combat-log compatibility methods, changing other profiles' API contracts, vendor/addon edits, or forcing EpicDamageMeter flags.
