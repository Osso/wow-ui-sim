# Soulbind conduit transactions

The supplied Soulbind tree distinguishes installed conduits from staged socket changes. Applies to Retail, PTR and Forever; it does not simulate the server commit protocol.

## What it must do

- [ ] INFERRED: `GetNode`, `GetInstalledConduitID` and `GetConduitDisplayed` distinguish committed and staged sockets. A staged removal displays zero, without changing the installed ID.
- [ ] INFERRED: `IsNodePendingModify`, `ModifyNode`, and `UnmodifyNode` stage and cancel a matching socket change when the view permits edits. A change publishes `SOULBIND_PENDING_CONDUIT_CHANGED` with node ID and displayed conduit ID.
- [ ] INFERRED: `IsUnselectedConduitPendingInSoulbind` observes pending socket changes on unselected nodes and permits the original pickup animation.
- [ ] INFERRED: `FindNodeIDAppearingInstalled` finds the matching displayed conduit in the requested tree; zero if absent.
- [ ] INFERRED: `GetConduitRank`, `GetConduitSpellID`, and `GetConduitHyperlink` resolve the supplied catalog and requested rank.
- [ ] INFERRED: `GetConduitCollectionDataAtCursor` projects the supplied cursor conduit, or no result when absent.

VERIFIED: `Blizzard_APIDocumentationGenerated/SoulbindsDocumentation.lua` has all 12 declarations at lines 101, 196, 221, 236, 283, 298, 314, 329, 474, 489, 504, 526 on all three profiles. `Blizzard_Soulbinds/Blizzard_Soulbinds.toc` selects the original load-on-demand viewer and conduit templates. Its node, tree, conduit and utility sources consume these endpoints (Node.lua:299–306, 328–383, 432, 481; Tree.lua:155–173, 263; Conduit.lua:6–28; Util.lua:16–17). Native response and missing-ID boundaries remain UNKNOWN.

VERIFIED: Forever pin 70707 declares `CanActivateSoulbind` (21–35), `CanModifySoulbind` (37–44), `CloseUI` (71–73), `CommitPendingConduitsInSoulbind` (75–83), `GetConduitCollectionCount` (173–179), `GetSpecsAssignedToSoulbind` (359–372), `HasAnyPendingConduits` (404–411), and `HasPendingConduitsInSoulbind` (413–425). The original viewer bootstrap registers the Soulbind interaction and the selected viewer uses these queries and commands.

- [ ] INFERRED: In Forever, activate-button eligibility, editing, pending-dialog visibility and the commit button follow the supplied view. A commit changes only the selected tree's staged sockets; closing the original viewer clears the Soulbind interaction, not other interactions.
- [ ] INFERRED: The collection tutorial follows the supplied count; selection-button tooltips display the assigned specialization names.

VERIFIED: Retail and Forever generated `SoulbindsDocumentation.lua` declares the additional selection and lookup APIs at lines 11, 62, 85, 117, 133, 206, 252, 267, 443 and 516. The selected `Blizzard_Soulbinds.toc:5–15` loads the original viewer, tree and list templates. Viewer.lua:278–309 requests activation; Tree.lua:114–125 switches paths; Tree.lua:350–373 resolves the old virtual cursor ID; Tree.lua:416–455 stages an install; ConduitList.lua:94–127 and 221–272 colors and updates collection entries.

- [ ] INFERRED: `ActivateSoulbind` changes the active ID only if supplied eligibility permits it; it sends `SOULBIND_ACTIVATED` with that ID after mutation.
- [ ] INFERRED: `CanSwitchActiveSoulbindTreeBranch` returns the supplied eligibility. `SelectNode` applies the supplied tree's `selectionPaths` state changes for a selectable or permitted unselected node and sends the matching documented event. No native unlock or graph rules are invented.
- [ ] INFERRED: The actual-installed and pending-install/uninstall lookups return the matching node ID in the specified tree, or zero. An installed conduit that is being removed remains actually installed until commit. `GetConduitIDPendingInstall` returns the staged replacement, or zero; `IsConduitInstalledInSoulbind` checks committed sockets.
- [ ] `GetConduitCollection(conduitType)` gives the supplied conduits of the type and `GetConduitCollectionData(conduitID)` one of them, no value for an unknown ID. `IsConduitInstalled(nodeID)` is true for a socket with a committed conduit. The shipped character has no conduit. INFERRED: the list has the order of the IDs.
- [ ] INFERRED: `GetConduitCollectionDataByVirtualID` resolves the supplied conduit item ID (the original list passes it to `SetCursorVirtualItem`); absent IDs return no value. `GetConduitQuality` reads the supplied `qualityByRank` for the requested conduit and rank. Missing quality raises a scenario error; native missing-quality behavior is UNKNOWN.

UNKNOWN: Tree.lua:446 passes a node ID to the declared conduit-ID lookup, so its call proves reachability but not native argument semantics. Direct committed lookup tests are separate.

## How it works

The existing supplied Soulbind tree and catalog are independent from the staged transaction entries.

## Implementation inventory

- `src/c_api/c_soulbind_tree.rs`: supplied tree, conduit catalog and transactions.
- `src/lua_api/globals/admin.rs`: publishes `A_Admin.SetSoulbindView` where declared Soulbind functions are modeled.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `original_soulbind_socket_transactions_and_links` and `forever_soulbind_socket_transactions_and_links`, and `forever_original_soulbind_viewer_uses_supplied_state`, `original_soulbind_activation_and_branch_selection`, and `original_soulbind_collection_socket_lookup`.

## Known gaps (current cycle)

- [ ] Native timing, invalid IDs, transaction rejection and cursor lifecycle require native evidence.

## Out of scope

Native server commit, native branch graph rule discovery, and 3D presentation.
