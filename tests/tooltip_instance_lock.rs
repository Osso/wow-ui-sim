//! INFERRED presentation from the separate InstanceLock_OnEnter warning dialog.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{SavedInstanceEncounter, SavedInstanceRow},
};

fn row(name: &str, instance_id: i32, bosses: &[(&str, bool)]) -> SavedInstanceRow {
    SavedInstanceRow {
        name: name.into(),
        instance_id,
        reset_offset: 259200,
        difficulty: 16,
        locked: true,
        extended: false,
        map_type: 2,
        link: format!("savedlink-{name}"),
        encounters: bosses
            .iter()
            .map(|&(name, defeated)| SavedInstanceEncounter {
                boss_name: name.into(),
                texture: 0,
                defeated,
            })
            .collect(),
        ..Default::default()
    }
}

const CLASSIC: &str = r#"
    C_AddOns.LoadAddOn('Blizzard_RaidFrame')
    local source = debug.getinfo(RaidInfoInstance_OnEnter, 'S').source:gsub('\\', '/')
    assert(source:find('Blizzard_RaidFrame/Mainline/RaidFrame.lua', 1, true), source)
    ToggleRaidFrame()
    assert(RaidFrameRaidInfoButton:IsVisible() and RaidFrameRaidInfoButton:IsEnabled(), 'raid info button')
    RaidFrameRaidInfoButton:Click()
    local panel = RaidInfoFrame
"#;

const SOCIAL: &str = r#"
    assert(SocialUIControl.IsEnabled(), 'social UI disabled')
    local source = debug.getinfo(SocialUIRaidInfoContentFrameMixin.OnEnter, 'S').source:gsub('\\', '/')
    assert(source:find('Blizzard_RaidFrame/Mainline/RaidInfoFrameSocialView.lua', 1, true), source)
    SocialUIControl.ToggleToTabAndSideWindow(SocialUITabType.RaidList, SocialUISideWindowType.RaidInfoFrame)
    local panel = SocialUIFrame.RaidInfoFrame
"#;

const HOVER: &str = r#"
    assert(panel and panel:IsVisible(), 'raid info panel')
    local function hover(index)
        local button = panel.ScrollBox:FindFrameByPredicate(function(_, element)
            return element.isInstance and element.index == index
        end)
        assert(button and button:IsVisible() and button.instanceID, 'raid row '..index)
        assert(button.name:GetText() == (index == 1 and 'Vault Alpha' or 'Vault Beta'), 'row name')
        local saved = {GetSavedInstanceInfo(index)}
        assert(saved[1] == button.name:GetText(), 'saved name '..tostring(saved[1]))
        assert(saved[2] == (index == 1 and 701 or 702), 'saved id '..tostring(saved[2]))
        assert(saved[10] == __expectedDiffLabel, 'difficulty label '..tostring(saved[10]))
        button:GetScript('OnEnter')(button)
        local info = GameTooltip:GetPrimaryTooltipInfo()
        assert(info and info.getterName == 'GetInstanceLockEncountersComplete', 'missing lock tooltip')
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data.type == Enum.TooltipDataType.InstanceLock and data.type == 15,
            'type='..tostring(data.type)..' enum='..tostring(Enum.TooltipDataType.InstanceLock))
        assert(GameTooltip:IsShown() and GameTooltip:GetOwner() == button, 'owner/show')
        return data.lines, button
    end
    local function check(index, line, name, status, expected)
        assert(line.leftText == name and line.rightText == status, 'data row '..index)
        assert(GameTooltip:GetLeftLine(index):GetText() == name, 'left row '..index)
        assert(GameTooltip:GetRightLine(index):GetText() == status, 'right row '..index)
        for _, key in ipairs({'leftColor', 'rightColor'}) do
            for _, channel in ipairs({'r', 'g', 'b'}) do
                assert(math.abs(line[key][channel] - expected[channel]) <= 1/255,
                    key..channel..'='..line[key][channel]..' expected '..expected[channel])
            end
        end
    end
    for _, index in ipairs({1, 2, 1}) do
        local lines, button = hover(index)
        if index == 1 then
            assert(#lines == 3 and lines[1].leftText == BOSSES, 'mixed '..#lines..':'..tostring(lines[1].leftText))
            check(2, lines[2], 'Boss One', BOSS_DEAD, RED_FONT_COLOR)
            check(3, lines[3], 'Boss Two', BOSS_ALIVE, GREEN_FONT_COLOR)
        else
            assert(#lines == 1, 'all alive line count')
            if __lockForever then
                assert(lines[1].leftText == 'All Bosses are alive.', 'Forever plain label')
                local alive = lines[1].leftColorSegments[2]
                assert(alive.text == 'alive' and alive.color.g == 1 and alive.color.r < 0.13)
            else
                assert(lines[1].leftText == ALL_BOSSES_ALIVE, 'Retail inline markup')
            end
        end
        button:GetScript('OnLeave')(button)
        assert(not GameTooltip:IsShown(), 'leave')
    end
"#;

#[cfg(feature = "client-wowforever")]
fn seed_forever_difficulty(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetDifficultyInfoObservations([=[[
            {"difficultyID":16,"name":"Mythic Forever","instanceType":"raid",
             "isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
             "displayMythic":true,"isLFR":false,"minPlayers":10,"maxPlayers":20,
             "isUserSelectable":true}
        ]]=])
        __expectedDiffLabel = 'Mythic Forever'
    "#,
    )
    .unwrap();
}

fn raid_env(social: bool) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    if social {
        assert!(env.set_native_cvar("socialUIEnabledClient", "1").unwrap());
        #[cfg(feature = "client-wowforever")]
        env.exec("A_Admin.SetRaidListStatus(true, true)").unwrap();
    }
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env.state().borrow_mut().world.saved_instances = vec![
        row(
            "Vault Alpha",
            701,
            &[("Boss One", true), ("Boss Two", false)],
        ),
        row("Vault Beta", 702, &[("Boss Three", false)]),
        row("No encounter input", 703, &[]),
    ];
    #[cfg(feature = "client-retail")]
    env.exec("__expectedDiffLabel = 'Mythic'").unwrap();
    #[cfg(feature = "client-wowforever")]
    env.exec("__lockForever = true").unwrap();
    #[cfg(feature = "client-wowforever")]
    seed_forever_difficulty(&env);
    env
}

#[test]
fn social_raid_info_uses_saved_encounters() {
    raid_env(true).exec(&format!("{SOCIAL}{HOVER}")).unwrap();
}

#[test]
fn tooltip_instance_lock_selected_consumer_publishes_mixed_and_all_alive_rows() {
    let env = raid_env(false);
    env.exec(&format!("{CLASSIC}{HOVER}")).unwrap();
    env.exec(
        r#"
        local get = C_TooltipInfo.GetInstanceLockEncountersComplete
        assert(select('#', get(3)) == 0 and select('#', get(4)) == 0)
        assert(select('#', get(0)) == 0)
        assert(not pcall(get) and not pcall(get, nil) and not pcall(get, -1))
    "#,
    )
    .unwrap();
}
