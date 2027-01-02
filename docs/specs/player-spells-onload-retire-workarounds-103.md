# PlayerSpells OnLoad retirement (retire-workarounds-103)

This lane retires `src/lua_api/workarounds/temporary/player_spells_onload_backfill.rs`.
The shipped `Blizzard_PlayerSpells` XML/Lua and `Blizzard_FrameXMLUtil` Lua own the
load entry points and frame initialization. The simulator already creates XML template
children, applies XML KeyValues, and dispatches inherited OnLoad before Blizzard
`TrySetTab`/`SetInspecting` calls run. See
[PlayerSpells runtime load](../wiki/investigations/playerspells-runtime-load.md) for the
historical workaround contract.

## Profile selection (VERIFIED by pinned caches and manifests)

- **VERIFIED:** `data/blizzard/blizzard-ui-files/retail.txt`, `ptr.txt` and `wowforever.txt`
  contain `Blizzard_PlayerSpells` files and
  `Blizzard_FrameXMLUtil/Mainline/PlayerSpellsUtil.lua`. Mists, Era, Anniversary and
  Wrath manifests contain zero `Blizzard_PlayerSpells` entries and no
  `PlayerSpellsUtil.lua` entry.
- **VERIFIED:** Retail `Blizzard_PlayerSpells.toc` uses the addon-root
  `Blizzard_PlayerSpellsFrame.xml` and `ClassSpecializations`/`ClassTalents` files.
  PTR selects `Mainline/Blizzard_PlayerSpellsFrame.xml` and its `Mainline/`
  specialization/talent files. Forever resolves `[Family]` to `Mainline` and
  `[Game]` to `Camelot`, selecting `Camelot/Blizzard_PlayerSpellsFrame.xml` and
  `Camelot/` specialization/talent files, whose `ClassSpecFrameTemplate` is an empty
  stub
  (`wowforever/AddOns/Blizzard_PlayerSpells/Camelot/ClassSpecializations/Blizzard_ClassSpecializationsFrame.xml`).
- **INFERRED:** Only Retail, PTR and Forever need a PlayerSpells load-order contract;
  classic caches have no PlayerSpells producer or consumer to order.

## Backfilled item decisions

1. **PlayerSpellsUtil constants (`FrameTabs`, `SpellBookCategories`): DELETE.**
   **VERIFIED:** Shipped
   `retail/AddOns/Blizzard_FrameXMLUtil/Mainline/PlayerSpellsUtil.lua:19-29`
   (identical PTR/Forever Mainline files) defines both tables. No classic manifest
   selects that file; there is no classic PlayerSpells consumer. The old bootstrap
   invented members before FrameXMLUtil loaded.
2. **`PlayerSpellsFrame_LoadUI`: DELETE.** **VERIFIED:** Shipped
   `Blizzard_PlayerSpells/Blizzard_PlayerSpells_Bootstrap.lua:3-5` defines it via
   `LoadAddOnWithErrorHandling(AddonName)`. `src/loader/startup_addons.rs:34-40,112-141`
   loads eligible `[Bootstrap]` files for Retail, PTR (`retail-12-1-5` includes
   `retail-12-1-0`) and Forever during startup, before LoD use. The old bootstrap
   duplicated it; classic has no PlayerSpells bootstrap.
3. **`GetCurrentTabID`: DELETE.** **VERIFIED:** No Retail, PTR or Forever cache Lua/XML
   file defines `GetCurrentTabID`; repo tests and non-workaround source have no
   consumer. Keeping a fabricated method had no producer or consumer.
4. **`TogglePlayerSpellsFrame` global, `ToggleSpellBookFrame`,
   `ToggleClassTalentFrame`, `OpenToSpellBookTab`, `OpenToSpellBookTabAtSpell`,
   `OpenToClassTalentsTab`, `OpenToClassSpecializationsTab`: DELETE fallbacks.**
   **VERIFIED:** Shipped `PlayerSpellsUtil.lua:31-167` defines all of them on
   Retail/PTR/Forever. Classic caches ship no PlayerSpells addon and no
   PlayerSpellsUtil file, so no fallback is needed; those tests are compile-only on
   classic profiles.
5. **XML/template child OnLoad backfill for `PlayerSpellsFrame`, `SpecFrame`,
   `TalentsFrame`, `SpellBookFrame`: DELETE.** **VERIFIED:** Simulator ordering fixes
   `e9048a2443` (template child creation before deferred OnLoad), `6dfcf24761` (XML
   KeyValues before template child OnLoad) and `b3805d3265` (inherited XML OnLoad
   dispatch) make the original handlers run before any tab operation. Child frame
   definitions: `Blizzard_PlayerSpellsFrame.xml:5,31-58,61-65`,
   `ClassSpecializations/Blizzard_ClassSpecializationsFrame.lua:64-77`,
   `ClassTalents/Blizzard_ClassTalentsFrame.lua:66-100`,
   `SpellBook/Blizzard_SpellBookFrame.lua:36-85`. **VERIFIED:** The replacement test
   checks `internalTabTracker`, `frameTabsToTabID`, `initialBasePanOffsetX`,
   `SpecContentFramePool` (Retail/PTR), `categoryMixins`, and `PagedSpellsFrame`
   immediately after the shipped bootstrap loads the addon, before `TrySetTab`.
   Forever's Camelot `SpecFrame` is intentionally a stub without a pool
   (**VERIFIED** from the selected Camelot XML).
6. **`Mixin(PlayerSpellsFrame, PlayerSpellsFrameMixin)` install: DELETE.** **VERIFIED:**
   XML creation applies the `mixin` attribute from `Blizzard_PlayerSpellsFrame.xml:5`;
   `PlayerSpellsFrameMixin:OnLoad` runs and establishes the methods/state above.
7. **`TrySetTab` and `SetInspecting` wrappers: DELETE.** **VERIFIED:** Shipped
   `PlayerSpellsFrameMixin:OnLoad` runs before any wrapper call site, and shipped
   `PlayerSpellsUtil` calls the original frame methods. The replacement test opens
   ClassTalents, SpellBook and ClassSpecializations through shipped helpers with no Lua
   errors.
8. **ModelScene camera and PvP slot setup backfill: DELETE.** **VERIFIED:**
   `ScriptAnimatedModelSceneTemplate` OnLoad calls `ModelSceneMixin.OnLoad`
   (`Blizzard_SharedXML/ModelSceneMixin.lua:5-14`), creating `cameras`/`tagToCamera`;
   `PvPTalentSlotButtonMixin:OnLoad` sets `slotNewState`
   (`PvPTalentSlotTemplates.lua:8-11`), and `PvPTalentSlotTrayMixin:OnLoad` calls
   `slot:SetUp(i)` (`:231-236`) which sets `slotIndex` and `predictedSetting`
   (`:46-62`). Retail/PTR `ClassTalentsFrameTemplate` includes `PvPTalentSlotTray`
   (`ClassTalents/Blizzard_ClassTalentsFrame.xml:331`); Forever's Camelot variant has
   no PvP tray (`Camelot/ClassTalents/Blizzard_ClassTalentsFrame.xml`), so no PvP slot
   setup is needed there. The replacement test checks all three slots and the model
   scene before opening the talents tab on Retail/PTR, and checks the model scene on
   Forever; PvP defaults remain in the separate `pvp_talent_defaults.rs` model.
9. **Bootstrap `PlayerSpellsUtil` table/global publication: DELETE.** **VERIFIED:** Fresh
   environments now leave `PlayerSpellsUtil`, `PlayerSpellsFrame_LoadUI` and
   `TogglePlayerSpellsFrame` nil until their shipped producers load; updated
   `tests/startup_api_glue.rs` asserts the absence.
10. **Test-fixture startup bootstrap: MODEL shipped startup.** **VERIFIED:** Fixtures that
    hand-load eager addons omitted production's `[Bootstrap]` startup phase, so
    `PlayerSpellsUtil.lua:3` called nil `PlayerSpellsFrame_LoadUI` after the workaround
    was removed. `tests/common/mod.rs::load_startup_addon_bootstrap` now calls
    `loader::load_startup_addon(..., StartupAddonLoadKind::BootstrapOnly, None)` on the
    selected TOC, and the affected UI fixtures call it for `Blizzard_PlayerSpells`.
    The observed RED failure was
    `test_keybindings_spellbook_talents::talent_panel_switches_spec_tabs_and_closes_without_errors`
    with `PlayerSpellsUtil.lua:3: attempt to call a nil value`; after the fixture calls
    the production bootstrap path, the test passes.

## Verification plan (updated in REPORT.md at final HEAD)

- [ ] `tests/startup_api_glue.rs::glue_runtime_helpers_exist_with_safe_defaults` passes
  on Retail, PTR and Forever; at base the fresh environment bootstrap supplies the
  three globals, so this is the producer-specific RED proof for deleting invented
  bootstrap.
- [ ] `tests/player_spells_onload_retire_workarounds_103.rs` passes with 1 passed, 0
  failed, 0 warnings on Retail, PTR (`--no-default-features --features
  sound,gui,casc,client-ptr`) and Forever (`--no-default-features --features
  sound,gui,casc,client-wowforever`).
- [ ] Original spellbook/talent keybind, micro-button and opener tests pass on their
  selected profiles with no Lua errors; stock `wow-sim lua-errors` returns `[]` on
  Retail and Forever.
- [ ] Era, Anniversary, Mists and Wrath `cargo check --lib --tests` report 0 warnings.

## Implementation inventory

- `src/loader/addon.rs` — removes the Blizzard_PlayerSpells post-load backfill patch
  hook.
- `src/lua_api/workarounds/temporary/player_spells_onload_backfill.rs` — deleted.
- `src/lua_api/workarounds/temporary/mod.rs` — removes the module declaration.
- `src/lua_api/workarounds/mod.rs` — removes bootstrap call and export.
- `src/lua_api/workarounds/runtime_surfaces.rs` — removes patch export.
- `tests/common/mod.rs`, `panel_fixtures.rs`, `keybindings_panels_detail.rs`,
  `selected_game_ui.rs`, `spellbook/common.rs`, `hero_talents*.rs`, `tooltip_full_env_helpers.rs`,
  `talent_panel_onupdate_perf.rs` — load the selected PlayerSpells startup bootstrap in
  fixtures that bypass startup discovery.
- `tests/startup_api_glue.rs` — fresh-env absence contract.
- `tests/player_spells_onload_retire_workarounds_103.rs` — shipped bootstrap ownership,
  child OnLoad state and original tab openers.

## Out of scope

- No changes to vendor Blizzard Lua/XML, Cargo manifests, `tests/integration.rs` or
  rilua. Classic profiles have no PlayerSpells producer; only their compile checks are
  required.
