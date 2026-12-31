#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

fn house_editor_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_HouseEditor")
}

fn house_editor_toc() -> PathBuf {
    house_editor_dir().join("Blizzard_HouseEditor.toc")
}

fn load_house_editor(env: &WowLuaEnv) {
    load_addon(&env.loader_env(), &house_editor_toc())
        .expect("Blizzard_HouseEditor should load via explicit Rust loader call");
}

#[test]
fn blizzard_house_editor_find_toc_resolves_bare_variant() {
    let resolved =
        find_toc_file(&house_editor_dir()).expect("Blizzard_HouseEditor TOC should resolve");
    assert_eq!(
        resolved,
        house_editor_toc(),
        "Blizzard_HouseEditor ships exactly one bare TOC (`Blizzard_HouseEditor.toc`) — no \
         flavor variants. The Midnight housing editor only ships on retail (`## \
         AllowLoadGameType: standard`) and uses the bare TOC suffix that `find_toc_file` \
         (src/loader/mod.rs:65) falls through to"
    );
}

#[test]
fn blizzard_house_editor_toc_declares_lod_with_seven_dependencies() {
    let toc = TocFile::from_file(&house_editor_toc()).expect("HouseEditor TOC should parse");
    assert!(
        toc.is_load_on_demand(),
        "Blizzard_HouseEditor declares `## LoadOnDemand: 1` — the housing editor surface only \
         loads when the player enters a player-owned residence and the housing C_API signals \
         the editor open path"
    );
    assert!(
        !toc.is_load_first(),
        "Blizzard_HouseEditor does not declare `## LoadFirst: 1` — LoadOnDemand precludes any \
         load-order priority since the addon only loads on demand"
    );
    assert!(
        !toc.is_secure_env(),
        "Blizzard_HouseEditor does not declare `## UseSecureEnvironment` — runs in the standard \
         Lua environment"
    );
    assert_eq!(
        toc.dependencies(),
        vec![
            "Blizzard_HousingTemplates".to_string(),
            "Blizzard_CustomizationUI".to_string(),
            "Blizzard_HousingMarketCart".to_string(),
            "Blizzard_CatalogShopSharedTemplates".to_string(),
            "Blizzard_HousingControls".to_string(),
            "Blizzard_HousingBlueprint".to_string(),
            "Blizzard_GameMenuEsc".to_string(),
        ],
        "Blizzard_HouseEditor declares seven `## Dependencies:` in published order, adding \
         Blizzard_HousingBlueprint and Blizzard_GameMenuEsc after Blizzard_HousingControls."
    );
    assert!(
        toc.saved_variables().is_empty(),
        "Blizzard_HouseEditor declares NO `## SavedVariables*` — placed-decor state, room \
         layout, and exterior customization are server-authoritative (synced via \
         C_HousingDecor / C_HousingLayout / C_HousingExteriorCustomization), no \
         per-installation persistence is needed"
    );
}

#[test]
fn blizzard_house_editor_toc_is_retail_only_and_omits_allow_load() {
    let toc = TocFile::from_file(&house_editor_toc()).expect("HouseEditor TOC should parse");
    let toc_text = std::fs::read_to_string(house_editor_toc()).expect("TOC should read");
    assert!(
        toc_text.contains("## AllowLoadGameType: standard"),
        "Blizzard_HouseEditor declares `## AllowLoadGameType: standard` — the housing editor \
         is a Midnight expansion feature that only ships on retail. \
         `is_game_type_restricted()` (src/toc.rs:294) treats `standard` and `mainline` as the \
         unrestricted retail flavor, so this addon is NOT considered game-type-restricted"
    );
    assert!(
        !toc.is_game_type_restricted(),
        "Blizzard_HouseEditor must NOT be game-type restricted — `## AllowLoadGameType: \
         standard` matches the retail flavor that the simulator runs as"
    );
    assert!(
        !toc_text.contains("## AllowLoad:"),
        "Blizzard_HouseEditor omits `## AllowLoad:` — LoadOnDemand precludes auto-discovery \
         gating, so the AllowLoad value would be inert. The addon is pulled exclusively via the \
         Lua-side LoadAddOn(\"Blizzard_HouseEditor\") path"
    );
    assert!(
        !toc_text.contains("## DefaultState:"),
        "Blizzard_HouseEditor omits `## DefaultState:` — relies on the loader's implicit-enabled \
         default for Blizzard prefix LoD addons"
    );
}

#[test]
fn blizzard_house_editor_toc_lists_thirty_five_files() {
    let toc = TocFile::from_file(&house_editor_toc()).expect("HouseEditor TOC should parse");
    let files: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(
        files.len(),
        35,
        "Blizzard_HouseEditor TOC body lists exactly 35 source files in the active retail \
         cache. Got: {:?}",
        files
    );
    assert_eq!(
        files.first().map(String::as_str),
        Some("Blizzard_HouseEditorTemplates.lua"),
        "First TOC body file should be `Blizzard_HouseEditorTemplates.lua` — base mode mixin + \
         instructions container + budget/decor/room count helpers must register before any \
         CreateFromMixins(BaseHouseEditorModeMixin) call in the per-mode files"
    );
    assert_eq!(
        files.last().map(String::as_str),
        Some("Blizzard_HouseEditorRegistration.lua"),
        "Last TOC body file should be `Blizzard_HouseEditorRegistration.lua` — calls \
         RegisterUIPanel(HouseEditorFrame, {{area=\"full\", pushable=0}}) and must run AFTER the \
         HouseEditorFrame XML instantiates (Blizzard_HouseEditor.xml is the second-to-last pair)"
    );
}

#[test]
fn blizzard_house_editor_directory_holds_thirty_six_entries() {
    let dir = house_editor_dir();
    let entries: Vec<String> = std::fs::read_dir(&dir)
        .expect("Blizzard_HouseEditor directory should exist")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        entries.len(),
        36,
        "Blizzard_HouseEditor directory ships exactly 36 entries: 35 source files referenced by \
         the TOC plus its TOC file. Got: {entries:?}"
    );
    assert!(
        entries.contains(&"Blizzard_HouseEditor.toc".to_string()),
        "Blizzard_HouseEditor directory must contain the bare TOC file"
    );
    assert!(
        entries.contains(&"Blizzard_HouseEditorRegistration.lua".to_string()),
        "Blizzard_HouseEditor directory must contain the Registration tail file (8 lines, runs \
         RegisterUIPanel after the umbrella XML instantiates)"
    );
}

#[test]
fn blizzard_house_editor_excluded_from_all_screen_auto_discovery_passes() {
    let ui = blizzard_ui_dir();
    for screen in [
        ScreenKind::Game,
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        let discovered = addons
            .iter()
            .any(|(name, _)| name == "Blizzard_HouseEditor");
        assert!(
            !discovered,
            "Blizzard_HouseEditor MUST NOT appear in {screen:?} auto-discovery — \
             `## LoadOnDemand: 1` keeps it out of every screen pass. Unlike GuildControlUI \
             (which is pulled via Communities' `## RequiredDep`), no non-LoD addon RequiredDeps \
             HouseEditor. The only addon that depends on it (Blizzard_HousingInspectModeUI) is \
             itself LoD with `## Dependencies` (not `## RequiredDep`), so the LoD-pull \
             promotion path in `pull_required_lod_addons` (src/loader/mod.rs:357) does not \
             escalate HouseEditor onto any auto-discovery pass"
        );
    }
}

prefork_full_ui_case! {
fn blizzard_house_editor_loads_without_addon_specific_lua_errors(env: &WowLuaEnv) {
    load_house_editor(env);

    let lua_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let related: Vec<&String> = lua_errors
        .iter()
        .filter(|e| {
            e.contains("Blizzard_HouseEditor/")
                || e.contains("Blizzard_HouseEditor\\")
                || e.contains("HouseEditorFrameMixin")
                || e.contains("BaseHouseEditorModeMixin")
                || e.contains("HouseEditorBasicDecorMode")
                || e.contains("HouseEditorCustomizeMode")
                || e.contains("HouseEditorLayoutMode")
        })
        .collect();
    assert!(
        related.is_empty(),
        "Blizzard_HouseEditor emitted addon-specific Lua errors during explicit LoD load:\n  {}",
        related
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_is_addon_loaded_returns_true_after_explicit_lod_load(env: &WowLuaEnv) {
    load_house_editor(env);

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_HouseEditor')")
        .expect("IsAddOnLoaded query should succeed");
    assert!(
        loaded,
        "After explicit `load_addon` of Blizzard_HouseEditor.toc following Game-screen \
         auto-discovery (which loads its 5 deps but skips HouseEditor itself due to \
         LoadOnDemand), `C_AddOns.IsAddOnLoaded('Blizzard_HouseEditor')` should return true"
    );
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_house_editor_frame_global(env: &WowLuaEnv) {
    load_house_editor(env);

    let exists: bool = env
        .eval(
            "local f = _G['HouseEditorFrame']; return type(f) == 'table' and type(f.GetName) == 'function'",
        )
        .expect("HouseEditorFrame global lookup should succeed");
    assert!(
        exists,
        "After LoD load, `HouseEditorFrame` should publish as a global frame instance — \
         Blizzard_HouseEditor.xml line 3 declares `<Frame name=\"HouseEditorFrame\" \
         mixin=\"HouseEditorFrameMixin\" inherits=\"TopLevelParentScaleFrameTemplate\" \
         setAllPoints=\"true\" ignoreParentScale=\"true\" enableKeyboard=\"true\" \
         hidden=\"true\">`. The Registration.lua tail then calls `RegisterUIPanel(HouseEditorFrame, \
         {{area=\"full\", pushable=0}})` to register the frame as a full-area UI panel"
    );
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_two_free_helpers(env: &WowLuaEnv) {
    load_house_editor(env);

    for helper in ["HouseEditorFrame_GetFrame", "HouseEditorFrame_IsShown"] {
        let exists: bool = env
            .eval(&format!("return type(_G['{helper}']) == 'function'"))
            .expect("HouseEditor helper existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor.lua must publish `_G['{helper}']` — these 2 free getters \
             expose the umbrella frame to other addons / slash commands without exposing the \
             mixin: GetFrame returns `HouseEditorFrame` directly, IsShown returns \
             `HouseEditorFrame and HouseEditorFrame:IsShown()` (nil-safe)"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_frame_mixin_publishes_sixteen_methods(env: &WowLuaEnv) {
    load_house_editor(env);

    for method in [
        "OnLoad",
        "ShowAfterCheckout",
        "HideForCheckout",
        "OnEvent",
        "OnShow",
        "OnHide",
        "GetActiveModeFrame",
        "OnActiveModeChanged",
        "HandleEscape",
        "OnDecorSelectResponse",
        "ShowHouseStorage",
        "HideHouseStorage",
        "HouseStorageSetShown",
        "ExpandHouseStorage",
    ] {
        let exists: bool = env
            .eval(&format!(
                "return type(HouseEditorFrameMixin['{method}']) == 'function'"
            ))
            .expect("HouseEditorFrameMixin method existence query should succeed");
        assert!(
            exists,
            "HouseEditorFrameMixin must expose `:{method}()` — the umbrella mixin drives the \
             editor lifecycle: OnLoad registers SIMPLE_CHECKOUT_CLOSED + builds modeFramesByMode \
             keyed on Enum.HouseEditorMode; OnEvent dispatches HOUSE_EDITOR_MODE_CHANGED to \
             OnActiveModeChanged + HOUSING_DECOR_SELECT_RESPONSE to OnDecorSelectResponse; \
             OnShow/OnHide manage child-frame visibility; ShowAfterCheckout/HideForCheckout \
             toggle alpha for the simple-checkout overlay; GetActiveModeFrame / \
             OnActiveModeChanged switch the visible mode frame; HandleEscape closes the editor; \
             ShowHouseStorage / HideHouseStorage / HouseStorageSetShown / ExpandHouseStorage \
             drive the side StoragePanel visibility synced via the EventRegistry callback"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_six_mode_mixins_inheriting_base(env: &WowLuaEnv) {
    load_house_editor(env);

    for mode_mixin in [
        "BaseHouseEditorModeMixin",
        "HouseEditorBasicDecorModeMixin",
        "HouseEditorCustomizeModeMixin",
        "HouseEditorCleanupModeMixin",
        "HouseEditorLayoutModeMixin",
        "HouseEditorExpertDecorModeMixin",
        "HouseEditorExteriorCustomizationModeMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mode_mixin}']) == 'table'"))
            .expect("mode mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mode_mixin}']` — the editor exposes 6 \
             mode-specific mixins that all derive from BaseHouseEditorModeMixin via \
             CreateFromMixins (except ExteriorCustomization which is a plain `{{}}` table — \
             different lifecycle since it operates on the house exterior model rather than \
             room-by-room interior). Each mode is bound to a child Frame in HouseEditorFrame's \
             modeFramesByMode dispatch table keyed by Enum.HouseEditorMode.{{BasicDecor, \
             Customize, Cleanup, Layout, ExpertDecor, ExteriorCustomization}}"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_dye_and_room_component_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "HousingDyePaneMixin",
        "HousingDecorDyeSlotMixin",
        "HousingDecorDyeSlotPopoutMixin",
        "HousingDecorDyeSwatchMixin",
        "HousingDyeCostIconMixin",
        "HousingRoomComponentOptionMixin",
        "HousingRoomComponentThemeMixin",
        "HousingRoomComponentWallpaperMixin",
        "HousingRoomComponentCeilingTypeMixin",
        "HousingRoomComponentDoorTypeMixin",
        "HousingRoomComponentApplyToAllButtonMixin",
        "RoomComponentPaneMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("dye/room mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the Customize mode draws the \
             room-theme + wallpaper + ceiling + door + dye pickers from these mixins. \
             HousingRoomComponent{{Theme, Wallpaper, CeilingType, DoorType}}Mixin all extend \
             HousingRoomComponentOptionMixin via CreateFromMixins, and \
             HousingRoomComponentApplyToAllButtonMixin extends UIButtonMixin"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_layout_and_pin_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "HouseEditorLayoutFloorLineMixin",
        "HouseEditorLayoutFloorSelectMixin",
        "HousingLayoutBasePinMixin",
        "HousingLayoutDoorPinMixin",
        "HousingLayoutRoomPinMixin",
        "HousingLayoutRoomOptionMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("layout/pin mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the Layout mode renders the \
             house floor plan with a base pin mixin + 2 specialized pin variants \
             (DoorPin / RoomPin both extending HousingLayoutBasePinMixin via CreateFromMixins). \
             HouseEditorLayoutFloorLineMixin draws the inter-floor connection lines and \
             HouseEditorLayoutFloorSelectMixin drives the floor-picker dropdown"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_exterior_dropdown_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "HousingExteriorFixturePointMixin",
        "HouseExteriorOptionDropdownElementMixin",
        "HouseExteriorOptionDropdownMixin",
        "HouseExteriorTypeDropdownMixin",
        "HouseExteriorSizeDropdownMixin",
        "HouseExteriorCoreFixtureDropdownMixin",
        "HouseExteriorOptionElementMixin",
        "HouseExteriorFixtureOptionListMixin",
        "HouseExteriorCheckboxOptionMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("exterior mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the ExteriorCustomization mode \
             exposes the house exterior dropdown chain (Type → Size → CoreFixture) plus \
             per-fixture option lists and on/off checkboxes that drive the \
             HousingExteriorFixturePoint world clickable handles"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_modes_bar_and_button_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "BaseHouseEditorModesBarMixin",
        "HouseEditorModesBarMixin",
        "HouseEditorSubmodesBarMixin",
        "BaseHouseEditorModeButtonMixin",
        "HouseEditorModeButtonMixin",
        "HouseEditorSubmodeButtonMixin",
        "HouseEditorOLDSubmodeButtonMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("mode bar/button mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the umbrella ModeBar exposes \
             the 6 top-level mode buttons (HouseEditorModesBarMixin extends \
             BaseHouseEditorModesBarMixin), with a parallel SubmodesBar surface for \
             expert-decor + cleanup sub-modes (HouseEditorSubmodesBarMixin same parent). \
             ModeButton + SubmodeButton + the legacy OLDSubmodeButton variant all derive from \
             BaseHouseEditorModeButtonMixin via CreateFromMixins"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_storage_and_placed_decor_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "HouseEditorStorageButtonMixin",
        "HouseEditorStorageFrameMixin",
        "HouseEditorPlacedDecorListButtonMixin",
        "HouseEditorPlacedDecorListMixin",
        "HouseEditorPlacedDecorEntryMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("storage mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the StoragePanel side surface \
             surfaces the player's placed decor with HouseEditorStorageFrameMixin owning the \
             list, HouseEditorStorageButtonMixin driving the toggle, and the placed-decor list \
             with its own list mixin + per-row entry mixin + the toolbar button mixin"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_template_count_and_instruction_mixins(env: &WowLuaEnv) {
    load_house_editor(env);

    for mixin in [
        "HouseEditorInstructionsContainerMixin",
        "HouseEditorInstructionMixin",
        "HouseEditorBudgetCountMixin",
        "HouseEditorDecorCountMixin",
        "HouseEditorRoomCountMixin",
    ] {
        let exists: bool = env
            .eval(&format!("return type(_G['{mixin}']) == 'table'"))
            .expect("template count mixin existence query should succeed");
        assert!(
            exists,
            "Blizzard_HouseEditor must publish `_G['{mixin}']` — the Templates.lua publishes 5 \
             shared mixins consumed across modes: InstructionsContainer + Instruction wrap the \
             top-of-frame help text strip; BudgetCount / DecorCount / RoomCount drive the \
             corner counter widgets that show remaining placement budget + total decor count + \
             total room count"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_publishes_house_exterior_color_names_table(env: &WowLuaEnv) {
    load_house_editor(env);

    let exists: bool = env
        .eval("return type(HouseExteriorColorNames) == 'table'")
        .expect("HouseExteriorColorNames lookup should succeed");
    assert!(
        exists,
        "Blizzard_HouseEditor.lua must publish `HouseExteriorColorNames` as a `_G` table — \
         line 521 of Blizzard_HouseEditorExteriorOptionTemplates.lua declares the lookup table \
         that maps Enum-driven color IDs to localized display strings (consumed by \
         HouseExteriorOptionElementMixin to render the color label in the exterior fixture \
         dropdowns)"
    );
}
}

prefork_full_ui_case! {
fn blizzard_house_editor_house_editor_mode_enum_publishes_six_modes(env: &WowLuaEnv) {
    load_house_editor(env);

    for mode in [
        "BasicDecor",
        "Customize",
        "Cleanup",
        "Layout",
        "ExpertDecor",
        "ExteriorCustomization",
    ] {
        let exists: bool = env
            .eval(&format!(
                "return Enum.HouseEditorMode and Enum.HouseEditorMode['{mode}'] ~= nil"
            ))
            .expect("Enum.HouseEditorMode lookup should succeed");
        assert!(
            exists,
            "`Enum.HouseEditorMode.{mode}` must publish — Blizzard_HouseEditor.lua line 26-33 \
             builds modeFramesByMode keyed on these 6 enum values, and missing any entry would \
             leave the mode-frame dispatch table sparse and break OnActiveModeChanged routing. \
             The simulator publishes Enum.HouseEditorMode via \
             src/lua_api/globals/enum_data/missing_enums.lua line 6592"
        );
    }
}
}

prefork_full_ui_case! {
fn original_room_theme_menu_tracks_supplied_names(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local control = CreateFrame('Frame', nil, UIParent, 'HousingRoomComponentOptionTemplate')
        Mixin(control, HousingRoomComponentThemeMixin)
        local info = {type=Enum.HousingRoomComponentType.Wall, availableThemeSets={31}, currentThemeSet=31}
        for _, name in ipairs({'Oak beams', 'Stone arches'}) do
            A_Admin.SetHousingThemeNames(('{"31":"%s"}'):format(name))
            control:SetRoomComponentInfo(info)
            control.Dropdown:GenerateMenu()
            local found = false
            for _, row in control.Dropdown:GetMenuDescription():EnumerateElementDescriptions() do
                if MenuUtil.GetElementText(row) == name then
                    found = row:GetData().id == 31 and row:IsSelected()
                end
            end
            assert(found, 'original theme menu did not display supplied theme')
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_room_wallpaper_menu_tracks_supplied_catalog(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local control = CreateFrame('Frame', nil, UIParent, 'HousingRoomComponentOptionTemplate')
        Mixin(control, HousingRoomComponentWallpaperMixin)
        local kind = Enum.HousingRoomComponentType.Wall
        for _, id in ipairs({41, 52}) do
            local name = 'Wallpaper '..id
            A_Admin.SetHousingRoomWallpapers(kind, ('[{"roomComponentTextureRecID":%d,"name":"%s"}]'):format(id,name))
            control:SetRoomComponentInfo({type=kind, currentRoomComponentTextureRecID=id})
            assert(control:IsShown())
            control.Dropdown:GenerateMenu()
            local found = false
            for _, row in control.Dropdown:GetMenuDescription():EnumerateElementDescriptions() do
                if MenuUtil.GetElementText(row) == name then
                    found = row:GetData().roomComponentTextureRecID == id and row:IsSelected()
                end
            end
            assert(found, 'original wallpaper menu did not display supplied wallpaper')
        end
        A_Admin.SetHousingRoomWallpapers(kind, '[]')
        control:SetRoomComponentInfo({type=kind})
        assert(not control:IsShown())
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_ceiling_option_tracks_supplied_variant_support(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local control = CreateFromMixins(HousingRoomComponentCeilingTypeMixin)
        local kind = Enum.HousingRoomComponentType.Ceiling
        local variant = Enum.HousingRoomComponentCeilingType.Vaulted
        for _, id in ipairs({31, 47}) do
            local other = id == 31 and 47 or 31
            A_Admin.SetHousingRoomVariantSupport(id, variant, true)
            assert(control:GetSupportsComponent({type=kind, componentID=id}), 'original ceiling option did not honor supported variant')
            assert(not control:GetSupportsComponent({type=kind, componentID=other}))
            A_Admin.SetHousingRoomVariantSupport(id, variant, false)
            assert(not control:GetSupportsComponent({type=kind, componentID=id}))
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_editor_button_tracks_preview_mode_restriction(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local mode = Enum.HouseEditorMode.BasicDecor
        local button = CreateFrame('Button', nil, UIParent)
        Mixin(button, HouseEditorModeButtonMixin)
        button.editorMode = mode
        button.modeName = 'Basic'
        A_Admin.SetHouseEditorModeAvailability(mode, Enum.HousingResult.Success)
        A_Admin.SetHousingPreviewModeDisabled(mode, true)
        local enabled, reason = button:CheckEnabled()
        assert(not enabled and reason == HOUSING_PREVIEW_DECOR_UNSUPPORTED_MODE, 'original button did not reject preview mode')
        A_Admin.SetHousingPreviewModeDisabled(mode, false)
        assert(button:CheckEnabled(), 'original button did not allow cleared mode')
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_dye_pane_tracks_supplied_removal_count(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local pane = CreateFrame('Frame', nil, UIParent, 'HousingDyePaneTemplate')
        local decor = {decorGUID='Decor-Selection-1001', dyeSlots={}}
        for _, count in ipairs({2, 5, 0}) do
            A_Admin.SetHousingDyeRemovalCount(count)
            pane:SetDecorInfo(decor)
            local expected = count == 0 and '' or HOUSING_DECOR_CUSTOMIZATION_REMOVE_DYE_WARNING:format(count):gsub('|4(.-):(.-);', '%2')
            assert(pane.DyeRemoveWarning:GetText() == expected, 'original dye removal warning did not match supplied count')
            assert(pane:HasAnyChanges() == (count > 0))
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_basic_mode_escape_tracks_exterior_selection(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        local mode = CreateFromMixins(HouseEditorBasicDecorModeMixin)
        C_HousingBasicMode.CancelActiveEditing()
        assert(not C_HousingBasicMode.IsDecorSelected() and not C_HousingBasicMode.IsPlacingNewDecor())
        A_Admin.SetHousingBasicExteriorSelected(true)
        assert(mode:TryHandleEscape(), 'original escape did not handle exterior selection')
        A_Admin.SetHousingBasicExteriorSelected(false)
        assert(not mode:TryHandleEscape(), 'original escape consumed without selection')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
fn seed_lane_dyes(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_dye_color::DyeColorRecord;
    let mut sim = env.state().borrow_mut();
    sim.dye_colors.categories.insert(17, "Warm".into());
    for (id, item) in [(51, 600001), (52, 600002)] {
        sim.dye_colors.colors.insert(
            id,
            DyeColorRecord {
                category_id: 17,
                name: format!("Dye {id}"),
                sort_order: id,
                swatch_start: [0.2, 0.4, 0.6],
                swatch_end: [0.8, 0.6, 0.4],
                item_id: Some(item),
            },
        );
    }
}

prefork_full_ui_case! {
fn original_dye_pane_tracks_supplied_preview_dyes(env: &WowLuaEnv) {
    load_house_editor(env);
    seed_lane_dyes(env);
    env.exec(r#"
        local pane = CreateFrame('Frame', nil, UIParent, 'HousingDyePaneTemplate')
        for _, pair in ipairs({{51,600001},{52,600002}}) do
            A_Admin.SetHousingPreviewDyes(('[{"dyeSlotID":1,"dyeColorID":%d}]'):format(pair[1]))
            local info = pane:GetPreviewDyeInfos()
            assert(#info == 1 and info[1].itemID == pair[2], 'original pane did not project preview dye item')
        end
        A_Admin.SetHousingPreviewDyes('[]')
        assert(#pane:GetPreviewDyeInfos() == 0)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_dye_popout_tracks_supplied_recent_dyes(env: &WowLuaEnv) {
    load_house_editor(env);
    seed_lane_dyes(env);
    env.exec(r#"
        local popout = CreateFrame('Frame', nil, UIParent, 'HousingDecorDyeSlotPopoutTemplate')
        for _, id in ipairs({51,52}) do
            A_Admin.SetHousingRecentDyes(('['..id..']'))
            popout:SetDyeSlotInfo({dyeColorID=id})
            local found = false
            for swatch in popout.recentSwatchPool:EnumerateActive() do
                found = swatch.dyeColorInfo.ID == id and swatch.isSelected and swatch:IsShown()
            end
            assert(found and popout.DyeSlotScrollBox.Contents.RecentlyUsedFrame:IsShown(), 'original recent dye swatch did not match supplied ID')
        end
        A_Admin.SetHousingRecentDyes('[]')
        popout:SetDyeSlotInfo({dyeColorID=51})
        assert(not popout.DyeSlotScrollBox.Contents.RecentlyUsedFrame:IsShown())
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_door_choice_tracks_supplied_attachment(env: &WowLuaEnv) {
    load_house_editor(env);
    seed_door_choice(env);
    env.exec(r#"
        local choice = CreateFromMixins(HouseExteriorOptionElementMixin)
        choice.choiceData = {fixtureID=302, typeID=Enum.HousingFixtureType.Door}
        A_Admin.SetHousingDoorHasAttachedDecor(true)
        choice:OnClick()
        assert(StaticPopup_FindVisible('HOUSING_FIXTURE_DECOR_ACTION_CONFIRM'), 'original choice did not request attachment confirmation')
        StaticPopup_Hide('HOUSING_FIXTURE_DECOR_ACTION_CONFIRM')
        A_Admin.SetHousingDoorHasAttachedDecor(false)
        choice:OnClick()
        assert(not StaticPopup_FindVisible('HOUSING_FIXTURE_DECOR_ACTION_CONFIRM'), 'original choice showed unnecessary confirmation')
        assert(C_HouseExterior.GetSelectedFixturePointInfo().selectedFixtureID == 302)
    "#).unwrap();
}
}

fn seed_door_choice(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_housing::exterior::{ExteriorFixtureOption, ExteriorFixturePoint};
    let mut sim = env.state().borrow_mut();
    sim.housing.inside_owned_plot = true;
    sim.housing.active_house_editor_mode = 6;
    sim.housing.exterior.selected_fixture_point = Some(ExteriorFixturePoint {
        owner_hash: 11,
        selected_fixture_id: Some(301),
        can_remove: true,
        options: vec![ExteriorFixtureOption {
            id: 302,
            name: "Door".into(),
            type_id: 11,
            type_name: "Door".into(),
            is_locked: false,
            is_invalid: false,
            reason: String::new(),
            color_id: 0,
        }],
    });
}

prefork_full_ui_case! {
fn original_decor_budget_count_tracks_owned_location(env: &WowLuaEnv) {
    load_house_editor(env);
    for (inside, spent, max) in [(true, 37, 119), (false, 83, 201)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.housing.inside_owned_house = inside;
            sim.housing.inside_owned_plot = !inside;
            sim.housing.spent_pet_placement_budget = Some(1);
            sim.housing.max_pet_placement_budget = Some(3);
        }
        env.exec(&format!(r#"
            A_Admin.SetHousingDecorPlacementBudgets(119, 37, 201, 83)
            local count = HouseEditorFrame.CustomizeModeFrame.DecorCount
            count:UpdateCount()
            assert(count.Text:GetText() == HOUSING_DECOR_PLACED_COUNT_FMT:format({spent}, {max}), 'original decor count did not reflect owned location budget')
            assert(C_HousingDecor.HasMaxPlacementBudget())
        "#)).unwrap();
    }
    env.state().borrow_mut().housing.inside_owned_plot = false;
    env.exec(r#"
        local absent = GetCVarBool('loadDeprecationFallbacks') and 0 or nil
        assert(C_HousingDecor.GetMaxPlacementBudget() == absent)
        assert(C_HousingDecor.GetSpentPlacementBudget() == absent)
        assert(not C_HousingDecor.HasMaxPlacementBudget())
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_customize_mode_shows_exterior_hover(env: &WowLuaEnv) {
    load_house_editor(env);
    for hovered in [false, true] {
        env.exec(&format!(r#"
            A_Admin.SetHousingExteriorHovered({hovered})
            local mode = HouseEditorFrame.CustomizeModeFrame
            GameTooltip:Hide()
            mode:BaseOnShow()
            assert((GameTooltip:IsShown() and GameTooltip:GetOwner() == mode) == {hovered}, 'original customize mode did not reflect exterior hover')
        "#)).unwrap();
    }
}
}

prefork_full_ui_case! {
fn original_exterior_mode_shows_fixture_hover(env: &WowLuaEnv) {
    load_addon(&env.loader_env(), &blizzard_ui_dir().join("Blizzard_CustomizationUI/Blizzard_CustomizationUI.toc")).unwrap();
    load_house_editor(env);
    for hovered in [false, true] {
        env.exec(&format!(r#"
            A_Admin.SetHousingFixtureHovered({hovered})
            local mode = HouseEditorFrame.ExteriorCustomizationModeFrame
            GameTooltip:Hide()
            mode:OnShow()
            assert((GameTooltip:IsShown() and GameTooltip:GetOwner() == mode) == {hovered}, 'original exterior mode did not reflect fixture hover')
            mode:OnHide()
        "#)).unwrap();
    }
}
}

fn room_component_json(kind: i32, component_id: i32, door: i32, ceiling: i32) -> String {
    format!(
        r#"{{"roomGUID":"Room-{component_id}","type":{kind},"componentID":{component_id},"canBeCustomized":true,"availableThemeSets":[],"ceilingType":{ceiling},"doorType":{door}}}"#
    )
}

fn room_component_fixture(env: &WowLuaEnv, kind: &str, id: i32) -> String {
    let (kind, door, ceiling): (i32, i32, i32) = env.eval(&format!("return Enum.HousingRoomComponentType.{kind}, Enum.HousingRoomComponentDoorType.None, Enum.HousingRoomComponentCeilingType.Flat")).unwrap();
    room_component_json(kind, id, door, ceiling)
}

prefork_full_ui_case! {
fn original_room_hover_projects_component_tooltip(env: &WowLuaEnv) {
    load_house_editor(env);
    for (kind, id, label) in [("Wall", 31, "HOUSING_DECOR_CUSTOMIZATION_LABEL_WALL"), ("Floor", 47, "HOUSING_DECOR_CUSTOMIZATION_LABEL_FLOOR")] {
        let json = room_component_fixture(env, kind, id);
        env.exec(&format!(r#"
            A_Admin.SetHousingHoveredRoomComponent([=[{json}]=])
            local mode = HouseEditorFrame.CustomizeModeFrame
            GameTooltip:Hide()
            mode:BaseOnShow()
            assert(GameTooltip:IsShown() and GameTooltip:GetOwner() == mode, 'original hover did not show tooltip')
            assert(GameTooltipTextLeft1:GetText() == {label}, 'original hover displayed wrong component label')
            A_Admin.SetHousingHoveredRoomComponent('null')
            GameTooltip:Hide()
            mode:BaseOnShow()
            assert(not GameTooltip:IsShown())
        "#)).unwrap();
    }
}
}

prefork_full_ui_case! {
fn original_room_selection_projects_component_pane(env: &WowLuaEnv) {
    load_house_editor(env);
    for (kind, id, label) in [("Wall",31,"HOUSING_DECOR_CUSTOMIZATION_OPTIONS_LABEL_WALL"), ("Floor",47,"HOUSING_DECOR_CUSTOMIZATION_OPTIONS_LABEL_FLOOR")] {
        let json = room_component_fixture(env, kind, id);
        env.exec(&format!(r#"
            A_Admin.SetHousingSelectedRoomComponent([=[{json}]=])
            local mode = HouseEditorFrame.CustomizeModeFrame
            mode:ShowSelectedRoomComponentInfo()
            local pane = mode.RoomComponentCustomizationsPane
            assert(pane:IsShown() and pane.HeaderLabel:GetText() == {label}, 'original pane did not reflect selected room')
            assert(pane.componentID == {id} and C_HousingCustomizeMode.IsRoomComponentSelected())
            A_Admin.SetHousingSelectedRoomComponent('null')
            mode:ShowSelectedRoomComponentInfo()
            assert(not pane:IsShown() and not C_HousingCustomizeMode.IsRoomComponentSelected())
        "#)).unwrap();
    }
}
}

prefork_full_ui_case! {
fn original_room_pane_hide_clears_selection(env: &WowLuaEnv) {
    load_house_editor(env);
    for (kind, id) in [("Wall", 31), ("Floor", 47)] {
        let json = room_component_fixture(env, kind, id);
        env.exec(&format!(r#"
            A_Admin.SetHousingSelectedRoomComponent([=[{json}]=])
            A_Admin.SetHousingHoveredRoomComponent([=[{json}]=])
            local pane = HouseEditorFrame.CustomizeModeFrame.RoomComponentCustomizationsPane
            pane:Show()
            assert(C_HousingCustomizeMode.IsRoomComponentSelected(), 'selection must exist before hiding')
            pane:OnHide()
            assert(not C_HousingCustomizeMode.IsRoomComponentSelected(), 'original hide did not clear selection')
            assert(C_HousingCustomizeMode.GetSelectedRoomComponentInfo() == nil)
            assert(C_HousingCustomizeMode.GetHoveredRoomComponentInfo().componentID == {id})
        "#)).unwrap();
    }
}
}

prefork_full_ui_case! {
fn original_room_tooltip_tracks_supplied_selection(env: &WowLuaEnv) {
    load_house_editor(env);
    for (id, other) in [(41, 62), (62, 41)] {
        let json = room_component_fixture(env, "Wall", id);
        env.exec(&format!(r#"
            A_Admin.SetHousingSelectedRoomComponent([=[{json}]=])
            local mode = HouseEditorFrame.CustomizeModeFrame
            local kind = Enum.HousingRoomComponentType.Wall
            local room = 'Room-{id}'
            mode:ShowRoomComponentTooltip({{type=kind,componentID={id},roomGUID=room,canBeCustomized=true}})
            assert(GameTooltipTextLeft2:GetText() == HOUSING_CUSTOMIZE_DECOR_SELECTED_TOOLTIP, 'original room tooltip did not reflect supplied selection')
            mode:ShowRoomComponentTooltip({{type=kind,componentID={other},roomGUID=room,canBeCustomized=true}})
            assert(GameTooltipTextLeft2:GetText() == HOUSING_CUSTOMIZE_DECOR_HOVER_TOOLTIP)
            assert(C_HousingCustomizeMode.IsRoomComponentSelected())
        "#)).unwrap();
    }
    env.exec(r#"
        C_HousingCustomizeMode.ClearTargetRoomComponent()
        assert(not C_HousingCustomizeMode.IsRoomComponentSelected())
        assert(C_HousingCustomizeMode.GetSelectedRoomComponentInfo() == nil)
    "#).unwrap();
}
}

fn setup_room_menu(env: &WowLuaEnv) {
    load_house_editor(env);
    env.exec(r#"
        function LaneRoomMenu(mixin, kind, fields)
            local json = ('{"roomGUID":"Room-50","type":%d,"componentID":50,"canBeCustomized":true,"ceilingType":0,"doorType":0,%s}'):format(kind,fields)
            A_Admin.SetHousingSelectedRoomComponent(json)
            local control = CreateFrame('Frame', nil, UIParent, 'HousingRoomComponentOptionTemplate')
            Mixin(control, mixin)
            control:SetRoomComponentInfo(C_HousingCustomizeMode.GetSelectedRoomComponentInfo())
            assert(control:IsShown())
            control.Dropdown:GenerateMenu()
            return control
        end
        function LanePickRoomOption(control, value, key)
            for _, row in control.Dropdown:GetMenuDescription():EnumerateElementDescriptions() do
                local data = row:GetData()
                if (key and type(data)=='table' and data[key] == value) or (not key and data == value) then
                    assert(not row:IsSelected(), 'option should not already be selected')
                    row:Pick(MenuInputContext.MouseButton, 'LeftButton')
                    return
                end
            end
            error('original menu option not found')
        end
    "#).unwrap();
}

prefork_full_ui_case! {
fn original_room_theme_menu_applies_selected_theme(env: &WowLuaEnv) {
    setup_room_menu(env);
    env.exec(r#"
        A_Admin.SetHousingThemeNames('{"31":"Oak","47":"Stone"}')
        local kind = Enum.HousingRoomComponentType.Wall
        for _, pair in ipairs({{31,47},{47,31}}) do
            local control = LaneRoomMenu(HousingRoomComponentThemeMixin, kind,
                ('"availableThemeSets":[31,47],"currentThemeSet":%d'):format(pair[1]))
            LanePickRoomOption(control,pair[2],'id')
            assert(C_HousingCustomizeMode.GetSelectedRoomComponentInfo().currentThemeSet == pair[2],
                'original theme choice did not change selected room theme')
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_room_wallpaper_menu_applies_selected_texture(env: &WowLuaEnv) {
    setup_room_menu(env);
    env.exec(r#"
        local kind = Enum.HousingRoomComponentType.Wall
        A_Admin.SetHousingRoomWallpapers(kind,'[{"roomComponentTextureRecID":31,"name":"Oak"},{"roomComponentTextureRecID":47,"name":"Stone"}]')
        for _, pair in ipairs({{31,47},{47,31}}) do
            local control = LaneRoomMenu(HousingRoomComponentWallpaperMixin, kind,
                ('"availableThemeSets":[],"currentRoomComponentTextureRecID":%d'):format(pair[1]))
            LanePickRoomOption(control,pair[2],'roomComponentTextureRecID')
            assert(C_HousingCustomizeMode.GetSelectedRoomComponentInfo().currentRoomComponentTextureRecID == pair[2],
                'original wallpaper choice did not change selected room texture')
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_room_ceiling_menu_applies_selected_variant(env: &WowLuaEnv) {
    setup_room_menu(env);
    env.exec(r#"
        local kind = Enum.HousingRoomComponentType.Ceiling
        local types = Enum.HousingRoomComponentCeilingType
        A_Admin.SetHousingRoomVariantSupport(50,types.Vaulted,true)
        local control = LaneRoomMenu(HousingRoomComponentCeilingTypeMixin,kind,'"availableThemeSets":[]')
        for _, target in ipairs({types.Vaulted,types.Flat}) do
            LanePickRoomOption(control,target)
            local info = C_HousingCustomizeMode.GetSelectedRoomComponentInfo()
            assert(info.ceilingType == target,'original ceiling choice did not change selected room ceiling')
            control:SetRoomComponentInfo(info)
            control.Dropdown:GenerateMenu()
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_room_pane_buttons_change_the_whole_room(env: &WowLuaEnv) {
    load_house_editor(env);
    env.state().borrow_mut().housing.active_house_editor_mode = 4;
    env.exec(r#"
        local component = '{"roomGUID":"Room-50","type":%d,"componentID":%d,"canBeCustomized":true,"ceilingType":0,'
            .. '"doorType":0,"availableThemeSets":[31,47],"currentThemeSet":%d,"currentRoomComponentTextureRecID":%d}'
        local wall = Enum.HousingRoomComponentType.Wall
        A_Admin.SetHousingSelectedRoomComponent(component:format(wall, 50, 47, 7))
        A_Admin.SetHousingHoveredRoomComponent(component:format(wall, 51, 31, 6))
        local mode = HouseEditorFrame.CustomizeModeFrame
        mode:ShowSelectedRoomComponentInfo()
        local pane = mode.RoomComponentCustomizationsPane
        assert(pane.ApplyThemeToRoomButton:IsShown() and pane.ApplyWallpaperToAllWallsButton:IsShown())
        pane.ApplyThemeToRoomButton:Click()
        pane.ApplyWallpaperToAllWallsButton:Click()
    "#).unwrap();
    env.process_timers().unwrap();
    env.exec(r#"
        local other = C_HousingCustomizeMode.GetHoveredRoomComponentInfo()
        assert(other.componentID == 51 and other.currentThemeSet == 47, 'the theme button did not change the room')
        assert(other.currentRoomComponentTextureRecID == 7, 'the wallpaper button did not change the other wall')
    "#).unwrap();
}
}

const PLACED_DECOR_LIST_FIXTURE: &str = r#"
    local list = CreateFrame('Frame', nil, UIParent, 'HouseEditorPlacedDecorListTemplate')
    list:SetPoint('CENTER')
    list:Hide()
    list:Show()
    list:UpdateData()
    A_Admin.SetManualClock(GetTime())
    A_Admin.AdvanceTime(0.1)
    local function row(guid)
        for _, frame in list.ScrollBox:EnumerateFrames() do
            if frame.decorGUID == guid then return frame end
        end
        error('missing placed decor row: '..guid)
    end
    local chair = row('Decor-Selection-1001')
    local lamp = row('Decor-Selection-2001')
"#;

fn exercise_placed_decor_list(env: &WowLuaEnv, script: &str) {
    load_house_editor(env);
    crate::common::placed_decor::place_chair_and_lamp(env, None);
    env.state().borrow_mut().housing.active_house_editor_mode = 2;
    env.exec(&format!("{PLACED_DECOR_LIST_FIXTURE}\n{script}"))
        .unwrap();
}

prefork_full_ui_case! {
fn original_placed_decor_list_selection_refreshes_rows(env: &WowLuaEnv) {
    exercise_placed_decor_list(env, r#"
        chair:Click('LeftButton')
        assert(chair.isSelected and not lamp.isSelected, 'chair selection did not refresh original rows')
        lamp:Click('LeftButton')
        assert(lamp.isSelected and not chair.isSelected, 'lamp selection did not refresh original rows')
        lamp:Click('LeftButton')
        assert(not lamp.isSelected, 'deselection did not refresh original row')
    "#);
}
}

prefork_full_ui_case! {
fn original_placed_decor_list_hover_refreshes_rows(env: &WowLuaEnv) {
    exercise_placed_decor_list(env, r#"
        for _, target in ipairs({chair, lamp}) do
            target:OnEnter()
            assert(target.isHovered and target.HighlightBGTex:GetAlpha() > 0, 'hover did not highlight original row')
            target:OnLeave()
            assert(not target.isHovered and target.HighlightBGTex:GetAlpha() == 0, 'leave did not clear original row')
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_placed_decor_list_removal_updates_rows(env: &WowLuaEnv) {
    exercise_placed_decor_list(env, r#"
        local function remove(target, remaining)
            target:Click('RightButton')
            local menu = assert(Menu.GetManager():GetOpenMenu())
            local button
            for _, child in ipairs({menu:GetChildren()}) do
                if child.fontString and child.fontString:GetText() == HOUSING_DECOR_REMOVE_INSTRUCTION then
                    button = child; break
                end
            end
            assert(button, 'missing original removal menu button'):Click('LeftButton')
            assert(list.ScrollBox:GetDataProvider():GetSize() == remaining, 'original removal did not update list')
        end
        remove(chair, 1)
        remove(row('Decor-Selection-2001'), 0)
    "#);
}
}
