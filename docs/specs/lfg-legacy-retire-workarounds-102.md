# LFG legacy workarounds retirement (lane 102)

Retires `src/lua_api/workarounds/temporary/lfg_legacy_defaults.rs` by deleting
its synthetic defaults and using the modeled state already owned by the
simulator, or by selecting the modeled provider only on profiles whose pinned
Blizzard UI has a declaration or consumer.

Evidence labels: **VERIFIED** (direct checked bytes or run output),
**INFERRED** (follows from verified facts), **UNKNOWN** (not established).

## Profile consumer matrix (VERIFIED)

Scanned the pinned profile caches under
`~/.cache/wow-ui-sim/blizzard-ui/<profile>/AddOns` (and `wrath/FrameXML` plus
Wrath's selected FrameXML files) for each retired symbol, and checked the
profile TOCs/load filters that select the files.

| Symbol | Selected original consumers / declarations | Registered on |
|---|---|---|
| `GetPartyLFGID` | Retail, PTR, Forever, Mists, Era, Anniversary (`PartyUtil.lua`, `LFGFrame.lua`, `LFGUtilShared.lua`, `QueueStatusFrame.lua`, plus classic `UIParent.lua`/`WatchFrame.lua`). No Wrath hit in selected FrameXML. | Retail, PTR, Forever, Mists, Era, Anniversary |
| `GetLFGCategoryForID` | Same non-Wrath consumer set. No Wrath hit. | Retail, PTR, Forever, Mists, Era, Anniversary |
| `C_LFGInfo.GetAllEntriesForCategory` | `LFGInfoDocumentation.lua` declares it on Retail, PTR, Mists, Era, Anniversary, Forever; `QueueStatusFrame.lua` calls it on Retail, PTR, Forever, Mists, Era, Anniversary. No Wrath consumer/declaration. | non-Wrath |
| `C_LFGInfo.GetLFDLockStates` | `LFGInfoDocumentation.lua` on same profiles; `LFGFrame.lua` consumer; no Wrath hit. | non-Wrath |
| `C_LFGInfo.HideNameFromUI` | `LFGInfoDocumentation.lua` / queue-row consumer on non-Wrath profiles; no Wrath hit. | non-Wrath |
| `C_LFGInfo.GetDungeonInfo` | `LFGInfoDocumentation.lua` on Retail, PTR, Mists, Era, Anniversary, Forever; Mists/Era/Anniversary `LevelUpDisplay.lua` calls it. No Wrath hit. | non-Wrath |
| `C_LFGInfo.CanPlayerUseLFR` | `LFGInfoDocumentation.lua` on Retail, PTR, Mists, Era, Anniversary, Forever; `PVEFrame.lua` consumer on Retail/PTR/Mists; no Wrath hit. | non-Wrath |
| `GetLFGRoleUpdate` | Selected consumers on all seven profiles: Retail/PTR/Forever/Mists/Era/Anniversary GroupFinder/QueueStatus/UI files; Wrath `FrameXML/LFDFrame.lua` and `FrameXML/UIParent.lua`. | all profiles |
| `GetLFGReadyCheckUpdate` | Retail, PTR, Forever, Mists, Era, Anniversary `QueueStatusFrame.lua` / `LFGReadyCheck.lua`; no Wrath hit. | non-Wrath |
| `GetLFGDeserterExpiration` | Retail, PTR, Mists GroupFinder `LFGFrame.lua`/`LFDFrame.lua`/`RaidFinder.lua`; Wrath `FrameXML/LFDFrame.lua`. Forever's calls are only in `Blizzard_GroupFinder.toc`, which line 10 excludes for camelot (not loaded on Forever). Era/Anniversary cache files with calls are in the unselected `Blizzard_GroupFinder_Classic.toc`; their active vanilla TOC selects only `PVPHelper`/`LFGEye`/`LFGFrame_Minimap`. | Retail, PTR, Mists, Wrath |
| `GetLFGRoleShortageRewards` | Retail, PTR, Mists GroupFinder `LFDFrame.lua`/`RaidFinder.lua`/`LFGFrame.lua`. Forever's same files are excluded with GroupFinder; Era/Anniversary GroupFinder TOC does not select the LFD files; no Wrath hit. | Retail, PTR, Mists |
| `GetLFDRoleRestrictions` | Retail, PTR, Mists GroupFinder `LFDFrame.lua`/`RaidFinder.lua`. Forever's GroupFinder is excluded; no Wrath hit. | Retail, PTR, Mists |
| `GetIconForRole` / `GetIconForRoleEnum` | Shipped `Blizzard_SharedXMLBase/TextureUtil.lua` defines both on Retail, PTR, Mists, Era, Anniversary, Forever (`GetIconForRoleEnum` also called by `FrameXML/Mainline/RolePoll.lua`). No Wrath definition or consumer. | deleted Lua fallback; shipped Lua owns non-Wrath. |
| `GetLFGProposal`, `GetLFGProposalEncounter`, `GetLFGInfoServer`, `GetLFGQueuedList` | Modeled providers were already registered on all profiles before this lane; selected consumers exist on Retail, PTR, Forever, Mists, Era, Anniversary, and Wrath (`FrameXML/LFDFrame.lua`, `LFGFrame.lua`, `LFRFrame.lua`, `UIParent.lua`). | existing models (all profiles) |
| `C_LFGInfo.CanPlayerUseGroupFinder` | Existing modeled provider; declared by `LFGInfoDocumentation.lua` on non-Wrath and consumed by PVEFrame/micro-menu/UI. | existing model (unchanged) |

## Retired defaults

### 1. `LFGListFrame` / `SearchPanel` / `SearchBox` creation — VERIFIED
Removed `LFG_LIST_FRAME_DEFAULTS_LUA`. `LFGListFrame` remains the built-in hidden
stub in `src/lua_api/builtin_frames.rs::HIDDEN_STUB_FRAMES` (not created by the
workaround) on non-Forever profiles; children are now absent unless a selected
Blizzard XML defines them. `tests/global_frames.rs` asserts the stub exists and
the synthetic `SearchPanel`/`SearchBox` are absent in a bare environment.
Forever already skipped the workaround and has no GroupFinder load.

### 2. `GetPartyLFGID` / `GetLFGCategoryForID` fallbacks — VERIFIED
Deleted the `return 0` Lua fallbacks. Registered model readers in
`src/c_api/c_lfg_info.rs::register_party_identity_globals` on all non-Wrath
profiles. They read `SimState.is_party_lfg`, `party_lfg_slot`, and
`lfg_queue_entries` (`unique_queue_category`); unsupplied state returns 0.
Covered by `tests/lfg_legacy_defaults_retirement.rs::party_identity_and_queue_queries_follow_supplied_state`
and `queue_catalog_and_lock_queries_follow_supplied_rows`.

### 3. `GetIconForRole` / `GetIconForRoleEnum` fallbacks — VERIFIED
Deleted the copied role atlases and enum conversion. Non-Wrath shipped
`Blizzard_SharedXMLBase/TextureUtil.lua` owns both functions; Wrath has no
selected consumer, so no replacement Lua is registered. The existing
`tests/startup_api_events.rs` assertion now loads `Blizzard_SharedXMLBase`
through the addon closure and checks only shipped behavior; the bare env
asserts no synthetic helper exists.

### 4. `GetLFGRoleShortageRewards` fallback — VERIFIED
Deleted the `false,false,false,false,0,0,0` fallback. The modeled
`lfd_role_shortage` module now registers on Retail, PTR, and Mists (runtime
`ACTIVE` gate) and its `SetLfgRoleShortage` admin is available on those
profiles. State is `SimState.lfd_shortage_offers` (no longer compile-gated to
Retail). `tests/lfg_legacy_defaults_retirement.rs::role_shortage_rewards_follow_supplied_offer`
checks unknown dungeon returns zero values and a supplied offer projects all
eight values.

### 5. `GetLFGDeserterExpiration` fallback — VERIFIED
Deleted `return 0`. The modeled `lfd_deserter` reader and admin are now
registered on Retail, PTR, Mists, Wrath through a runtime profile check;
`SimState.lfd_deserter_expiration` is ungated. The query
returns `nil` when no deadline is active and the supplied deadline when in the
future. Covered by
`deserter_expiration_follows_supplied_deadline`.

### 6. `GetLFDRoleRestrictions` fallback — VERIFIED
Deleted `false,false,false`. Added
`src/lua_api/globals/real/lfd_role_restrictions.rs` registering the
state-backed query on Retail, PTR, and Mists, reading
`SimState.lfd_role_restrictions`. Retail's existing `SetGlobalObservations`
supplies `lfdRoleRestrictions`; PTR's `PtrGlobalObservations` now carries the
same field; Mists gets a dedicated `SetGlobalObservations` admin. The test
`role_restrictions_follow_supplied_map` checks default, supplied, and cleared
maps.

### 7. `C_LFGInfo.GetDungeonInfo` fallback — VERIFIED
Deleted `return {}`. Added shared `src/c_api/lfg_dungeon_catalog.rs` with
`DungeonInfo {name, icon_id, link}` and `LfgDungeonCatalog`; the existing
`scenario_observations::interaction_catalog` now reuses `DungeonInfo` and
stores `dungeons` in `SimState.lfg_dungeon_catalog`. `C_LFGInfo.GetDungeonInfo`
is registered on non-Wrath profiles; admin `SetInteractionCatalog` remains on
Retail/Forever and is exposed on PTR/Mists/Era/Anniversary. Missing IDs return
zero values; supplied rows project `name`, `iconID`, and optional `link`.
Covered by `get_dungeon_info_projects_supplied_catalog`.

### 8. `C_LFGInfo.GetAllEntriesForCategory` / `GetLFDLockStates` / `HideNameFromUI` fallbacks — VERIFIED
Deleted the `{}`/false defaults and ungated the existing Rust readers,
`LfgQueueEntry`, and `LfgLockState`. `C_LFGInfo` registers the queue-state
methods on non-Wrath profiles; supplied rows come through
`A_Admin.SetLfgQueueData`, and unsupplied category rows retain the existing
seeded LFD/RF behavior on profiles that own that catalog. Covered by
`queue_catalog_and_lock_queries_follow_supplied_rows`.

### 9. `GetLFGRoleUpdate` fallback — VERIFIED
Deleted the `false,0,0,0,0,false` fallback. The modeled role-update query is
registered on all seven profiles (previously Retail/PTR only). Its admin
`SetLFGRoleCheck` and state model remain unchanged; covered by
`get_lfg_role_update_reads_supplied_check`.

### 10. `GetLFGReadyCheckUpdate` fallback — VERIFIED
Deleted the `false,false` fallback. Split
`lfg_ready_check.rs::register` into `register_queries` (queries plus admin on
non-Wrath profiles) and `register` (Retail-only completion response), with the
main registration selecting `register` on Retail and `register_queries` on
Retail's other non-Wrath profiles. `LfgReadyCheck` state is ungated. Covered by
`ready_check_update_reads_supplied_state`.

### 11. `C_LFGInfo.CanPlayerUseLFR` fallback — VERIFIED
Deleted the `true,nil` fallback. `CanPlayerUseLFR` now registers on all
non-Wrath profiles and reads `SimState.lfr_access`, returning `(allowed,
reason)`. Covered by `can_player_use_lfr_reads_supplied_access`.

### 12. Dead `GetLFGProposal` / `Encounter` / `InfoServer` / `QueuedList` Lua fallbacks — VERIFIED
These four implemented functions were already registered by
`battlefield_lfg_probes.rs` on every profile before this lane, so the Lua
fallbacks only ran if a model was absent. The fallbacks were deleted with the
module; existing model tests in `tests/lfd_globals.rs` and
`tests/lfg_queue_consumers.rs` remain the behavioral coverage.

## State and admin changes

- Ungated `lfg_queue_entries`, `lfg_lock_states`, `LfgQueueEntry`,
  `LfgLockState`, `lfd_shortage_offers`, `lfd_deserter_expiration`,
  `lfg_ready_check`, `lfd_role_restrictions` in `src/lua_api/state.rs`,
  `src/lua_api/state/sim_state.rs`, and
  `src/lua_api/state_types/collections.rs`.
- Added `lfg_dungeon_catalog` to `SimState` and `interaction_catalog` supply.
- `A_Admin.SetGlobalObservations` now accepts `lfdRoleRestrictions` on Ptr
  through the existing `PtrGlobalObservations` shape; the new Mists admin only
  owns that observation. Retail's existing `global_observations` drains the
  field into the modeled restrictions map.
- `src/lua_api/globals/admin.rs` gates `SetLFGDeserterExpiration`,
  `SetLfgRoleShortage`, `SetLFGReadyCheck`, `SetLfgQueueData`, and
  `SetInteractionCatalog` by profile rather than compile-time Retail-only
  cfgs, matching the consumer matrix.

## Labels and unknowns

- **INFERRED**: Role restrictions default `false,false,false` and shortage
  rewards' eight-value shape are the existing model/admin contract; no new
  native claim is made beyond the existing modeled fields. Exact native default
  for unsupplied restrictions/shortage/deserter remains **UNKNOWN**; the lane
  only removes synthetic Lua fallbacks and exposes the modeled state.
- **UNKNOWN / not changed**: Native behavior of the previously modeled
  proposal/server/queue functions was outside this lane; no new fallback was
  added for profiles without selected consumers. `LFGListFrame` built-in stub
  placement is preserved as existing builtin frame surface, not a new claim
  about native frame creation timing.

## Verification performed

All named tests below ran `--exact` (each result: 1 passed, 0 failed) against
profile integration binaries built from this commit through slot 4; each run
used a fresh isolated `XDG_DATA_HOME` with the byte-exact persisted cvars file
(sha256 `38127b9ebadb7d64a82ea17a43be197328d5a075bd9be7b3a0694bf4c4ffdc10`, size
851) and the matching profile `libwow_ui_sim_dylib.so`.

| Profile | New/changed tests passed | Build warnings |
|---|---|---|
| Retail | all 13 applicable (9 retirement tests + icon + LFG list frame + startup stubs + boundary test) | 0 |
| PTR | all 13 applicable | 0 |
| Forever | 9 applicable (excludes Group Finder frame fixture and Retail/PTR/Mists-only tests) | 0 |
| Mists | all 13 applicable | 0 |
| Era | 10 applicable | 0 |
| Anniversary | 10 applicable | 0 |
| Wrath | 6 applicable (icon, LFG list frame, startup stubs, boundary, role update, deserter) | 0 |

Classic `cargo check --lib --tests` receipts (Mists, Wrath, Era, Anniversary)
report `Success=true`, `Warnings=0`. Stock `wow-sim lua-errors` on Retail and
Forever returned `[]` with status clean. Retail normal opener
`blizzard_group_finder_loads::original_lfd_cooldown_tracks_supplied_deserter_deadline`
and Forever normal openers
`forever_lfg_vanilla_style_apis::group_finder_toggle_follows_supplied_style`
and `forever_audit5_consumers::original_browse_rows_choose_the_activity_role_display`
passed; the Retail LFD run had zero Lua error lines and the Forever openers
asserted recorded Lua errors were empty. RED evidence files for every new or
changed selector are retained in the handoff `red/` directory (base test
binary runs on Retail/PTR/Wrath); the new tests fail on base closures and pass
at this head.
