//! Requests of other players at the stock windows of Mists, Era and Anniversary, and the requests
//! that the stock unit menu sends. Every answer is a click on the stock button.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `Dialog(which)` is the shown dialog; `MenuRow(which, unit, text)` opens the unit menu and gives
/// its row with this text.
const HELPERS: &str = r#"
    A_Admin.SetManualClock(100)
    function Dialog(which)
        return assert(StaticPopup_FindVisible(which), which .. " is not shown")
    end
    function MenuRow(which, unit, text)
        UnitPopup_OpenMenu(which, {unit = unit, name = UnitName(unit)})
        A_Admin.AdvanceTime(.3)
        for _, row in ipairs({assert(Menu.GetManager():GetOpenMenu()):GetChildren()}) do
            if row:IsVisible() and row.fontString and row.fontString:GetText() == text then
                return row
            end
        end
        error("the menu has no row " .. text)
    end
"#;

fn env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(HELPERS).unwrap();
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua)
        .unwrap_or_else(|error| panic!("{lua}\n{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// Button of the invite window, and the guild of the player after the click.
#[test]
fn guild_invite_buttons_join_or_refuse() {
    let env = env();
    for (button, guild) in [("Accept", "\"Night Watch\""), ("Decline", "nil")] {
        run(
            &env,
            &format!(
                r#"
                A_Admin.ClearGuild()
                A_Admin.OfferGuildInvite({{inviter = "Aster", guildName = "Night Watch",
                    guildAchievementPoints = 10, oldGuildName = "", isNewGuild = false,
                    rankName = "Initiate", numMembers = 12}})
                local accept, decline
                if GuildInviteFrame then -- Mists
                    assert(GuildInviteFrame:IsShown() and GuildInviteFrameInviterName:GetText() == "Aster")
                    accept, decline = GuildInviteFrameJoinButton, GuildInviteFrameDeclineButton
                else
                    local dialog = Dialog("GUILD_INVITE")
                    accept, decline = dialog:GetButton1(), dialog:GetButton2()
                end
                local click = "{button}" == "Accept" and accept or decline
                click:Click()
                assert(not click:IsVisible(), "the window closes")
                assert(GetGuildInfo("player") == {guild}, tostring(GetGuildInfo("player")))
                "#
            ),
        );
    }
}

/// An offer is answered once; both answers end it.
#[test]
fn duel_dialog_buttons_end_the_offer() {
    let env = env();
    for button in ["GetButton1", "GetButton2"] {
        run(
            &env,
            &format!(
                r#"
                A_Admin.RequestDuel("Aster")
                local dialog = Dialog("DUEL_REQUESTED")
                dialog:{button}(dialog):Click()
                assert(not StaticPopup_FindVisible("DUEL_REQUESTED"))
                "#
            ),
        );
        assert_eq!(env.state().borrow().pending_duel, None);
    }
}

#[test]
fn duel_row_of_the_party_menu_challenges_that_member() {
    let env = env();
    env.exec("A_Admin.SetPartySize(2)").unwrap();
    let mut challenged = Vec::new();
    for unit in ["party1", "party2"] {
        run(
            &env,
            &format!(r#"MenuRow("PARTY", "{unit}", DUEL):Click()"#),
        );
        challenged.push(
            env.eval::<String>(&format!(r#"return UnitGUID("{unit}")"#))
                .unwrap(),
        );
        assert_eq!(
            env.state().borrow().interaction_dialogs.outgoing_duel_guids,
            challenged
        );
    }
}
