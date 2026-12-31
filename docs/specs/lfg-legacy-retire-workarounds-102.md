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
| `C_LFGInfo.GetDungeonInfo` | `LFGInfoDocumentation.lua` on Retail, PTR, Mists, Era, Anniversary, Forever; Mists selects `Blizzard_LevelUpDisplay_Mists.toc` and its `LevelUpDisplay.lua` calls it. Era/Anniversary ship only unselected `_Cata`/`_Mists` TOCs. No Wrath hit. | non-Wrath |
| `C_LFGInfo.CanPlayerUseLFR` | `LFGInfoDocumentation.lua` on Retail, PTR, Mists, Era, Anniversary, Forever; `PVEFrame.lua` consumer on Retail/PTR/Mists; no Wrath hit. | non-Wrath |
| `GetLFGRoleUpdate` | Selected consumers on all seven profiles: Retail/PTR/Forever/Mists/Era/Anniversary GroupFinder/QueueStatus/UI files; Wrath `FrameXML/LFDFrame.lua` and `FrameXML/UIParent.lua`. | all profiles |
| `GetLFGReadyCheckUpdate` | Retail, PTR, Forever, Mists, Era, Anniversary `QueueStatusFrame.lua` / `LFGReadyCheck.lua`; no Wrath hit. | non-Wrath |
| `GetLFGReadyCheckUpdateBattlegroundInfo` | Observed selected callers: `QueueStatusFrame.lua` on Retail, PTR, Forever (Mainline) and Mists, Era, Anniversary (Classic); `Shared/LFGReadyCheck.lua`/`.xml` on Retail, PTR, Mists (Forever excludes GroupFinder at its TOC line 10; Era and Anniversary select `Blizzard_GroupFinder_Vanilla.toc`, which omits `Shared/LFGReadyCheck.lua` and `.xml`). Declarations: none found in pinned profile sources. No Wrath hit. | Retail, PTR, Forever, Mists, Era, Anniversary |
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
checks unknown dungeon returns zero values and supplied offers project all
eight values, including the eighth opaque reward value.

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
supplies `lfdRoleRestrictions`; PTR's `PtrGlobalObservations` accepts the same
field and rejects unknown keys; Mists gets a dedicated `SetGlobalObservations`
admin. Forever's shared setter keeps the Retail-only key absent, so
`lfdRoleRestrictions` errors before mutation and preserves prior observations.
The test `role_restrictions_follow_supplied_map` checks default, supplied, and
cleared maps; `global_observation_role_restrictions_are_retail_only` checks
Retail acceptance and Forever rejection before mutation.

### 7. `C_LFGInfo.GetDungeonInfo` fallback — VERIFIED
Deleted `return {}`. Added shared `src/c_api/lfg_dungeon_catalog.rs` with
`DungeonInfo {name, icon_id, link}` and `LfgDungeonCatalog`; the existing
`scenario_observations::interaction_catalog` now reuses `DungeonInfo` and
stores `dungeons` in `SimState.lfg_dungeon_catalog`. `C_LFGInfo.GetDungeonInfo`
is registered on non-Wrath profiles; admin `SetInteractionCatalog` remains on
Retail/Forever and is exposed on PTR/Mists/Era/Anniversary. Missing IDs return
zero values; supplied rows project `name`, `iconID`, and optional `link`.
Without a supplied row, the row of the client table `LFGDungeons` gives the name and the
icon (`IconTextureFileID`; 0 on Era, Anniversary and Forever). Known gap: such a row has no
`link`, also where the client has a journal entry.
Covered by `get_dungeon_info_projects_supplied_catalog` and
`each_level_up_instance_has_its_name_and_icon`.

### 8. `C_LFGInfo.GetAllEntriesForCategory` / `GetLFDLockStates` / `HideNameFromUI` fallbacks — VERIFIED
Deleted the `{}`/false defaults and ungated the existing Rust readers,
`LfgQueueEntry`, and `LfgLockState`. `C_LFGInfo` registers the queue-state
methods on non-Wrath profiles; supplied rows come through
`A_Admin.SetLfgQueueData`. The existing seeded LFD/RF stock fallback applies
only to Retail and Forever; with no supplied rows PTR, Mists, Era, and
Anniversary return `{}` as base did. Covered by
`queue_catalog_and_lock_queries_follow_supplied_rows` (replaces and clears
rows in the same selector) and `empty_category_fallback_is_retail_and_forever_only`.

### 9. `GetLFGRoleUpdate` fallback — VERIFIED
Deleted the `false,0,0,0,0,false` fallback. The modeled role-update query is
registered on all seven profiles (previously Retail/PTR only). Its admin
`SetLFGRoleCheck` and state model remain unchanged; covered by
`get_lfg_role_update_reads_supplied_check`.

### 10. `GetLFGReadyCheckUpdate` fallback — VERIFIED
Deleted the `false,false` fallback. `lfg_ready_check.rs::register_queries`
registers both `GetLFGReadyCheckUpdate` and
`GetLFGReadyCheckUpdateBattlegroundInfo` on all non-Wrath profiles, matching
the selected consumers above; `register` adds Retail's `CompleteLFGReadyCheck`
completion response. `LfgReadyCheck` state is ungated. Covered by
`ready_check_update_reads_supplied_state` and the PTR selected popup test
`ptr_selected_ready_check_popup_names_supplied_battleground`.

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
- `A_Admin.SetGlobalObservations` accepts `lfdRoleRestrictions` on Ptr
  through the existing `PtrGlobalObservations` shape; the new Mists admin only
  owns that observation. Retail's existing `global_observations` drains the
  field into the modeled restrictions map; Forever's shared struct omits the
  Retail-only field so serde rejects the key before mutation.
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

Verified code head: `e2cb2cb3c26b709d79e9286e7ccf8f7e9b54d91d`.

- Slot 0 green integration receipts:
  `rw102b-green-{retail,ptr,forever,mists,era,anniversary,wrath}-e2cb`,
  each `Success=true` and `Warnings=0`; changed tests ran one per process with
  `--exact` on Retail (16), PTR (15), Forever (14), Mists (14), Era (11),
  Anniversary (11), and Wrath (6), all `1 passed; 0 failed`.
- Classic checks: `rw102b-check-{wrath,mists,era,anniversary}-e2cb` with
  `cargo check -j 1 --lib --tests` and matching features, each `Warnings=0`.
- Library regression test:
  `loader::tests::wow_api_globals::startup_globals::test_old_stack_power_and_lfg_globals_exist_on_rilua_path`
  passed on Retail (`rw102b-lib-retail-e2cb`) and Wrath
  (`rw102b-lib-wrath-e2cb`), `1 passed; 0 failed`.
- Producer-specific RED selectors were compiled from the same head plus
  `red-evidence/red-selectors.patch` on PTR, Wrath, and Forever; all 18 failed
  at the injected constant producer or missing registration assertions.
- Full artifact hashes, exact commands, stock `lua-errors` `[]` results, and
  transcript paths are recorded in
  `/home/osso/wow-ui-sim/.local/state/wow-ui-sim/handoff/retire-workarounds-102b/REPORT.md`.
