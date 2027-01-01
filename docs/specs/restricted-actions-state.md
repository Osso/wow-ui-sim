# Addon restriction state

Retail, PTR, WowForever, Mists, Era and Anniversary expose `C_RestrictedActions` state queries backed by six independent simulator restriction states. The model is in `src/c_api/restricted_actions.rs`.

## What it must do

- [x] A new environment starts with types 0–5 inactive unless their persisted forced CVars are enabled. The getter returns the state and the predicate is true exactly when that state is Active (2). Startup event emission for persisted settings is native UNKNOWN.
- [x] Activation sets Activating (1), synchronously emits `ADDON_RESTRICTION_STATE_CHANGED(type, 1)`, then sets Active (2). The predicate for the changing type is false inside the event.
- [x] Deactivation sets Inactive (0) before synchronously emitting `ADDON_RESTRICTION_STATE_CHANGED(type, 0)`.
- [x] Combat follows `A_Admin.SetInCombat`; types 1–4 can be supplied with `A_Admin.SetAddOnRestrictionActive(type, active)`. The direct seam rejects Combat and Chat: Combat uses its input and Chat uses its context (WM61 S1).
- [x] Each supplied natural condition is ORed with its matching `addon*RestrictionsForced` CVar. Changing a forced CVar recomputes that type. WM61 S1 verifies the six names and local transition rule; server inputs remain unknown.
- [x] `A_Admin.SetRestrictionContext(status, counter, pvpState, mapClassification, mapFlags, chatClientFlag)` supplies encounter, PvP, map and Chat inputs. The natural Chat condition also uses `addonChatRestrictionsEnabled` (INFERRED, answer 648: on at start) and the active Encounter, ChallengeMode and PvPMatch states; Combat alone does not activate it. This is a supplied-state seam, not a server model.
- [ ] `A_Admin.SetInstanceInfo` and `A_Admin.SetInInstance` set the Map condition from the instance type ([identity secrecy](instanced-identity.md)).
- [x] Encounter and PvP lifecycle events and challenge-run start/clear drive their respective types. These drivers are best guesses, not verified native triggers.
- [x] Missing, nil, negative, out-of-range and nonnumeric type arguments fail. This validation is a best guess.
- [ ] Challenge-run completion deactivates the challenge restriction. This path is implemented but not separately tested here.

## Best-guess basis

**Best-guess, native UNKNOWN:** the initial inactive state, input validation and complete simulator drivers. WM61 S1 (`S1-restriction-triggers-wm61.md`, Retail 12.1.5.70688) verifies the local writer's activating and inactive event order, reentry rule and natural-or-forced decision; server effects and callback outcomes remain UNKNOWN. The generated Retail, PTR and WowForever `Blizzard_APIDocumentationGenerated/RestrictedActionsDocumentation.lua:5,29,45,55` declare the namespace and queries, and the three profiles pin byte-identical `RestrictedActionsConstantsDocumentation.lua:19-31` type values. WowForever consumers `Blizzard_GamepadSmartNavigation/SecureHelper.lua:14` and `SmartNavigation.lua:6` capture `IsAddOnRestrictionActive` and `Enum.AddOnRestrictionType.Combat`. The Mists, Era and Anniversary caches pin the same surface: `RestrictedActionsDocumentation.lua:5,11,28,43,53` (namespace, `CheckAllowProtectedFunctions`, `GetAddOnRestrictionState`, `InCombatLockdown`, `IsAddOnRestrictionActive`) and `RestrictedActionsConstantsDocumentation.lua:19,21,31` (`AddOnRestrictionType` with `NumValues = 6` and `Chat = 5`); no addon in those caches calls the queries. Wrath pins neither file. The 12.1.5 native evidence verifies that the getter reads a per-index byte and the predicate compares it with 2; WM61 S1 additionally identifies local writers and trigger conditions. The simulator uses the documented enum values as indices.

## How it works

- [Event system](../event-system.md)

## Implementation inventory

- `src/c_api/restricted_actions.rs`: state queries, transitions and supplied input.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: per-environment state storage.
- `src/lua_api/globals/admin.rs`: combat and supplied-state inputs.
- `crates/sim-social/src/c_api/challenge_run/inputs.rs`: challenge-run transitions.
- `src/lua_api/globals/state_backed_queries.rs`, `src/lua_api/env_events.rs`, `src/lua_api/loader_env.rs`: host lifecycle event inputs.

## Tests asserting this spec

- `tests/c_restricted_actions_probes.rs`: the protected-function check on every client but Wrath.
- `tests/restricted_actions_state.rs`: combat, supplied states, lifecycle inputs and invalid arguments.

## Known gaps (current cycle)

- [ ] Complete supplied inputs and validation details remain unknown; WM61 S1 establishes the local writer and its conditions.
- [ ] The documentation says the predicate is always false during event dispatch; behavior when a *different* restriction is already active is not established by these tests. The implementation compares the queried state to 2.
- [ ] Only the identity category follows its restriction type here (Map). The others are not wired.
- [ ] Protected-function permission enforcement remains outside this change.

## Out of scope

Secret-category mappings are outside this contract.

## Protected tooltip calls

- [ ] **VERIFIED (Retail and Forever declarations):** `RestrictedActionsDocumentation.lua:11–25` defines `CheckAllowProtectedFunctions(object, silent)`; `silent` defaults to false. The selected `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua:488–518` checks permission before it creates tooltip data through a secure delegate.
- [ ] **INFERRED:** On every client that has the namespace, the check uses the shared protected-frame combat policy. An insecure caller can populate a protected tooltip outside combat. In combat the check rejects that call before it changes tooltip data. A denied non-silent check reports `ADDON_ACTION_BLOCKED`; a silent check only returns false.
- [ ] **UNKNOWN:** Native object coverage beyond frames, exact denied-action text and event order. See `tests/workaround_consumer_models.rs` for the original tooltip consumer.
