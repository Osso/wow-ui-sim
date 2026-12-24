//! Channel order, combat filter names and censored lines at the original chat
//! code of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(lua: &str) -> WowLuaEnv {
    let env = classic_env();
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    env
}

#[test]
fn the_channel_settings_move_a_channel_down_and_up() {
    run(r#"
        JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders')
        ShowUIPanel(ChatConfigFrame)
        ChatConfigCategoryFrameButton3:Click()
        assert(ChatConfigChannelSettings:IsVisible())
        local function row(name)
            for index, entry in ipairs(CHAT_CONFIG_CHANNEL_LIST) do
                if entry.channelName == name then return index end
            end
            error('no row for '..name)
        end
        local first, second = GetChannelName('Audit Expedition'), GetChannelName('Audit Outriders')
        assert(second == first + 1)
        local top = row('Audit Expedition')
        assert(row('Audit Outriders') == top + 1)

        ChatConfigChannelSettings_MoveChannelDown(top)
        assert(GetChannelName('Audit Expedition') == second)
        assert(GetChannelName('Audit Outriders') == first)
        assert(row('Audit Outriders') == top and row('Audit Expedition') == top + 1)

        ChatConfigChannelSettings_MoveChannelUp(top + 1)
        assert(GetChannelName('Audit Expedition') == first)
        assert(row('Audit Expedition') == top)
    "#);
}

#[test]
fn a_swap_reports_the_change_and_an_unknown_index_does_nothing() {
    run(r#"
        JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders')
        local first, second = GetChannelName('Audit Expedition'), GetChannelName('Audit Outriders')
        local updates = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('CHANNEL_UI_UPDATE')
        listener:SetScript('OnEvent', function() updates = updates + 1 end)
        assert(select('#', C_ChatInfo.SwapChatChannelsByChannelIndex(first, second)) == 0)
        assert(updates == 1 and GetChannelName('Audit Expedition') == second)
        C_ChatInfo.SwapChatChannelsByChannelIndex(first, 99)
        assert(updates == 1 and GetChannelName('Audit Expedition') == second)
    "#);
}

#[test]
fn a_combat_filter_keeps_a_valid_name_and_replaces_an_invalid_one() {
    run(r#"
        CHATCONFIG_SELECTED_FILTER = Blizzard_CombatLog_Filters.filters[1]
        CombatConfig_SetFilterName('Audit Filter')
        assert(Blizzard_CombatLog_Filters.filters[1].name == 'Audit Filter')
        CombatConfig_SetFilterName('|cffff0000Red|r')
        local default = DEFAULT_COMBATLOG_FILTER_NAME:format(#Blizzard_CombatLog_Filters.filters)
        assert(Blizzard_CombatLog_Filters.filters[1].name == default)
    "#);
}

#[test]
fn the_reveal_link_uncensors_its_own_line_only() {
    run(r#"
        A_Admin.SetChatLineCensored(323, true)
        A_Admin.SetChatLineCensored(324, true)
        assert(C_ChatInfo.IsChatLineCensored(323) and not C_ChatInfo.IsChatLineCensored(322))
        SetItemRef('censoredmessage:323', '', 'LeftButton', ChatFrame1)
        assert(not C_ChatInfo.IsChatLineCensored(323))
        assert(C_ChatInfo.IsChatLineCensored(324))
    "#);
}
