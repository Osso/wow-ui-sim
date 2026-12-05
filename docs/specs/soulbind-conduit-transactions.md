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

## How it works

The existing supplied Soulbind tree and catalog are independent from the staged transaction entries.

## Implementation inventory

- `src/c_api/c_soulbind_tree.rs`: supplied tree, conduit catalog and transactions.
- `src/lua_api/globals/admin.rs`: publishes `A_Admin.SetSoulbindView` where declared Soulbind functions are modeled.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `original_soulbind_socket_transactions_and_links` and `forever_soulbind_socket_transactions_and_links`, and `forever_original_soulbind_viewer_uses_supplied_state`.

## Known gaps (current cycle)

- [ ] Native timing, invalid IDs, transaction rejection and cursor lifecycle require native evidence.

## Out of scope

Server commit, branch selection, and 3D presentation.
