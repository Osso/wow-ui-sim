# Collections availability getters

`C_HeirloomInfo.HeirloomsAvailable`, `C_MountJournal.MountEquipmentAvailable` and
`C_WarbandScene.WarbandScenesAvailable` tell the Collections journal whether the
Heirloom collection, the mount-equipment subsystem and the Warband Scenes journal
exist for the active character. The contract lives in
`src/c_api/collections_availability.rs`.

## What it must do

- [x] Publish these getters only on profiles whose pinned
      `Blizzard_APIDocumentationGenerated` declares them: PTR 12.1.5 and
      WowForever 1.60.1 (`HeirloomInfoDocumentation.lua:29`,
      `MountJournalDocumentation.lua:498`, `WarbandSceneInfoDocumentation.lua:92`).
      They stay unpublished on Retail, Wrath, Mists, Era and Anniversary, whose
      pins do not declare them.
- [x] Each getter returns whether the client table of the content has more than
      0 records. No player data, CVar or server flag changes the result.
      **VERIFIED (answer 354)** on Forever and PTR; for mount equipment on PTR
      **INFERRED**.
- [x] The rows are `WorldState.heirlooms`, `WorldState.warband_scenes` and the
      client `MountEquipment.csv`. There is no separate availability state.
- [x] WoW Forever: all three are false. The three files are in the installed
      build 1.60.1.71139 with 0 records each (**VERIFIED**, by file ID, see
      `data/blizzard/db2/wowforever-1.60.1.71139/collection-tables.provenance.json`).
      For 1.60.1.70707, 0 rows are **VERIFIED** for `MountEquipment` (R88h245) and
      **INFERRED** for `Heirloom` and `WarbandScene`. The start state has no
      heirlooms and no warband scenes.
- [x] PTR: all three are true.
- [x] `CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)`
      hides the Heirlooms tab when there are no rows and shows it when there are.
- [x] `MountJournal_OnLoad` (`Blizzard_MountCollection.lua:161`) keeps
      `MountJournal.BottomLeftInset` shown and wires `MountJournal.SlotButton`
      when the getter is true; it hides `BottomLeftInset` and leaves
      `SlotButton` unset when false.
- [x] `CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_WARBAND_SCENES)`
      hides the Warband Scenes tab when there are no rows and shows it when there are.
- [ ] A hotfix that adds or removes records changes the native result at run time
      (**INFERRED**, answer 354). Hotfixes are not modeled.

## Implementation inventory

- `src/c_api/collections_availability.rs` — the three getters and the mount equipment items.
- `crates/sim-base/src/lua_api/state_defaults/client_items.rs` — the heirlooms and warband scenes of each client.
- `src/lua_api/globals/missing_surface/heirloom.rs` — registers `HeirloomsAvailable` on `C_HeirloomInfo`.
- `crates/sim-system/src/lua_api/globals/missing_surface/warband_scene.rs` — registers `WarbandScenesAvailable` on `C_WarbandScene`.
- `src/lua_api/globals/font_strings_collection/mount_journal.rs` — registers `MountEquipmentAvailable` on `C_MountJournal`.

## Tests asserting this spec

- `tests/test_showuipanel_toggles.rs::collections_heirloom_tab_follows_heirlooms_available`
- `tests/test_showuipanel_toggles.rs::collections_mount_equipment_inset_follows_availability`
- `tests/test_showuipanel_toggles.rs::collections_warband_scene_tab_follows_availability`
- `tests/wowless_generated_profile_surface.rs` — the start values on PTR and Forever, and no such name on Retail.
- `tests/test_showuipanel_toggles.rs::toggle_collections_journal_opens_mounts_pets_and_toys_tabs_and_accepts_search_text` — end-to-end journal open/switch/close path.

## Out of scope

- [Retail mount-equipment requests](mount-equipment-apply.md) have a separate contract. Equipment effect suppression is not modeled here.
