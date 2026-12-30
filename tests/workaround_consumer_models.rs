//! Original consumers selected by the profile's game TOCs.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use selected_game_ui::load_selected_game_ui;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn protected_tooltip_rejects_insecure_combat_accessor() {
    let env = load_selected_game_ui("", &["Blizzard_SharedXMLGame", "Blizzard_GameTooltip"]);
    let allowed = read_spell_tooltip(&env, false);
    let blocked = read_spell_tooltip(&env, true);
    assert_eq!((allowed, blocked), ((true, true), (false, false)));
}

fn read_spell_tooltip(env: &WowLuaEnv, combat: bool) -> (bool, bool) {
    env.exec(&format!(
        "A_Admin.SetInCombat(false); GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); \
         A_Admin.SetFrameProtected('GameTooltip', true); A_Admin.SetInCombat({combat})"
    ))
    .unwrap();
    env.eval(
        r#"
        forceinsecure()
        local applied = GameTooltip:SetSpellByID(133)
        return applied == true, GameTooltip:GetTooltipData() ~= nil
        "#,
    )
    .expect("original tooltip accessor must return its result")
}

const REPORT_ORIGINAL_ERROR_LOCALS: &str = r#"
    local reports = {}
    AddLuaErrorHandler(function(message, stack, locals) reports[message] = locals end)
    local handler = geterrorhandler()
    local function outer()
        local outerEvidence = 'Silvermoon'
        local outerHeight = GetCallstackHeight()
        local function inner()
            local innerEvidence = 'Darnassus'
            SetErrorCallstackHeight(outerHeight)
            handler('outer-origin')
            SetErrorCallstackHeight(GetCallstackHeight())
            handler('inner-origin')
            SetErrorCallstackHeight(nil)
            return innerEvidence
        end
        return outerEvidence, inner()
    end
    outer()
    return reports['outer-origin'], reports['inner-origin']
"#;

#[test]
fn script_errors_reports_the_failing_function_of_an_ordinary_error() {
    load_selected_game_ui("", &["Blizzard_ScriptErrors"])
        .exec(
            r#"
            local reports = {}
            AddLuaErrorHandler(function(message, stack, locals)
                reports[#reports + 1] = { message = message, stack = stack, locals = locals }
            end)
            local function runtime_step()
                local evidence, missing = "Darnassus", nil
                missing()
                return evidence
            end
            local function thrown_step()
                local evidence = "Silvermoon"
                error("ordinary failure")
                return evidence
            end
            local frame = CreateFrame("Frame", nil, UIParent)
            for index, step in ipairs({ runtime_step, thrown_step }) do
                frame:Hide()
                frame:SetScript("OnShow", function() local result = step(); return result end)
                frame:Show()
                local report = reports[index]
                assert(report and #reports == index, #reports)
                local city = index == 1 and "Darnassus" or "Silvermoon"
                assert(report.locals:find(city, 1, true), report.locals)
                assert(not report.stack:match("^[^\n]*"):find("[C]", 1, true), report.stack)
            end
            "#,
        )
        .expect("the stock error handler reports the failing function");
}

#[test]
fn script_errors_reports_the_selected_origin_frame() {
    let env = load_selected_game_ui("", &["Blizzard_ScriptErrors"]);
    let (outer, inner): (String, String) = env
        .eval(REPORT_ORIGINAL_ERROR_LOCALS)
        .expect("original error handler must report both errors");
    assert!(
        outer.contains("outerEvidence=\"Silvermoon\"\n"),
        "{outer:?}"
    );
    assert!(inner.contains("innerEvidence=\"Darnassus\"\n"), "{inner:?}");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_performance_tooltip_reports_native_zero_bandwidth() {
    let env = load_selected_game_ui("", &["Blizzard_PerformanceBar"]);
    let rows = [750, 1500].map(|rate| shows_native_download_bandwidth(&env, rate));
    assert_eq!(
        rows,
        [true, true],
        "bandwidth must not sample either supplied rate"
    );
}

#[cfg(feature = "client-wowforever")]
fn shows_native_download_bandwidth(env: &WowLuaEnv, rate: u32) -> bool {
    env.eval(&format!(
        r#"
        A_Admin.SetNetStats(128, {rate}, 47, 89)
        -- Set the superseded simulator input when proving the regression against the old producer.
        if A_Admin.SetAvailableBandwidth then A_Admin.SetAvailableBandwidth({rate}) end
        GameTooltip:Hide()
        MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton.MainMenuBarPerformanceBar)
        local expected = string.format(MAINMENUBAR_BANDWIDTH_LABEL, 0)
        for index = 1, GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft' .. index]
            if line and line:GetText() == expected then return true end
        end
        return false
        "#,
    ))
    .expect("original performance bar hover must build tooltip rows")
}

#[test]
fn character_micro_button_refreshes_the_players_portrait() {
    let env = load_selected_game_ui("", &["Blizzard_MicroMenu"]);
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    let observed = [135932, 136243].map(|file| {
        env.state().borrow_mut().unit_portraits.insert(guid.clone(), file);
        env.eval::<String>(
            "CharacterMicroButtonMixin.OnEvent(CharacterMicroButton, 'UNIT_PORTRAIT_UPDATE', 'player'); \
             return tostring(CharacterMicroButton.Portrait:GetTexture())",
        )
        .unwrap()
    });
    assert_eq!(observed, ["135932", "136243"]);
}

#[cfg(feature = "client-retail")]
#[test]
fn stable_active_slot_renders_each_creature_display_portrait() {
    let env = load_selected_game_ui("", &["Blizzard_StableUI"]);
    env.state()
        .borrow_mut()
        .creature_portraits
        .extend([(1001, 135932), (1002, 136243)]);
    let observed = [1001, 1002].map(|display_id| {
        env.eval::<String>(&format!(
            "local slot = StableFrame.ActivePetList.PetButtons[1]; \
             slot:SetPet({{displayID = {display_id}}}); return tostring(slot.Icon:GetTexture())"
        ))
        .unwrap()
    });
    assert_eq!(observed, ["135932", "136243"]);
}

#[test]
fn secure_unit_button_uses_the_supplied_interaction_profile() {
    use wow_ui_sim::lua_api::state::ClickBindingInfo;
    let env = load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().party_group_active = true;
    let (binding_type, action_id) = env
        .eval("return Enum.ClickBindingType.Interaction, Enum.ClickBindingInteraction.Target")
        .unwrap();
    env.exec(UNIT_BUTTON_SETUP).unwrap();
    let observed = ["LeftButton", "RightButton"].map(|button| {
        env.state().borrow_mut().click_binding_profile = vec![ClickBindingInfo {
            binding_type,
            action_id,
            button: button.into(),
            modifiers: 0.0,
        }];
        env.eval::<bool>(LEFT_CLICK_ON_PARTY_MEMBER).unwrap()
    });
    assert_eq!(observed, [true, false]);
}

const UNIT_BUTTON_SETUP: &str = r#"
    LaneUnitButton = CreateFrame('Button', nil, UIParent, 'SecureUnitButtonTemplate')
    SecureUnitButton_OnLoad(LaneUnitButton, 'party1')
"#;

const LEFT_CLICK_ON_PARTY_MEMBER: &str = r#"
    ClearTarget()
    SecureUnitButton_OnClick(LaneUnitButton, 'LeftButton', false)
    return UnitIsUnit('target', 'party1')
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn spinner_set_enabled_does_not_add_an_edit_box() {
    let env = load_selected_game_ui("", &["Blizzard_SharedXML"]);
    env.exec("LaneSpinner = CreateFrame('EditBox', nil, UIParent, 'NumericInputSpinnerTemplate')")
        .unwrap();
    let observed = [false, true].map(|enable| {
        env.eval::<(bool, bool, bool, i32)>(&format!(
            "{COUNT_WIDGETS} local before = countWidgets('EditBox'); LaneSpinner:SetEnabled({enable}); \
             return LaneSpinner:IsEnabled(), LaneSpinner.IncrementButton:IsEnabled(), \
             LaneSpinner.DecrementButton:IsEnabled(), countWidgets('EditBox') - before"
        ))
        .unwrap()
    });
    assert_eq!(observed, [(false, false, false, 0), (true, true, true, 0)]);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn restricted_environment_load_does_not_add_a_button() {
    let observed = [false, true].map(restricted_environment_button_delta);
    assert_eq!(observed, [0, 0]);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn restricted_environment_button_delta(existing_button: bool) -> i32 {
    use wow_ui_sim::{loader, paths, screen::ScreenKind};
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Game);
    wow_ui_sim::xml::register_intrinsic_templates();
    let ui = paths::default_blizzard_ui_addons_path().unwrap();
    let addons = loader::discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    let selected = "Blizzard_RestrictedAddOnEnvironment";
    for (name, toc) in addons {
        if name != selected {
            loader::load_addon(&env.loader_env(), &toc).unwrap();
            continue;
        }
        if existing_button {
            env.exec("CreateFrame('Button', 'LaneExistingButton', UIParent)")
                .unwrap();
        }
        let count_buttons = format!("{COUNT_WIDGETS} return countWidgets('Button', true)");
        let before = env.eval::<i32>(&count_buttons).unwrap();
        loader::load_addon(&env.loader_env(), &toc).unwrap();
        let delta = env.eval::<i32>(&count_buttons).unwrap() - before;
        #[cfg(feature = "client-wowforever")]
        verify_restricted_button_methods(&env, existing_button);
        return delta;
    }
    panic!("{selected} was not selected for the game UI");
}

#[cfg(feature = "client-wowforever")]
fn verify_restricted_button_methods(env: &WowLuaEnv, enabled: bool) {
    let operation = if enabled { "Enable" } else { "Disable" };
    let observed = env
        .eval::<bool>(&format!(
            "local button = CreateFrame('Button', nil, UIParent, 'SecureHandlerBaseTemplate'); \
         button:SetEnabled({}); SecureHandlerExecute(button, 'self:{operation}()'); \
         return button:IsEnabled()",
            !enabled
        ))
        .unwrap();
    assert_eq!(observed, enabled);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const COUNT_WIDGETS: &str = r#"
    local function countWidgets(kind, unparented)
        local count, frame = 0, EnumerateFrames()
        while frame do
            if frame:GetObjectType() == kind and (not unparented or frame:GetParent() == nil) then
                count = count + 1
            end
            frame = EnumerateFrames(frame)
        end
        return count
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn need_roll_timers_ignore_user_fields_on_callback_handles() {
    use wow_ui_sim::{loader, paths};
    let env = load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    let addons = paths::default_blizzard_ui_addons_path().unwrap();
    let router = loader::find_toc_file(&addons.join("Blizzard_Game")).unwrap();
    loader::load_addon(&env.loader_env(), &router).unwrap();
    let observed: (bool, bool, bool, bool) = env.eval(NEED_ROLL_CALLBACK_FIELDS).unwrap();
    assert_eq!(observed, (false, true, false, false));
}

#[cfg(feature = "client-retail")]
const NEED_ROLL_CALLBACK_FIELDS: &str = r#"
    A_Admin.SetManualClock(0)
    A_Admin.StartLootRoll(71, 60000, 'First', '', 4, 0)
    A_Admin.StartLootRoll(72, 60000, 'Second', '', 4, 0)
    local first, second = GroupLootFrame1, GroupLootFrame2
    assert(first.rollID == 71 and second.rollID == 72, 'expected two distinct stock roll frames')
    A_Admin.FireEvent('MAIN_SPEC_NEED_ROLL', 71, 3, true)
    first.NeedRollAnimFinishedCallback._cancelled = true
    A_Admin.AdvanceTime(1)
    A_Admin.FireEvent('MAIN_SPEC_NEED_ROLL', 72, 4, false)
    second.NeedRollAnimFinishedCallback._cancelled = true
    assert(first:IsShown() and second:IsShown(), 'both rolls must be visible before their deadlines')
    A_Admin.AdvanceTime(4)
    local firstAtDeadline, secondBeforeDeadline = first:IsShown(), second:IsShown()
    A_Admin.AdvanceTime(1)
    return firstAtDeadline, secondBeforeDeadline, first:IsShown(), second:IsShown()
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn auto_scaling_font_string_updates_without_creating_regions() {
    let env = load_selected_game_ui("", &["Blizzard_SharedXML"]);
    env.exec("LaneLabel = CreateFrame('Frame', nil, UIParent):CreateFontString(nil, 'ARTWORK', 'GameFontNormal'); LaneLabel:SetSize(300, 40); Mixin(LaneLabel, AutoScalingFontStringMixin)").unwrap();
    let result = ["Silvermoon", "Darnassus"].map(|text| {
        let before = widget_count(&env, wow_ui_sim::widget::WidgetType::FontString);
        let rendered: String = env
            .eval(&format!(
                "LaneLabel:SetText('{text}'); return LaneLabel:GetText()"
            ))
            .unwrap();
        (
            rendered,
            widget_count(&env, wow_ui_sim::widget::WidgetType::FontString) - before,
        )
    });
    assert_eq!(
        result,
        [("Silvermoon".to_owned(), 0), ("Darnassus".to_owned(), 0)]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn widget_count(env: &WowLuaEnv, kind: wow_ui_sim::widget::WidgetType) -> usize {
    let state = env.state().borrow();
    state
        .widgets
        .iter_ids()
        .filter(|id| state.widgets.get(*id).unwrap().widget_type == kind)
        .count()
}

#[cfg(feature = "client-retail")]
#[test]
fn unit_frame_role_icon_loader_does_not_create_texture_regions() {
    let env = load_selected_game_ui("", &["Blizzard_UnitFrame"]);
    let source = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .unwrap()
        .join("Blizzard_UnitFrame/Shared/UnitFrameUtil.lua");
    let source = std::fs::read_to_string(source).unwrap();
    // EnvironmentCleanup.lua removed the global at the end of the load; the file needs it again.
    env.exec("CreateSecureDelegate = function(handler) return handler end")
        .unwrap();
    let result = [17, 29].map(|height| role_icon_after_provider_load(&env, &source, height));
    assert_eq!(result, [(1.0, 17.0, false, 0), (1.0, 29.0, false, 0)]);
}

#[cfg(feature = "client-retail")]
fn role_icon_after_provider_load(
    env: &WowLuaEnv,
    source: &str,
    height: u32,
) -> (f64, f64, bool, usize) {
    env.exec(&format!("LaneRoleIcon = CreateFrame('Frame', nil, UIParent):CreateTexture(); LaneRoleIcon:SetSize(40, {height})")).unwrap();
    let before = widget_count(env, wow_ui_sim::widget::WidgetType::Texture);
    env.exec(source).unwrap();
    let (width, height, shown) = env.eval("UnitFrameUtil.UpdateUnitFrameRoleIcon({roleIcon=LaneRoleIcon, unit='player', optionTable={displayRoleIcon=false}}); return LaneRoleIcon:GetWidth(), LaneRoleIcon:GetHeight(), LaneRoleIcon:IsShown()").unwrap();
    (
        width,
        height,
        shown,
        widget_count(env, wow_ui_sim::widget::WidgetType::Texture) - before,
    )
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_restricted_frame_loader_does_not_create_empty_frames() {
    let result = ["Frame", "Button"].map(restricted_frame_delta);
    assert_eq!(result, [0, 0]);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn restricted_frame_delta(kind: &str) -> i32 {
    use wow_ui_sim::{loader, paths, screen::ScreenKind};
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Game);
    wow_ui_sim::xml::register_intrinsic_templates();
    let ui = paths::default_blizzard_ui_addons_path().unwrap();
    let addons = loader::discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    let selected = "Blizzard_RestrictedAddOnEnvironment";
    for (name, toc) in addons {
        if name != selected {
            loader::load_addon(&env.loader_env(), &toc).unwrap();
            continue;
        }
        env.exec(&format!(
            "CreateFrame('{kind}', 'LaneExistingWidget', UIParent)"
        ))
        .unwrap();
        let query = "local n,f=0,EnumerateFrames(); while f do if f:GetObjectType()=='Frame' and not f:GetParent() and not f:GetName() then n=n+1 end; f=EnumerateFrames(f) end; return n";
        let before = env.eval::<i32>(query).unwrap();
        loader::load_addon(&env.loader_env(), &toc).unwrap();
        return env.eval::<i32>(query).unwrap() - before;
    }
    panic!("{selected} was not selected for the game UI");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_widget_getters_ignore_extra_arguments() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local frame = CreateFrame('Frame')
        for _, getter in ipairs({GetEditBoxMetatable, GetButtonMetatable, GetFontStringMetatable}) do
            local shared = getter()
            assert(type(shared) == 'table')
            assert(select('#', getter(frame, 'extra')) == 1)
            assert(getter(frame, 'extra') == shared)
            assert(getter(false, 7) == shared)
        end
        assert(GetEditBoxMetatable() ~= GetButtonMetatable())
        assert(GetButtonMetatable() ~= GetFontStringMetatable())
    "#).unwrap();
}
