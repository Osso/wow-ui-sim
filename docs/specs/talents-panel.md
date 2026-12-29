# Talents panel

The Blizzard talents UI loaded from `Interface/BlizzardUI/Blizzard_PlayerSpells/ClassTalents/` (and `PvPTalents/`). This spec describes the contract the simulator must meet, not the implementation. For implementation details see the wiki.

## What it must do

### Load + lifecycle

- [ ] Talents panel loads without Lua errors when default Blizzard addons are enabled (`wow-sim --no-saved-vars lua-errors`)
- [ ] Talents panel loads without Lua errors with `--no-addons` (Blizzard UI only)
- [ ] Opening the panel via `/run TogglePlayerSpells()` (or equivalent) does not raise a Lua error
- [ ] Closing the panel does not leak frames or leave dangling pool entries
- [x] With the actual addon/SavedVariables configuration at the user-accepted 1906-unit canvas, native GUI Escape closes specialization without opening GameMenu.

### Taint / security model

- [ ] `AcquirePipFrame` returns a frame whose taint state is acceptable to the caller's `SecureMap`
- [ ] `Pools.AddObject` does not reject the frame on store
- [ ] Pool release path does not raise "attempted to release a secret value into a pool"
- [ ] Blizzard UI code in `Interface/BlizzardUI/` is NOT taint-stamped by the loader
- [ ] `SecureTypes.SecureMap.SetValue` enforces `issecure()` on keys and values per WoW semantics

### C_ClassTalents API surface

- [ ] `C_ClassTalents.GetActiveConfigID` returns the config of the player's class and specialization on Retail and PTR. The class can come from `--class`, before the add-ons load, or from a later change.
- [ ] Each specialization has one active config. Its number never changes when the player loads a loadout; the numbers are the simulator's own choice.
- [ ] `C_ClassTalents.GetConfigIDsBySpecID` returns the saved loadouts of a specialization, without the active config; without an argument it uses the player's specialization. The Paladin has two named loadouts for each specialization on all clients except Forever. Other specializations have none, and the window shows "Default Loadout".
- [ ] `C_ClassTalents.GetLastSelectedSavedConfigID` returns one `nil` until the window stores a selection. A delete of the loadout does not clear it (494).
- [ ] Spent points stay in the config of their specialization after a change of class or specialization.
- [ ] A config number that does not exist shows no talents of the present specialization.
- [ ] Class trees, specialization sets and hero tree currencies come from the client tables (`tools/gen_class_talent_trees.py`).
- [ ] One met "sufficient" Visible condition of a node or of its groups is enough, otherwise all its other Visible conditions must be met (468 Q1). So each specialization shows its two hero trees. Some Monk, Demon Hunter and Evoker specializations also show nodes of a tree that they cannot select. No class tree has a Visible condition on an entry.
- [ ] `C_ClassTalents.GetHeroTalentSpecsForClassSpec` returns the hero trees in the order of the entries of the selection node, and the level of its Visible condition (468 Q3). The table has 71 for all 40 specializations. Without a selection node it returns nothing.
- [ ] `C_Traits.GetTreeInfo` returns only `ID`, `gates`, `hideSingleRankNumbers`, `rootNodeID` and, on PTR and Forever, `cannotRefund` (469 Q2); an unknown tree gives no value. The stock wrapper adds zoom 1 / 1, so the mouse wheel does not change the size of class talents. `cannotRefund` hides the reset button of all Forever class trees.
- [ ] On Forever each class opens its talents at zoom 1. Three nodes stay outside the window, as their positions in the client table say: Hunter 104982 (102800, 5740) and 105003 (6820, 39300), Priest 105865 (9280, 21300).
- [ ] Talent flag queries used by the UI return without error (covered by `tests/class_talents_flags.rs`)
- [ ] Spec change via admin API updates the active config (covered by `tests/admin_spec_talent_api.rs`)
- [ ] Retail Apply commits the active working ranks and refreshes the original tree without leaving staged changes. The same combat commit is callable through `C_Traits.CommitConfig(activeConfigID)`; profession IDs keep their own commit path.
- [x] Saving a named Retail loadout publishes a distinct row with that name in the original dropdown for the current specialization. The simulated reply is delivered on the next UI tick; the original creation listener selects the row. `ClassTalentsDocumentation.lua:238–249,287–300` and `SharedTraitsDocumentation.lua:781–791,940–951` declare the query, request and event payload. Taking the working rank snapshot at request time is INFERRED (R88h154).
- [ ] An open talent window follows a specialization change on Retail and PTR: by `A_Admin.SetSpec` and at the end of the `C_SpecializationInfo.SetSpecialization` activation cast. Each change sends once, in this order: `PLAYER_SPECIALIZATION_CHANGED` and `ACTIVE_PLAYER_SPECIALIZATION_CHANGED` (VERIFIED, 473), then `ACTIVE_COMBAT_CONFIG_CHANGED` with the new config (position INFERRED). `GetActiveConfigID` returns the new config in all three (INFERRED).
- [ ] `C_ClassTalents.LoadConfig` copies a loadout into the active config (473, 494). It returns `Error` for the active config, an unknown number, a loadout of another specialization, or when talents cannot change; staged ranks stay and no event is sent. Otherwise it first drops staged ranks (`TRAIT_NODE_CHANGED` for each node, `TRAIT_SUB_TREE_CHANGED`, `TRAIT_TREE_CURRENCY_INFO_UPDATED`), then sends `TRAIT_TREE_CHANGED` once. Results: `NoChangesNecessary`, `LoadInProgress` with `autoApply`, `Ready` without it (the ranks stay staged). The second value is `nil`, the third a table of the nodes with a higher rank. It sends no `ACTIVE_COMBAT_CONFIG_CHANGED`.
- [ ] The undo button (`C_Traits.RollbackConfig` with the active config) drops the staged ranks with the same rollback events as `LoadConfig` and returns true; without staged ranks, for an unknown number and for a saved loadout it returns false. Combat does not matter (497).
- [ ] `C_ClassTalents.SaveConfig` stores the ranks of the active config, with the staged ranks, in a saved loadout (497). The call returns true and sends no event; the active config keeps its staged ranks. At the next UI tick the loadout has the ranks and `TRAIT_NODE_CHANGED` for each changed node, `TRAIT_TREE_CURRENCY_INFO_UPDATED` and `TRAIT_CONFIG_UPDATED` with the loadout follow; PTR and Forever then send `PLAYER_TALENT_UPDATE`. It returns false without a rank difference and for an unknown number. The name, the shared action bar setting and the stored selection stay.
- [ ] `SaveConfig` also returns false for the active config and for a loadout of another specialization (simulator policy: the answer of the server is UNKNOWN), and before the reply to an earlier request (INFERRED from the rate limit).
- [ ] After `LoadInProgress`, `TRAIT_CONFIG_UPDATED` with the active config follows at the next UI tick. The stock window then ends its commit and selects the loadout. Until then another load returns `Error` (INFERRED).
- [ ] On Forever a load keeps the ranks of the legacy trees. A class change goes back to the first talent group and its own config.
- [ ] An open talent window follows `A_Admin.SetPlayerClass` on Retail, PTR and Forever: `ACTIVE_COMBAT_CONFIG_CHANGED` with the new config, once, and not when the config stays the same. Simulator policy: the game has no class change.
- INFERRED: accepted local commits update stored ranks before `TRAIT_CONFIG_UPDATED`. Retail `Blizzard_APIDocumentationGenerated/ClassTalentsDocumentation.lua:43–55` and `SharedTraitsDocumentation.lua:92–104` declare the arguments and result, not settlement timing.

### Rendering

- [ ] All three talent trees (Class / Spec / Hero) render when the panel is opened on a class+spec that has them populated
- [ ] Talent node icons resolve via the texture atlas (no missing-texture placeholder for known nodes)
- [ ] Tier track templates render their pip frames at the correct anchor positions

## How it works

- [Retail audit-9 producer boundaries](../wiki/investigations/retail-visible-ui-audit9.md)

- → `docs/wiki/systems/` — system pages (talent panel page TBD)
- → `docs/layout-system.md` — anchor resolution used by tier track templates
- → `docs/lua-api.md` — `C_ClassTalents` namespace status

## Implementation inventory

- `src/lua_api/talent_state.rs` — Rust-side talent config state
- `src/lua_api/globals/missing_surface/traits.rs` — surface gap tracking incl. talent APIs
- `Interface/BlizzardUI/Blizzard_PlayerSpells/ClassTalents/` — Blizzard Lua (read-only, vendored)
- `Interface/BlizzardUI/Blizzard_PlayerSpells/PvPTalents/` — PvP variant (read-only, vendored)

## Tests asserting this spec

- `tests/retail_visible_ui_9.rs::original_talent_apply_commits_two_visible_rank_changes` and `original_talent_loadout_dialog_adds_two_named_dropdown_rows`
- `tests/class_talents_flags.rs`
- `tests/class_talents_config.rs`
- `tests/forever_class_talent_commit.rs`
- `tests/admin_spec_talent_api.rs`
- `tests/pool_api.rs` — covers the SecureMap/Pools contract this panel depends on

## Known gaps (current cycle)

- [ ] At the narrower 1266-unit canvas, PlayerSpells exceeds the 1186-unit center-panel capacity. Blizzard clears its center slot, so Escape opens GameMenu; this configuration remains unsupported.
- [ ] Points spent in a node group are not counted for Visible conditions. Only tree 781 has such a group with a node.
- [ ] The level of a Visible condition is not tested: a hero selection node (level 71) is visible below level 71.
- [ ] Hero talents subtree not yet rendered
- [ ] PvP talent variants untested in CI
- [ ] Taint model bug: `Pools.AddObject` rejects talent frames as tainted (see PLAN.md root cause analysis)

## Evidence

- `/tmp/pi-gui-accepted-panels.json` — current real addon/SavedVariables GUI proof at the accepted 1906-unit canvas: native Escape closes specialization without showing GameMenu; SpellBook has 43 visible rows and 41 valid spells.
- `/tmp/pi-gui-escape-fit-hook.json` — narrow-canvas fit failure; observes BlizzMove and EnhanceQoLMover fit callbacks without assigning sole cause.

## Out of scope

- Item-grants-talent tooltip integration (separate spec, item tooltips)
- Talent loadout sharing / import-export strings (deferred)
