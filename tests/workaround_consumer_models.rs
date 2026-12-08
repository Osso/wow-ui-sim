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
fn script_errors_reports_the_selected_origin_frame() {
    let env = load_selected_game_ui("", &["Blizzard_ScriptErrors"]);
    let (outer, inner): (String, String) = env
        .eval(REPORT_ORIGINAL_ERROR_LOCALS)
        .expect("original error handler must report both errors");
    assert!(outer.contains("outerEvidence = Silvermoon"), "{outer:?}");
    assert!(inner.contains("innerEvidence = Darnassus"), "{inner:?}");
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
    env.state().borrow_mut().creature_portraits.extend([(1001, 135932), (1002, 136243)]);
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
