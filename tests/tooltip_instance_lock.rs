//! Selected `RaidInfoInstance_OnEnter` hover through `SetInstanceLockEncountersComplete`.
//!
//! VERIFIED (both profile caches): `RaidFrame.lua` `RaidInfoInstance_OnEnter`
//! calls `GameTooltip:SetInstanceLockEncountersComplete(self:GetElementData().index)`
//! when `self.instanceID` is set; `TooltipDataHandler.lua` maps that setter to
//! the getter `GetInstanceLockEncountersComplete`; and
//! `TooltipInfoDocumentation.lua` declares one non-nilable `index` (`luaIndex`)
//! argument returning `TooltipData` with `MayReturnNothing = true`.
//! INFERRED display from `Blizzard_StaticPopup_Game/GameDialogDefs.lua`
//! `InstanceLock_OnEnter`: if any encounter is complete, head with `BOSSES` and
//! emit one double line per boss — name + `BOSS_DEAD` in `RED_FONT_COLOR` when
//! defeated, name + `BOSS_ALIVE` in `GREEN_FONT_COLOR` otherwise; otherwise the
//! single line `ALL_BOSSES_ALIVE`. `Enum.TooltipDataType.InstanceLock` is 15.
//! The live getter is still a nil stub
//! (`tooltip_info/probes.rs::c_tooltip_get_instance_lock_encounters_complete`),
//! so this selected consumer test is expected to fail until it is modeled.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{SavedInstanceEncounter, SavedInstanceRow};

fn load_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

fn encounter(name: &str, defeated: bool) -> SavedInstanceEncounter {
    SavedInstanceEncounter {
        boss_name: name.into(),
        texture: 0,
        defeated,
    }
}

fn supply_rows(env: &WowLuaEnv) {
    let mut row = |name: &str, encounters: Vec<SavedInstanceEncounter>| SavedInstanceRow {
        name: name.into(),
        instance_id: 0,
        reset_offset: 259200,
        difficulty: 16,
        locked: true,
        extended: false,
        instance_id2: 0,
        link: format!("savedlink-{name}"),
        encounters,
    };
    let first = row(
        "Vault Alpha",
        vec![encounter("Boss One", true), encounter("Boss Two", false)],
    );
    let second = row("Vault Beta", vec![encounter("Boss Three", false)]);
    env.state().borrow_mut().world.saved_instances = vec![first, second];
}

fn create_button(env: &WowLuaEnv) {
    env.exec(
        r#"
        local button = CreateFrame('Button', nil, UIParent, 'RaidInfoInstanceTemplate')
        local onEnter = button:GetScript('OnEnter')
        assert(onEnter, 'original RaidInfoInstanceTemplate OnEnter must be bound')
        local source = debug.getinfo(onEnter, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_RaidFrame/Mainline/RaidFrame.lua', 1, true), source)
        assert(button:GetScript('OnLeave'), 'original template OnLeave must be bound')
        __instanceLockButton = button
        "#,
    )
    .unwrap();
}

fn hover(env: &WowLuaEnv, index: i32) {
    env.exec(&format!(
        r#"
        local button = __instanceLockButton
        local elementData = {{index = {index}, isInstance = true}}
        RaidInfoFrame_InitButton(button, elementData)
        assert(button.instanceID ~= nil, 'initializer must tag the instance row')
        button.GetElementData = function() return elementData end
        local parent = button:GetParent()
        while parent do parent:SetAlpha(1); parent:Show(); parent = parent:GetParent() end
        button:SetAlpha(1); button:Show()
        assert(button:GetEffectiveAlpha() > 0, 'original instance button must be active')
        local onEnter = button:GetScript('OnEnter')
        onEnter(button)
        assert(GameTooltip:GetOwner() == button, 'tooltip owner must be the hovered button')
        assert(GameTooltip:IsShown(), 'tooltip must show on OnEnter')
        button:GetScript('OnLeave')(button)
        assert(not GameTooltip:IsShown(), 'tooltip must hide on OnLeave')
        "#
    ))
    .unwrap();
}

fn assert_mixed(env: &WowLuaEnv) {
    env.exec(
        r#"
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetInstanceLockEncountersComplete',
            'instance-lock hover must select GetInstanceLockEncountersComplete, got ' .. tostring(info and info.getterName))
        assert(data and data.type == 15 and data.type == Enum.TooltipDataType.InstanceLock,
            'instance-lock tooltip type must be 15, got ' .. tostring(data and data.type))
        assert(#data.lines == 3, 'mixed row must publish BOSSES plus one line per boss')
        assert(data.lines[1].leftText == BOSSES, 'mixed row head must be BOSSES')
        assert(data.lines[1].rightText == nil and data.lines[1].rightColor == nil, 'head publishes no right side')
        local defeated = data.lines[2]
        assert(defeated.leftText == 'Boss One' and defeated.rightText == BOSS_DEAD, 'defeated boss row')
        local alive = data.lines[3]
        assert(alive.leftText == 'Boss Two' and alive.rightText == BOSS_ALIVE, 'living boss row')
        assert(GameTooltip:GetLeftLine(1):GetText() == BOSSES, 'rendered head line')
        assert(GameTooltip:GetLeftLine(2):GetText() == 'Boss One'
            and GameTooltip:GetRightLine(2):GetText() == BOSS_DEAD, 'rendered defeated row')
        assert(GameTooltip:GetLeftLine(3):GetText() == 'Boss Two'
            and GameTooltip:GetRightLine(3):GetText() == BOSS_ALIVE, 'rendered living row')
        "#,
    )
    .unwrap();
    assert_line_color(env, 2, "RED_FONT_COLOR");
    assert_line_color(env, 3, "GREEN_FONT_COLOR");
}

fn assert_line_color(env: &WowLuaEnv, index: usize, global: &str) {
    env.exec(&format!(
        r#"
        local line = GameTooltip:GetPrimaryTooltipData().lines[{index}]
        local expected = {global}
        for _, side in ipairs({{'left', line.leftColor}, {'right', line.rightColor}}) do
            local color = side[2]
            assert(color and math.abs(color.r - expected.r) < 1e-3
                and math.abs(color.g - expected.g) < 1e-3
                and math.abs(color.b - expected.b) < 1e-3 and color.a == nil,
                side[1] .. ' colour must be ' .. '{global}' .. ' with no alpha')
        end
        "#
    ))
    .unwrap();
}

fn assert_all_alive(env: &WowLuaEnv) {
    env.exec(
        r#"
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetInstanceLockEncountersComplete',
            'all-alive hover must select GetInstanceLockEncountersComplete, got ' .. tostring(info and info.getterName))
        assert(data and data.type == 15 and data.type == Enum.TooltipDataType.InstanceLock,
            'all-alive tooltip type must be 15, got ' .. tostring(data and data.type))
        assert(#data.lines == 1, 'all-alive row must publish a single line')
        assert(data.lines[1].leftText == ALL_BOSSES_ALIVE, 'all-alive head must be ALL_BOSSES_ALIVE')
        assert(data.lines[1].rightText == nil and data.lines[1].rightColor == nil, 'all-alive publishes no right side')
        assert(GameTooltip:GetLeftLine(1):GetText() == ALL_BOSSES_ALIVE, 'rendered all-alive head')
        "#,
    )
    .unwrap();
}

fn assert_direct_getter(env: &WowLuaEnv) {
    env.exec(
        r#"
        local get = C_TooltipInfo.GetInstanceLockEncountersComplete
        local first = get(1)
        assert(first and first.type == 15 and #first.lines == 3
            and first.lines[1].leftText == BOSSES
            and first.lines[2].leftText == 'Boss One' and first.lines[2].rightText == BOSS_DEAD
            and first.lines[3].leftText == 'Boss Two' and first.lines[3].rightText == BOSS_ALIVE,
            'direct getter must publish the mixed row')
        local second = get(2)
        assert(second and second.type == 15 and #second.lines == 1
            and second.lines[1].leftText == ALL_BOSSES_ALIVE, 'direct getter must publish the all-alive row')
        assert(select('#', get(3)) == 0, 'missing saved instance must return no data')
        assert(select('#', get(0)) == 0, 'zero index must return no data')
        assert(select('#', get(-1)) == 0, 'negative index must return no data')
        assert(not pcall(get), 'missing required index argument must error')
        assert(not pcall(get, nil), 'nil required index argument must error')
        "#,
    )
    .unwrap();
}

fn assert_empty_row(env: &WowLuaEnv) {
    env.state().borrow_mut().world.saved_instances.clear();
    env.exec(
        r#"
        local get = C_TooltipInfo.GetInstanceLockEncountersComplete
        assert(select('#', get(1)) == 0, 'empty saved-instance row must return no data')
        local button = __instanceLockButton
        local onEnter = button:GetScript('OnEnter')
        onEnter(button)
        assert(GameTooltip:GetPrimaryTooltipData() == nil, 'empty row hover must publish no tooltip data')
        assert(not GameTooltip:IsShown(), 'empty row hover must not show the tooltip')
        "#,
    )
    .unwrap();
}

#[test]
fn tooltip_instance_lock_selected_consumer_publishes_mixed_and_all_alive_rows() {
    let env = load_env();
    supply_rows(&env);
    create_button(&env);
    hover(&env, 1);
    assert_mixed(&env);
    hover(&env, 2);
    assert_all_alive(&env);
    hover(&env, 1);
    assert_mixed(&env);
    assert_direct_getter(&env);
    assert_empty_row(&env);
}
