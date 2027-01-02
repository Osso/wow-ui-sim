# Talents panel

The Blizzard talents UI loaded from `Interface/BlizzardUI/Blizzard_PlayerSpells/ClassTalents/` (and `PvPTalents/`). This spec describes the contract the simulator must meet, not the implementation. For implementation details see the wiki.

## What it must do

### Load + lifecycle

- [x] Talents panel loads without Lua errors when default Blizzard addons are enabled (`wow-sim --no-saved-vars lua-errors`)
- [x] Talents panel loads without Lua errors with `--no-addons` (Blizzard UI only)
- [ ] Opening the panel via `/run TogglePlayerSpells()` (or equivalent) does not raise a Lua error
- [ ] Closing the panel does not leak frames or leave dangling pool entries
- [x] With the actual addon/SavedVariables configuration at the user-accepted 1906-unit canvas, native GUI Escape closes specialization without opening GameMenu.

- [x] `CanPlayerUseTalentUI` and `CanPlayerUseTalentSpecUI` follow the level of the player and give a reason. Retail and PTR open both at level 10 with the text of `FEATURE_BECOMES_AVAILABLE_AT_LEVEL` below it (**VERIFIED** tuning rows on Retail 12.1.5.70688, clean room answer 656, Q11; **INFERRED** text and PTR). Mists opens the talents at 15 and the specialization at 10, with `LEVEL_TOO_LOW` below it (**INFERRED** from the table values). Without a player both are false. The level is **UNKNOWN** on the other clients, which always open. Test: `tests/admin_pvp_guild_api.rs`.
- [ ] The second condition of an Evoker (quest 65701 or aura 424143) is not modeled.

### Taint / security model

- [ ] `AcquirePipFrame` returns a frame whose taint state is acceptable to the caller's `SecureMap`
- [ ] `Pools.AddObject` does not reject the frame on store
- [ ] Pool release path does not raise "attempted to release a secret value into a pool"
- [ ] Blizzard UI code in `Interface/BlizzardUI/` is NOT taint-stamped by the loader
- [ ] `SecureTypes.SecureMap.SetValue` enforces `issecure()` on keys and values per WoW semantics

### C_ClassTalents API surface

- [ ] Retail, PTR and Forever have `C_ClassTalents`. Mists, Wrath, Era and Anniversary do not: it is nil there, as in their documentation. `C_Traits` stays.
- [x] `C_ClassTalents.GetActiveConfigID` returns the config of the player's class and specialization on Retail and PTR. The class can come from `--class`, before the add-ons load, or from a later change.
- [ ] Each specialization has one active config. Its number never changes when the player loads a loadout; the numbers are the simulator's own choice.
- [ ] `C_ClassTalents.GetConfigIDsBySpecID` returns the saved loadouts of a specialization, without the active config; without an argument it uses the player's specialization. No specialization has a saved loadout at the start, and the window then shows "Default Loadout".
- [ ] `C_ClassTalents.GetLastSelectedSavedConfigID` returns one `nil` until the window stores a selection. A delete of the loadout does not clear it (494).
- [x] Spent points stay in the config of their specialization after a change of class or specialization.
- [x] A config number that does not exist shows no talents of the present specialization.
- [x] Class trees, specialization sets and hero tree currencies come from the client tables (`tools/gen_class_talent_trees.py`).
- [ ] The points of a class tree come from the level of the character of the config (`TraitCurrencySource`): at level 90 these are 34 class, 34 specialization and 13 hero points. `GetTreeCurrencyInfo`, the purchase check and both `HasUnspent…` queries use this one number.
- [x] One met "sufficient" Visible condition of a node or of its groups is enough, otherwise all its other Visible conditions must be met (468 Q1). So each specialization shows its two hero trees. Some Monk, Demon Hunter and Evoker specializations also show nodes of a tree that they cannot select. No class tree has a Visible condition on an entry.
- [x] `C_ClassTalents.GetHeroTalentSpecsForClassSpec` returns the hero trees in the order of the entries of the selection node, and the level of its Visible condition (468 Q3). The table has 71 for all 40 specializations. Without a selection node it returns nothing.
- [x] `C_Traits.GetTreeInfo` returns only `ID`, `gates`, `hideSingleRankNumbers`, `rootNodeID` and, on PTR and Forever, `cannotRefund` (469 Q2). On Retail and PTR 11 generic trees also have `titleText` and 9 have `uiTextureKit`; an unknown tree gives no value. The stock wrapper adds zoom 1 / 1, so the mouse wheel does not change the size of class talents. `cannotRefund` hides the reset button of all Forever class trees.
- [x] On Forever each class opens its talents at zoom 1. Three nodes stay outside the window, as their positions in the client table say: Hunter 104982 (102800, 5740) and 105003 (6820, 39300), Priest 105865 (9280, 21300).
- [ ] Talent flag queries used by the UI return without error (covered by `tests/class_talents_flags.rs`)
- [ ] Spec change via admin API updates the active config (covered by `tests/admin_spec_talent_api.rs`)
- [ ] Retail Apply commits the active working ranks and refreshes the original tree without leaving staged changes. The same combat commit is callable through `C_Traits.CommitConfig(activeConfigID)`; profession IDs keep their own commit path.
- [x] Saving a named Retail loadout publishes a distinct row with that name in the original dropdown for the current specialization. The simulated reply is delivered on the next UI tick; the original creation listener selects the row. `ClassTalentsDocumentation.lua:238–249,287–300` and `SharedTraitsDocumentation.lua:781–791,940–951` declare the query, request and event payload. Taking the working rank snapshot at request time is INFERRED (R88h154).
- [x] An open talent window follows a specialization change on Retail and PTR: by `A_Admin.SetSpec` and at the end of the `C_SpecializationInfo.SetSpecialization` activation cast. Each change sends once, in this order: `PLAYER_SPECIALIZATION_CHANGED` and `ACTIVE_PLAYER_SPECIALIZATION_CHANGED` (VERIFIED, 473), then `ACTIVE_COMBAT_CONFIG_CHANGED` with the new config (position INFERRED). `GetActiveConfigID` returns the new config in all three (INFERRED).
- [ ] `C_ClassTalents.LoadConfig` copies a loadout into the active config (473, 494). It returns `Error` for the active config, an unknown number, a loadout of another specialization, or when talents cannot change; staged ranks stay and no event is sent. Otherwise it first drops staged ranks (`TRAIT_NODE_CHANGED` for each node, `TRAIT_SUB_TREE_CHANGED`, `TRAIT_TREE_CURRENCY_INFO_UPDATED`), then sends `TRAIT_TREE_CHANGED` once. Results: `NoChangesNecessary`, `LoadInProgress` with `autoApply`, `Ready` without it (the ranks stay staged). The second value is `nil`, the third a table of the nodes with a higher rank. It sends no `ACTIVE_COMBAT_CONFIG_CHANGED`.
- [ ] The undo button (`C_Traits.RollbackConfig` with the active config) drops the staged ranks with the same rollback events as `LoadConfig` and returns true; without staged ranks, for an unknown number and for a saved loadout it returns false. Combat does not matter (497).
- [ ] `C_ClassTalents.SaveConfig` stores the ranks of the active config, with the staged ranks, in a saved loadout (497). The call returns true and sends no event; the active config keeps its staged ranks. At the next UI tick the loadout has the ranks and `TRAIT_NODE_CHANGED` for each changed node, `TRAIT_TREE_CURRENCY_INFO_UPDATED` and `TRAIT_CONFIG_UPDATED` with the loadout follow; PTR and Forever then send `PLAYER_TALENT_UPDATE`. It returns false without a rank difference and for an unknown number. The name, the shared action bar setting and the stored selection stay.
- [ ] `SaveConfig` also returns false for the active config and for a loadout of another specialization (simulator policy: the answer of the server is UNKNOWN), and before the reply to an earlier request (INFERRED from the rate limit).
- [ ] After `LoadInProgress`, `TRAIT_CONFIG_UPDATED` with the active config follows at the next UI tick. The stock window then ends its commit and selects the loadout. Until then another load returns `Error` (INFERRED).
- [ ] On Forever a load keeps the ranks of the legacy trees. A class change goes back to the first talent group and its own config.
- [x] An open talent window follows `A_Admin.SetPlayerClass` on Retail, PTR and Forever: `ACTIVE_COMBAT_CONFIG_CHANGED` with the new config, once, and not when the config stays the same. Simulator policy: the game has no class change.
- INFERRED: accepted local commits update stored ranks before `TRAIT_CONFIG_UPDATED`. Retail `Blizzard_APIDocumentationGenerated/ClassTalentsDocumentation.lua:43–55` and `SharedTraitsDocumentation.lua:92–104` declare the arguments and result, not settlement timing.

### Rendering

- [ ] All three talent trees (Class / Spec / Hero) render when the panel is opened on a class+spec that has them populated
- [ ] Talent node icons resolve via the texture atlas (no missing-texture placeholder for known nodes)
- [ ] Tier track templates render their pip frames at the correct anchor positions
- [ ] An edge runs from the prerequisite talent to the talent that it unlocks; an arrowhead stands at the unlocked talent. `C_Traits.GetNodeInfo(...).visibleEdges` holds `TraitOutEdgeInfo` rows (`SharedTraitsDocumentation.lua:1033`): the edges that start at the node, with the unlocked node in `targetNode`. A node that unlocks nothing has no row.
- [x] `isActive` (clean room answer 451): an edge of type 2 or 3 is active when its start node has all its ranks, or one rank with node flag 16; type 4 needs one rank; types 0, 1 and 5 are never active.
- [ ] A target node that is not visible has no row. A node that is not visible itself has an empty `visibleEdges` and `meetsEdgeRequirements` false. INFERRED: native leaves both fields unfilled, and the API documentation lists them as not nilable.
- [x] `meetsEdgeRequirements` uses the same active rule on the incoming edges: all type 3 active, no type 4 active, and one active type 2 when type 2 exists.
- [x] The rows are in ascending `TraitEdge` ID order, not sorted by target (clean room answer 451, part 4; INFERRED). The place of hotfix rows is UNKNOWN.

### Rank limits (clean room answer 464)

- [ ] `totalMaxRanks` is the maximum of the chosen entry of a choice node, or 1 without a choice; the sum of all entries of a tiered node; the maximum of the first entry of a single node.
- [ ] `maxRanks` is the highest value of the node's met `RanksAllowed` conditions when it is above 0 and below `totalMaxRanks`, else `totalMaxRanks` (clean room answer 466). It limits every purchase.
- [ ] A condition is met when each field of its row is met: quest, achievement, specialization set, level, spent currency. On PTR flag 2 is always met. `GetConditionInfo` uses the same test.
- Known gap: our rows hold no conditions of entries.
- [ ] A node without a choice gets the sum of its met `Granted` conditions as ranks, without a purchase and without currency (clean room answer 466). Only the first field that a row has counts, in the order quest, achievement, specialization set, level. A node of type `Single` gets them only while it is visible and available; the same row on the node and its group counts twice (467). This is the rule of the client; that the server uses the same rule is INFERRED.
- [ ] Granted ranks count for `activeRank`, `currentRank`, `activeEntry`, `entryIDsWithCommittedRanks`, edges and the rank limit. They do not count for `ranksPurchased`, spent currency and gates.
- [ ] A node is visible when the pool of its `Visible` conditions is met (clean room answers 467 and 468), with the same test for all fields. The node that selects the hero tree is hidden below level 71. An inspected unit and a viewed loadout use their own level. INFERRED: below that level `GetActiveHeroTalentSpec` gives no tree.
- [ ] `isAvailable` is the pool of the `Available` conditions of the node and its groups (clean room answer 467): one met condition with flag 4 is enough, else all others must be met. A node that is not available or not visible, or has node flag 2, takes no purchase. So the tiers of a class tree open with 8 and 20 points in their node group.
- [ ] An edit of ranks or a choice sends its events inside the call (506): `TRAIT_NODE_CHANGED` for each changed node and the nodes at both ends of its edges, `TRAIT_TREE_CURRENCY_INFO_UPDATED`, then `TRAIT_NODE_CHANGED` for each node with a condition on spent points that became met or unmet. After a change of the hero tree, `TRAIT_SUB_TREE_CHANGED` and a `TRAIT_NODE_CHANGED_PARTIAL` with only `subTreeActive` for each member follow, first for the new tree, then for the old one. Nodes that can no longer be paid get no event.
- [ ] `ResetTree`, `ResetTreeByCurrency` and a rollback with staged changes send `TRAIT_NODE_CHANGED` for each node of the tree, `TRAIT_SUB_TREE_CHANGED` for each hero tree, then `TRAIT_TREE_CURRENCY_INFO_UPDATED` once (506). A rollback without staged changes sends nothing.
- [ ] A spent test counts the purchased ranks of the asked config in the scope of the row (clean room answer 468). The amount 0 is met only without points there. A row with a currency counts the price of the purchases in the group of the row (502 G5). Prices other than 1 come from the client tables of Retail and PTR.
- [ ] `GetConditionInfo` gives `isGate`, `isAlwaysMet` and `isSufficient` from the flags 1, 2 and 4 of the row; flag 2 also makes `isMet` true. `spentAmountRequired` is the amount that is still missing, 0 when it is reached, and `nil` for a stored 0 or with flag 2. `ranksGranted` is `nil` for 0 (502 G4, G6).
- [ ] `GetTreeInfo` lists in `gates` each condition with flag 1 of the groups of the visible nodes, with its first node: the higher one when the heights differ by 20 or more, otherwise the left one, then the lower ID. A gate stays after it is met. An unknown config hides no node (502 G1 to G3).
- [ ] `GetNodeCost`, the currency totals, the staged costs and the purchase test use the same price. Only trees 1084, 1086, 1087, 1141, 1161 and 1162 have prices other than 1; no config of them exists here, so their budget is not modeled.
- Known gaps: the price 500 of trees 1084, 1086 and 1087 has a curve over the ranks (83710) that is not read. A node has a cost only when its price is not 1, a condition counts its currency, or it is in a hero tree; three nodes of tree 672 cost 1 of currency 2563 and show none.
- [ ] `canRefundRank` is true for each class and specialization talent, also without a rank. A hero talent needs a purchased rank.
- [ ] INFERRED: `C_Traits.CanRefundRank(configID, nodeID)` (Retail, PTR, Forever and Mists) gives this value, false for a config that is not active.
- [ ] INFERRED: `C_Traits.GetConfigsByType(type)` (Retail, PTR, Forever and Mists) gives for `Combat` the active config and then the loadouts of the current specialization, for `Profession` the supplied profession configs, for `Generic` the skyriding and the delve companion config and on Forever the legacy tree configs, and an empty list for `Invalid`.
- Known gaps: 5958 `Granted` rows need spent currency and grant nothing yet. 4773 are in profession trees, 1185 in trees of UNKNOWN type, none in a class tree. A granted rank gives no spell in the spellbook.
- [ ] `entryIDsWithCommittedRanks` lists each entry that has a rank, in the order of the node. Known gap: entries with staged ranks are not left out.
- [ ] `PurchaseRank`, `CanPurchaseRank`, `SetSelection`, `TryPurchaseAllRanks`, `TryPurchaseToNode` and the starter build use one limit function: the node has a free rank, and the entry is the chosen one of a choice node, or the next one that is not full. `PurchaseRank` on a choice node without a choice returns false and spends nothing.
- [ ] `SetSelection` on a node without ranks buys one rank with the checks of `PurchaseRank`. On a node with N ranks another entry gets N ranks without the currency check; the chosen entry returns false; no entry refunds the node and returns true.
- UNKNOWN: whether native restores the old entry when one of the N purchases fails. Here the node keeps the ranks that were bought, and the old entry stays refunded.
- UNKNOWN: `SetSelection` without an entry on a hero talent choice. Here it clears the choice.
- [ ] `RefundRank` (clean room answer 467) takes one rank. For a class or specialization talent it also takes all ranks of the talents that lose a needed edge or tier, the lowest one first, and returns true, also without a rank. For any other node it returns false and changes nothing when a purchased talent needs the rank, when there is no rank, or with node flag 2.
- [ ] `RefundAllRanks` uses the second rule for each node, rank by rank until the first refusal. Without a rank it returns true.
- Known gaps: the refunded dependents are not remembered (`clearEdges`, `cascadeRepurchaseEntryID`; the stock UI has this turned off); trees that refund only staged ranks are not modeled; a start node with flag 16 keeps its dependents while one rank stays, but the client takes them (our data has no such node).
- [ ] `TryPurchaseAllRanks` first takes the first entry of a choice node with more than one entry. It returns true also when it buys nothing, and false for a config that is not active, a missing node or a hero talent choice.
- [ ] INFERRED: `PurchaseAllRanks(configID, nodeID, ignoreCost)` does the same; with `ignoreCost` it leaves out the currency check only. Native behavior is UNKNOWN (512).

### Config records (clean room answer 514)

- [ ] `C_Traits.GetConfigInfo` returns a table with exactly `ID`, `type`, `name`, `treeIDs` and `usesSharedActionBars`. A Generic config (skyriding tree 672, delve companion) has type 3 and false. Its stored name is UNKNOWN; the simulator gives an empty string.
- [ ] An unknown config and -2 give no value (INFERRED). The view config -3 is a Combat record with the tree of its specialization, but only after `InitializeViewLoadout`.
- [ ] `GetConfigIDByTreeID` and `GetConfigIDBySystemID` find only Generic configs; without one they return no value (INFERRED). So a class tree has no result, and system 1 gives the skyriding config; Forever has neither that tree nor its config.
- [ ] `GetSystemIDByTreeID` uses the `TraitTree` export of the client: Retail 12.1.5.70688, PTR 12.1.7.70668, Forever 1.60.1.70707.
- [ ] `GenericTraitFrame:SetTreeID(672)` shows a button for each visible node of the tree.
- Known gap: only tree 672 (not on Forever), the delve companion and the three Forever legacy trees have a Generic config.
- [ ] Each Retail and PTR specialization has one starter build: the rows of `TraitTreeLoadout` for the tree of its class, 68 purchases in order, without a hero talent. Forever has no rows.
- [ ] A new active config gets the starter build for the points of the player's level, committed, with the starter build flag, so the window shows "Starter Build". This is the simulator's own choice: no automatic activation was found in the client, and the data of a real login is UNKNOWN (690-3). While a config has the flag and no open edits, its build follows the level. A saved loadout stays empty. `A_Admin.ResetTalents` removes the bought ranks, commits, and switches the flag off.
- [ ] `SetStarterBuildActive` returns 1 for the present value, 2 for the other one and 0 without an active config (VERIFIED, 690-3). Both drop open edits. INFERRED: with `true` the server fills in the build; `TRAIT_CONFIG_UPDATED` follows at the next tick, or `STARTER_BUILD_ACTIVATION_FAILED` when the talents cannot change now.
- [ ] `GetNextStarterBuildPurchase` returns the node and entry of the first row that the ranks do not have and that can be bought now, else nil, nil (VERIFIED, 690-2). It needs the flag. A row without a choice has entry 0. INFERRED: the committed build takes the first entry there.

## How it works

- [Retail audit-9 producer boundaries](../wiki/investigations/retail-visible-ui-audit9.md)

- → `docs/wiki/systems/` — system pages (talent panel page TBD)
- → `docs/layout-system.md` — anchor resolution used by tier track templates
- → `docs/lua-api.md` — `C_ClassTalents` namespace status

## Implementation inventory

- `src/lua_api/talent_state.rs` — Rust-side talent config state
- `src/lua_api/globals/missing_surface/traits.rs` — surface gap tracking incl. talent APIs
- `crates/sim-base/src/lua_api/globals/missing_surface/traits/ranks.rs` — rank limits of a node
- `src/lua_api/globals/missing_surface/traits/conditions.rs` — the test of a condition
- `crates/sim-combat/src/lua_api/globals/missing_surface/traits/purchase.rs` — purchase, refund and choice changes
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
- [ ] Hero talents subtree not yet rendered
- [ ] PvP talent variants untested in CI
- [ ] Taint model bug: `Pools.AddObject` rejects talent frames as tainted (see PLAN.md root cause analysis)

## Evidence

- `/tmp/pi-gui-accepted-panels.json` — current real addon/SavedVariables GUI proof at the accepted 1906-unit canvas: native Escape closes specialization without showing GameMenu; SpellBook has 43 visible rows and 41 valid spells.
- `/tmp/pi-gui-escape-fit-hook.json` — narrow-canvas fit failure; observes BlizzMove and EnhanceQoLMover fit callbacks without assigning sole cause.

## Out of scope

- Item-grants-talent tooltip integration (separate spec, item tooltips)
- Talent loadout sharing / import-export strings (deferred)
