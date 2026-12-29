//! Shared fixtures for the Load-on-Demand panel-loading test binaries.
//!
//! Originally lived inline in `tests/test_showuipanel_lod.rs`; pulled out so
//! the panel test surface can be split across multiple test binaries (panel
//! loaders, Player Spells diagnostics, harness-coverage) without
//! copy-pasting setup. `setup_env`, the harness installers, and the
//! `player_spells_panel_debug_snapshot` helpers are all preserved exactly
//! as they ran from the single-file form.

use std::path::PathBuf;
use wow_ui_sim::lua_api::WowLuaEnv;

pub use super::blizzard_addon_harness::blizzard_ui_dir;

/// Required panel roots; discovery orders these and their dependencies.
pub const PANEL_ADDONS: &[&str] = &[
    "Blizzard_SharedXMLBase",
    "Blizzard_Colors",
    "Blizzard_SharedXML",
    "Blizzard_SharedXMLGame",
    "Blizzard_UIPanelTemplates",
    "Blizzard_FrameXMLBase",
    "Blizzard_FrameEffects",
    "Blizzard_LoadLocale",
    "Blizzard_Fonts_Shared",
    "Blizzard_HelpPlate",
    "Blizzard_GuildControlUI",
    "Blizzard_TimerunningUtil",
    "Blizzard_GameMenuEsc",
    "Blizzard_Menu",
    "Blizzard_ChatFrameBase",
    "Blizzard_ChatFrame",
    "Blizzard_FrameXMLUtil",
    "Blizzard_Communities",
    "Blizzard_AccessibilityTemplates",
    "Blizzard_ObjectAPI",
    "Blizzard_UIParent",
    "Blizzard_TextStatusBar",
    "Blizzard_MoneyFrame",
    "Blizzard_POIButton",
    "Blizzard_Flyout",
    "Blizzard_StoreUI",
    "Blizzard_MicroMenu",
    "Blizzard_ManagedFrameSystem",
    "Blizzard_UIParentUtil",
    "Blizzard_EditMode",
    "Blizzard_GarrisonBase",
    "Blizzard_GameTooltip",
    "Blizzard_UIParentPanelManager",
    "Blizzard_Settings_Shared",
    "Blizzard_SettingsDefinitions_Shared",
    "Blizzard_SettingsDefinitions_Frame",
    "Blizzard_FrameXML",
    "Blizzard_StaticPopup",
    "Blizzard_TimeManager",
    "Blizzard_ItemButton",
    "Blizzard_QuickKeybind",
    "Blizzard_UIPanels_Game",
    // Its OnLoad sets the parent of QuestMapFrame, which quest and world-entry events need.
    "Blizzard_WorldMap",
    "Blizzard_PingUI",
    "Blizzard_ActionBar",
    #[cfg(feature = "client-wowforever")]
    "Blizzard_MainMenuBarBagButtons",
    "Blizzard_ColorPickerFrame",
    // UnitFrame's secure aura consumer relies on this implicit startup root.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    "Blizzard_AuraContainer",
    "Blizzard_UnitFrame",
    "Blizzard_TokenUI",
    // The eager secure token UI publishes the dialog query used by the LoD auction frame.
    #[cfg(feature = "client-wowforever")]
    "Blizzard_WowTokenUI",
    "Blizzard_Minimap",
    // Forever EditModeSystemTemplates.lua:2467 reaches QueueStatusButton
    // during action-bar transitions; QueueStatusFrame.toc is an eager root.
    #[cfg(feature = "client-wowforever")]
    "Blizzard_QueueStatusFrame",
];

/// The eager CatalogShop of Retail and PTR owns the interface read by ShowUIPanel
/// (UIParentPanelManager.lua:200). The pinned Game TOC declares SharedXML (already loaded), SharedUtil and
/// SharedTemplates; Glue-only dependencies do not belong in this fixture.
pub fn load_retail_catalog_shop(env: &WowLuaEnv, ui: &std::path::Path) {
    if !wow_ui_sim::client_profile::ACTIVE.uses_retail_model() {
        return;
    }
    for name in [
        "Blizzard_CatalogShopSharedUtil",
        "Blizzard_CatalogShopSharedTemplates",
        "Blizzard_CatalogShop",
    ] {
        crate::common::load_required_blizzard_addon(env, ui, name);
    }
    env.exec(
        r#"
        for _, name in ipairs({"IsShown", "SetShown"}) do
            local info = debug.getinfo(CatalogShopInboundInterface[name], "S")
            assert(info and info.source:find(
                "Blizzard_CatalogShop/Blizzard_CatalogShop_Inbound.lua", 1, true),
                "panel fixture requires original eager CatalogShop owner: " .. name)
        end
        "#,
    )
    .expect("Retail panel fixture must load original CatalogShop inbound publisher");
}

/// Original startup publishers needed by panel callers outside the LoD UI.
pub fn load_panel_startup_publishers(env: &WowLuaEnv, ui: &std::path::Path) {
    load_retail_catalog_shop(env, ui);
    crate::common::load_blizzard_addon_bootstrap(
        env,
        ui,
        "Blizzard_AchievementUI",
        "Blizzard_AchievementUI_Bootstrap.lua",
    );
}

/// INFERRED eager root: native CharacterFrame hides TokenFrame on every tab switch.
/// TokenUI has no LoadOnDemand directive in the native inventory.
pub fn load_wrath_panel_core(env: &WowLuaEnv) {
    crate::common::load_profile_framexml(env);
    env.exec("TokenFrame_LoadUI(); assert(TokenFrame, 'native eager TokenUI should load')")
        .expect("native core and eager currency panel dependency");
}

pub fn setup_env() -> WowLuaEnv {
    setup_env_with_inputs(|_| {})
}

/// Supply host state or pass-through observers before Blizzard captures APIs.
pub fn setup_env_with_inputs(supply: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    supply(&env);
    env.set_screen_size(1024.0, 768.0);

    seed_addon_search_paths(&env);
    if cfg!(feature = "client-wrath") {
        load_wrath_panel_core(&env);
        env.apply_post_load_workarounds();
        fire_startup_events(&env);
        return env;
    }

    let ui = blizzard_ui_dir();
    load_panel_addons(&env);
    crate::common::load_click_binding_bootstrap(&env, &ui);
    for (addon, file) in [
        ("Blizzard_MacroUI", "Blizzard_MacroUI_Bootstrap.lua"),
        (
            "Blizzard_CooldownBroadcaster",
            "Blizzard_CooldownBroadcaster_Bootstrap.lua",
        ),
    ] {
        crate::common::load_listed_addon_bootstrap(&env, &ui, addon, file);
    }
    install_lua_harness_stubs(&env);

    env.apply_post_load_workarounds();
    fire_startup_events(&env);
    env
}

pub fn seed_addon_search_paths(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.addon_base_paths = vec![blizzard_ui_dir()];
}

pub fn load_panel_addons(env: &WowLuaEnv) {
    if crate::common::load_classic_game_startup_inventory(env) {
        return;
    }

    let ui = blizzard_ui_dir();
    let addons = wow_ui_sim::loader::discover_blizzard_addon_closure_for_screen_with_overrides(
        &ui,
        wow_ui_sim::screen::ScreenKind::Game,
        PANEL_ADDONS,
        &[],
    );
    for root in PANEL_ADDONS {
        assert!(
            addons.iter().any(|(name, _)| name == root),
            "required panel addon `{root}` has no eligible Game TOC under {}",
            ui.display(),
        );
    }
    super::blizzard_addon_harness::load_discovered_blizzard_addons_into_env(env, addons);
    // ContainerFrame.lua:2174-2177 creates BackpackTokenFrame when TokenUI's
    // completion event arrives; 9b601ab361 removed the Retail repair.
    crate::common::fire_original_addon_loaded(env, "Blizzard_TokenUI");
    crate::common::load_startup_addon_bootstrap(env, &ui, "Blizzard_PlayerSpells");
    load_panel_startup_publishers(env, &ui);
}

pub fn install_lua_harness_stubs(env: &WowLuaEnv) {
    install_load_addon_with_error_handling_seam(env);
    install_action_button_util_stub(env);
    install_multi_action_bar_grid_stubs(env);
}

/// Intercept only the current `LoadAddOnWithErrorHandling` path that the
/// Cooldown Broadcaster bootstrap publisher calls. The real helper keeps its
/// failure table private, so this fixture records the same one-failure-per-addon
/// bookkeeping in an observable table while leaving every other addon call alone.
pub fn install_load_addon_with_error_handling_seam(env: &WowLuaEnv) {
    env.exec(
        r#"
        __test_load_addon_with_error_handling_failures =
            __test_load_addon_with_error_handling_failures or {}
        __test_skipped_addon_loads = __test_skipped_addon_loads or {}
        if __test_skip_cooldown_broadcaster_load == nil then
            __test_skip_cooldown_broadcaster_load = true
        end

        if type(LoadAddOnWithErrorHandling) == "function"
            and not __test_original_load_addon_with_error_handling then
            __test_original_load_addon_with_error_handling = LoadAddOnWithErrorHandling
            LoadAddOnWithErrorHandling = function(name)
                if name == "Blizzard_CooldownBroadcaster"
                    and __test_skip_cooldown_broadcaster_load then
                    if not __test_skipped_addon_loads[name] then
                        __test_skipped_addon_loads[name] = true
                        __test_load_addon_with_error_handling_failures[
                            #__test_load_addon_with_error_handling_failures + 1
                        ] = { name = name, reason = "DISABLED_FOR_TESTS" }
                    end
                    return false
                end
                return __test_original_load_addon_with_error_handling(name)
            end
        end
        "#,
    )
    .expect("failed to install LoadAddOnWithErrorHandling harness seam");
}

/// Install the `ActionButtonUtil` namespace used by `Blizzard_SpellSearch`
/// (`SpellSearchUtil.GetActionBarStatusFor*`) and the talent / spellbook
/// item templates. The fixture loads `Blizzard_ActionBar` and
/// `Blizzard_UnitFrame` for CharacterFrame dependencies, while this harness
/// keeps the three ActionButtonUtil status probes deterministic and overridable.
/// The fixture:
///
/// * publishes the `ActionBarActionStatus` enum literal Blizzard addons
///   key off (NotMissing / MissingFromAllBars / OnInactiveBonusBar /
///   OnDisabledActionBar);
/// * defaults the three `GetActionBarStatusFor{Spell,PetAction,Flyout}`
///   probes to `NotMissing` (matches the previous stub — keeps every
///   currently-passing test passing);
/// * exposes a per-id override table per probe
///   (`__test_action_bar_status_for_spell` / `_pet_action` / `_flyout`)
///   so tests that *want* to drive the `MissingFromAllBars` /
///   `OnInactiveBonusBar` / `OnDisabledActionBar` branches in
///   `SpellSearchUtil` can do so by writing a single Lua line before
///   invoking the panel.
pub fn install_action_button_util_stub(env: &WowLuaEnv) {
    env.exec(
        r#"
        ActionButtonUtil = ActionButtonUtil or {}
        ActionButtonUtil.ActionBarActionStatus = ActionButtonUtil.ActionBarActionStatus or {
            NotMissing = 1,
            MissingFromAllBars = 2,
            OnInactiveBonusBar = 3,
            OnDisabledActionBar = 4,
        }

        __test_action_bar_status_for_spell = {}
        __test_action_bar_status_for_pet_action = {}
        __test_action_bar_status_for_flyout = {}

        function ActionButtonUtil.GetActionBarStatusForSpell(spellID)
            local override = spellID and __test_action_bar_status_for_spell[spellID]
            return override or ActionButtonUtil.ActionBarActionStatus.NotMissing
        end

        function ActionButtonUtil.GetActionBarStatusForPetAction(petActionID)
            local override = petActionID and __test_action_bar_status_for_pet_action[petActionID]
            return override or ActionButtonUtil.ActionBarActionStatus.NotMissing
        end

        function ActionButtonUtil.GetActionBarStatusForFlyout(flyoutActionID)
            local override = flyoutActionID and __test_action_bar_status_for_flyout[flyoutActionID]
            return override or ActionButtonUtil.ActionBarActionStatus.NotMissing
        end
        "#,
    )
    .expect("failed to install ActionButtonUtil harness stub");
}

fn install_multi_action_bar_grid_stubs(env: &WowLuaEnv) {
    env.exec(
        r#"
        if type(MultiActionBar_ShowAllGrids) ~= "function" then
            function MultiActionBar_ShowAllGrids()
            end
        end
        if type(MultiActionBar_HideAllGrids) ~= "function" then
            function MultiActionBar_HideAllGrids()
            end
        end
        "#,
    )
    .expect("failed to install multi action bar grid harness stubs");
}

pub fn fire_startup_events(env: &WowLuaEnv) {
    crate::common::fire_login_events(env);
    super::fire_player_entering_world(env, true, false);
    for event in [
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
    ] {
        let _ = env.fire_event(event);
    }
}

/// Load the addons that the application loads at startup, in its order. No TOC declares
/// Blizzard_StatusTrayManager, Blizzard_AuraContainer or Blizzard_MainMenuBarBagButtons
/// as a dependency, so hand-written lists and dependency closures miss them.
pub fn load_panel_ui(env: &WowLuaEnv) {
    if cfg!(feature = "client-wrath") {
        load_wrath_panel_core(env);
    } else {
        crate::common::load_game_startup_inventory(env);
    }
}

/// Start the panel UI. Retail and Forever must start without Lua errors.
pub fn start_panel_ui(env: &WowLuaEnv) {
    load_panel_ui(env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    fire_startup_events(env);
    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        let errors = recorded_lua_errors(env);
        assert!(errors.is_empty(), "panel startup errors: {errors:#?}");
    }
}

pub fn started_panel_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    seed_addon_search_paths(&env);
    start_panel_ui(&env);
    env
}

pub fn clear_recorded_lua_errors(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.lua_errors.clear();
    state.lua_error_records.clear();
    state.lua_error_counts.clear();
}

pub fn recorded_lua_errors(env: &WowLuaEnv) -> Vec<String> {
    env.state().borrow().lua_errors.clone()
}

pub fn player_spells_panel_debug_snapshot(env: &WowLuaEnv) -> String {
    if let Some(missing) = player_spells_frame_missing_marker(env) {
        return missing;
    }
    [
        player_spells_panel_settings_section(env),
        player_spells_subframe_names_section(env),
        player_spells_missing_onload_methods_section(env),
        player_spells_callback_invocation_section(env),
    ]
    .join("\n")
}

/// `Some("player_spells_frame=nil")` if the frame doesn't exist (matches
/// the original snapshot's nil-marker line); `None` otherwise so the
/// caller proceeds with the per-aspect probes.
fn player_spells_frame_missing_marker(env: &WowLuaEnv) -> Option<String> {
    let exists: bool = env.eval("return PlayerSpellsFrame ~= nil").unwrap_or(false);
    (!exists).then(|| "player_spells_frame=nil".to_string())
}

fn player_spells_panel_settings_section(env: &WowLuaEnv) -> String {
    eval_snapshot_section(env, PANEL_SETTINGS_SECTION_LUA)
}

fn player_spells_subframe_names_section(env: &WowLuaEnv) -> String {
    eval_snapshot_section(env, SUBFRAME_NAMES_SECTION_LUA)
}

fn player_spells_missing_onload_methods_section(env: &WowLuaEnv) -> String {
    eval_snapshot_section(env, MISSING_ONLOAD_METHODS_SECTION_LUA)
}

fn player_spells_callback_invocation_section(env: &WowLuaEnv) -> String {
    eval_snapshot_section(env, CALLBACK_INVOCATION_SECTION_LUA)
}

fn eval_snapshot_section(env: &WowLuaEnv, lua: &str) -> String {
    env.eval(lua)
        .unwrap_or_else(|error| format!("snapshot_error={error:?}"))
}

const PANEL_SETTINGS_SECTION_LUA: &str = r#"
    local panelSettings = UIPanelWindows and UIPanelWindows[PlayerSpellsFrame:GetName()]
    local storedAutoMinimize = panelSettings and panelSettings.autoMinimizeOnCondition
    local storedSetMinimized = panelSettings and panelSettings.setMinimizedFunc
    local frameAutoMinimize = PlayerSpellsFrame:GetAttribute("UIPanelLayout-autoMinimizeOnCondition")
    local frameSetMinimized = PlayerSpellsFrame:GetAttribute("UIPanelLayout-setMinimizedFunc")
    local onLoadScript = PlayerSpellsFrame:GetScript("OnLoad")
    local playerGetTabOk, playerGetTabResult = pcall(function()
        return PlayerSpellsFrame:GetTab()
    end)
    return table.concat({
        "PlayerSpellsFrame=" .. tostring(type(PlayerSpellsFrame)),
        "ShouldAutoMinimize=" .. tostring(type(PlayerSpellsFrame.ShouldAutoMinimize)),
        "SetMinimized=" .. tostring(type(PlayerSpellsFrame.SetMinimized)),
        "UIPanelWindows.PlayerSpellsFrame=" .. tostring(type(panelSettings)),
        "stored.autoMinimizeOnCondition=" .. tostring(type(storedAutoMinimize)),
        "stored.setMinimizedFunc=" .. tostring(type(storedSetMinimized)),
        "frame.autoMinimizeOnCondition=" .. tostring(type(frameAutoMinimize)),
        "frame.setMinimizedFunc=" .. tostring(type(frameSetMinimized)),
        "PlayerSpellsFrame.OnLoadScript=" .. tostring(type(onLoadScript)),
        "PlayerSpellsFrame.internalTabTracker=" .. tostring(type(PlayerSpellsFrame.internalTabTracker)),
        "PlayerSpellsFrame.minimizedWidth=" .. tostring(PlayerSpellsFrame.minimizedWidth),
        "PlayerSpellsFrame.maximizedWidth=" .. tostring(PlayerSpellsFrame.maximizedWidth),
        "PlayerSpellsFrame.GetTab()=" .. tostring(playerGetTabOk) .. ":" .. tostring(playerGetTabResult),
    }, "\n")
"#;

const SUBFRAME_NAMES_SECTION_LUA: &str = r#"
    local spellbookFrame = PlayerSpellsFrame.SpellBookFrame
    local spellbookGetTabOk, spellbookGetTabResult = pcall(function()
        if not spellbookFrame then
            return "missing"
        end
        return spellbookFrame:GetTab()
    end)
    local function frameName(frame) return frame and frame:GetName() or "missing" end
    return table.concat({
        "SpecFrame.name=" .. frameName(PlayerSpellsFrame.SpecFrame),
        "TalentsFrame.name=" .. frameName(PlayerSpellsFrame.TalentsFrame),
        "SpellBookFrame.name=" .. frameName(spellbookFrame),
        "SpellBookFrame.internalTabTracker=" .. (spellbookFrame and tostring(type(spellbookFrame.internalTabTracker)) or "missing"),
        "SpellBookFrame.minimizedWidth=" .. tostring(spellbookFrame and spellbookFrame.minimizedWidth or nil),
        "SpellBookFrame.maximizedWidth=" .. tostring(spellbookFrame and spellbookFrame.maximizedWidth or nil),
        "SpellBookFrame.GetTab()=" .. tostring(spellbookGetTabOk) .. ":" .. tostring(spellbookGetTabResult),
    }, "\n")
"#;

const MISSING_ONLOAD_METHODS_SECTION_LUA: &str = r#"
    local missingOnLoadMethods = {}
    local function childAliases(parent, child)
        if not debug or not debug.getfenv then
            return ""
        end
        local env = debug.getfenv(parent)
        local fields = env and env[1]
        if type(fields) ~= "table" then
            return ""
        end
        local aliases = {}
        for key, value in pairs(fields) do
            if value == child and type(key) == "string" then
                table.insert(aliases, key)
            end
        end
        table.sort(aliases)
        return table.concat(aliases, ",")
    end
    local function childSegment(index, child, alias)
        local childName = child.GetName and child:GetName() or nil
        if childName then
            if alias ~= "" then
                return childName .. ":" .. alias
            end
            return childName
        end
        return 'child_' .. tostring(index) .. (alias ~= "" and ':' .. alias or '')
    end
    local function appendMissing(frame, path)
        local frameOnLoadScript = frame.GetScript and frame:GetScript("OnLoad")
        if frameOnLoadScript and type(frame.OnLoad) ~= "function" then
            local objectType = frame.GetObjectType and frame:GetObjectType() or "?"
            table.insert(missingOnLoadMethods, path .. " type=" .. tostring(objectType) .. " OnLoad=" .. tostring(type(frame.OnLoad)))
        end
        local children = { frame:GetChildren() }
        for index, child in ipairs(children) do
            local alias = childAliases(frame, child)
            local segment = childSegment(index, child, alias)
            appendMissing(child, path .. "." .. segment)
        end
    end
    appendMissing(PlayerSpellsFrame, "PlayerSpellsFrame")
    return "missing.OnLoad.methods=" .. table.concat(missingOnLoadMethods, " | ")
"#;

const CALLBACK_INVOCATION_SECTION_LUA: &str = r#"
    local panelSettings = UIPanelWindows and UIPanelWindows[PlayerSpellsFrame:GetName()]
    local storedAutoMinimize = panelSettings and panelSettings.autoMinimizeOnCondition
    local storedSetMinimized = panelSettings and panelSettings.setMinimizedFunc
    local autoCallOk, autoCallResult = pcall(function()
        if type(storedAutoMinimize) ~= "function" then
            return "skip"
        end
        return storedAutoMinimize(PlayerSpellsFrame)
    end)
    local setCallOk, setCallResult = pcall(function()
        if type(storedSetMinimized) ~= "function" then
            return "skip"
        end
        return storedSetMinimized(PlayerSpellsFrame, false)
    end)
    return table.concat({
        "call.autoMinimizeOnCondition=" .. tostring(autoCallOk) .. ":" .. tostring(autoCallResult),
        "call.setMinimizedFunc=" .. tostring(setCallOk) .. ":" .. tostring(setCallResult),
    }, "\n")
"#;

type EnvFn = fn(&WowLuaEnv);

// This fixture module is compiled independently by many integration tests.
// Keep the shared helper API referenced even when one target uses only a slice
// of the fixture surface.
const _: () = {
    let _ = blizzard_ui_dir as fn() -> PathBuf;
    let _ = PANEL_ADDONS;
    let _ = setup_env as fn() -> WowLuaEnv;
    let _ = seed_addon_search_paths as EnvFn;
    let _ = load_panel_addons as EnvFn;
    let _ = install_lua_harness_stubs as EnvFn;
    let _ = install_load_addon_with_error_handling_seam as EnvFn;
    let _ = install_action_button_util_stub as EnvFn;
    let _ = fire_startup_events as EnvFn;
    let _ = clear_recorded_lua_errors as EnvFn;
    let _ = recorded_lua_errors as fn(&WowLuaEnv) -> Vec<String>;
    let _ = player_spells_panel_debug_snapshot as fn(&WowLuaEnv) -> String;
};
