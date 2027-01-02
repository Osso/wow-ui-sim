# Documented API surface audit

This audit compares the API functions that Blizzard documents for a client profile with the functions that the simulator registers at runtime after full Blizzard UI startup. It replaces startup errors as the way to find missing API gaps. The test is `tests/api_surface_audit.rs`. The committed gap lists are `tests/data/api_surface/<profile>-missing.txt`. The maintenance tool is `tools/api_surface_audit.py`.

## What it must do

### Documented surface

- [x] Load every `Blizzard_APIDocumentationGenerated/*.lua` file from the active profile's Blizzard UI cache into a separate sandboxed Lua VM. `APIDocumentation:AddDocumentationTable` collects each `Type = "Function"` entry of each `Type = "System"` table as `Namespace.Name`, or as `Name` when the table has no `Namespace` (`_G`). `ScriptObject` tables document widget methods, not globals, so the audit excludes them. A `Namespace` of the function itself replaces the one of its table; an empty one is `_G`.
- [x] Retail only: add the `_G` and namespace rows of `data/project/secure-publication/retail-12-1-5-70688.csv` whose context is not `Glue`. Glue-only rows do not exist in the native Game environment.
- [ ] Forever only: add the names of the wowless table `sim_data_profile::api_profile::API_NAMES`. The table is for build 71427 and the pinned client is 70707. A gap that the 70707 documentation does not have ends with the reason `wowless 71427 only`. Such a row is a question, not a proven gap: it is no reason to add a function until stock 70707 code, the documentation or a clean-room answer shows the function.

### Runtime surface

- [x] Run after full game-screen startup: Retail uses the prefork full-UI parent, and Forever uses the production startup inventory. Both check the two live-event click functions on Character Select instead of Game, and Forever also two game-mode functions of `C_GameRules`.
- [x] A name is present only when a raw lookup in its environment, directly or in a raw namespace table, returns a function. Namespace `__index` fallbacks do not count ([namespace lookup](../wiki/systems/ui-widget-manager-state.md)). Retail checks other secure-only names in `__secureenv` when they have a separate original-consumer RED/GREEN test. Forever checks `C_PingSecure` in `__secureenv`, including the previously published callback members. Other names use `_G`. Missing secure names remain gaps.
- [ ] The audit checks a name in `__secureenv` when the documentation gives it `Environment = "SecureOnly"`, or when the Retail table has publication flag 2 or 6.
- [ ] The stock startup code removes `C_Macro.SetMacroExecuteLineCallback` and `loadstring_untainted` from `_G`. No client has them after that, so the audit reads them before the addons load.
- [ ] The audit checks a name in `__secureenv` when the stock `EnvironmentCleanup.lua` of the client sets the name or its namespace to nil in `_G`. It reads that file at test time, so there is no second list.
- [x] A present function does not count as implemented when it is a simulator-embedded Lua closure (`debug.getinfo(fn, "S").source == "=(string)"`) and `src/lua_api/workarounds/temporary` defines it in Lua (`function X.Name(` or `Name = function`). The audit checks the original Lua function behind a declared API wrapper. These names are gaps with the label `not-yet: temporary Lua workaround`.

### Allowlist

Ten documented names stay `not-yet` because there is no evidence to model: `C_BarberShopInternal.SetQAMode`, `C_WorldSafeLocsUIInternal.GetWorldSafeLocs` and the eight functions `ToggleAnimKitDisplay`, `ToggleCollision`, `ToggleCollisionDisplay`, `ToggleDebugAIDisplay`, `ToggleGravity`, `TogglePlayerBounds`, `TogglePortals`, `ToggleTris`. UNKNOWN (answers 667 and 668): whether a release client registers them, and what they do. The Retail publication table has no row for them, but that table is incomplete and proves no absence.

- [x] Each allowlist line is `<name> # <category>`, sorted by byte order and unique. Lines that start with `#` are comments. The category starts with `intentionally-unsupported`, `not-yet` or `documented by Blizzard, not in the client`.
- [ ] A name with the category `documented by Blizzard, not in the client (<answer>)` is never registered: a clean-room answer shows that the examined client build does not have it. The relabel check accepts it for a name from any source. Answer 434 (VERIFIED for Retail 12.1.5.70688, PTR 12.1.7.70668, Forever 1.60.1.70707 and Mists 5.5.4.70631): `C_PingSecure.ClearPendingPingInfo`, `GetTargetWorldPing`, `GetTargetWorldPingAndSend` and `SendPing`. The pinned documentation of these clients does not have the names; an older Blizzard documentation copy does. Forever 71427 was not examined: UNKNOWN.
- [x] The test fails when a documented gap is not in the allowlist. The failure output gives the line to add.
- [x] The test fails when an allowlisted name is no longer a gap (now implemented or no longer documented).
- [x] The test fails when the `not-yet: temporary Lua workaround` label does not agree with the runtime flag.
- [ ] The test fails when the reason `wowless 71427 only` does not agree with the source of the name. The bless command copies this text; a camera name with it stays `not-yet`.
- [x] `tools/api_surface_audit.py bless <profile> <test log>` applies a failure output to the allowlist. Only 3D camera/model gaps are `intentionally-unsupported` (see "Intentional Gaps" in `AGENTS.md`). SecureOnly and Glue-only gaps are `not-yet`; neither publication context is a reason to mark a gap permanent.
- [x] `tools/api_surface_audit.py rank <profile> [limit]` ranks the allowlisted names by call sites in the profile's cached Blizzard UI Lua.

## How it works

- [Namespace lookup and nil diagnostics](../wiki/systems/ui-widget-manager-state.md)
- [Missing C namespace members](c-namespace-nil-members.md)

## Implementation inventory

- `tests/api_surface_audit.rs`: the documentation sandbox, the runtime probe, temporary-workaround detection and the allowlist comparison.
- `tests/data/api_surface/retail-missing.txt`, `tests/data/api_surface/wowforever-missing.txt`: the committed gap lists.
- `tools/api_surface_audit.py`: the bless and rank commands.

## Tests asserting this spec

- `tests/api_surface_audit.rs`: `api_surface_audit::documented_api_surface_matches_allowlist` (Retail, `prefork_full_ui` target) and `api_surface_audit::forever_documented_api_surface_matches_allowlist` (Forever, `integration` target), `api_surface_audit::names_that_the_client_removes_from_the_public_environment_are_secure` (both).

## Known gaps (current cycle)

- [ ] Temporary workarounds that are registered from Rust (not Lua) cannot be attributed at runtime, so they count as implemented.
- [ ] Temporary-workaround detection matches the member name in the workaround source text. A same-named Lua definition for a different namespace can mark a name as a workaround.

## Out of scope

- PTR, Mists, Wrath, Era and Anniversary are not gated runtime profiles.
- Frame and widget methods (`ScriptObject` documentation) are covered by the [method surface baselines](method-surface-baselines.md).
