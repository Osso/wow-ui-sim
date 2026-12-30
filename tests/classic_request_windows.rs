//! Requests of other players at the stock windows of Mists, Era and Anniversary, and the requests
//! that the stock unit menu sends. Every answer is a click on the stock button.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::weapon_enchants::{TEMPORARY_ENCHANT_TYPE, WeaponEnchant};
use wow_ui_sim::lua_api::WowLuaEnv;

/// `Dialog(which)` is the shown dialog; `MenuRow(which, unit, text)` opens the unit menu and gives
/// its row with this text; `OpenRow(text)` is that row of a menu that is open.
const HELPERS: &str = r#"
    A_Admin.SetManualClock(100)
    function Dialog(which)
        return assert(StaticPopup_FindVisible(which), which .. " is not shown")
    end
    function MenuRow(which, unit, text)
        UnitPopup_OpenMenu(which, {unit = unit, name = UnitName(unit)})
        return OpenRow(text)
    end
    function OpenRow(text)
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
                assert(GetGuildInfo("player") == {guild}, "the guild after the click")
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

/// `/forfeit` ends the request, which names a player whom the client knows.
#[test]
fn a_forfeit_ends_the_request_of_a_known_player() {
    let env = env();
    run(
        &env,
        r#"
        assert(select('#', GetDuelerInfo()) == 0)
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
        A_Admin.RequestDuel("Thrynn")
        local guid, level = GetDuelerInfo()
        assert(guid == UnitGUID("party1") and level == 20)
        Dialog("DUEL_REQUESTED")
        ChatFrame1EditBox:SetText(SLASH_DUEL_CANCEL1)
        ChatFrame1EditBox:SendText()
        assert(not StaticPopup_FindVisible("DUEL_REQUESTED"))
        assert(select('#', GetDuelerInfo()) == 0)
        "#,
    );
}

/// `/duel` passes only a text, which may be the start of a name; the unit menu asks for the unit.
#[test]
fn a_duel_names_a_player_by_token_or_name_or_takes_the_target() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
        A_Admin.SetPartyMember(2, "Alyth", 2, 21)
        TargetUnit("party1")
        "#,
    )
    .unwrap();
    for (arguments, opponent) in [
        ("", Some("party1")),
        ("''", Some("party1")),
        ("'party2', true", Some("party2")),
        ("'aly'", Some("party2")),
        ("'aly', true", None),
        ("'ALYTH', true", Some("party2")),
        ("'player', true", None),
        ("'Nobody'", None),
    ] {
        run(
            &env,
            &format!("assert(select('#', StartDuel({arguments})) == 0)"),
        );
        let guid = opponent.map(|unit| {
            env.eval::<String>(&format!("return UnitGUID('{unit}')"))
                .unwrap()
        });
        let sent = &mut env
            .state()
            .borrow_mut()
            .interaction_dialogs
            .outgoing_duel_guids;
        assert_eq!(sent.pop(), guid, "StartDuel({arguments})");
    }
}

#[test]
fn trade_dialog_opens_the_trade_window_or_refuses() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.RequestTrade("Aster")
        Dialog("TRADE"):GetButton2():Click()
        BeginTrade()
        assert(not TradeFrame:IsShown(), "the refused request is gone")
        A_Admin.RequestTrade("Birch")
        Dialog("TRADE"):GetButton1():Click()
        A_Admin.AdvanceTime(.3)
        assert(TradeFrame:IsShown() and not StaticPopup_FindVisible("TRADE"))
        assert(TradeFrameRecipientNameText:GetText() == "Birch")
        "#,
    );
}

/// The first click on Cancel takes the acceptance back; the second one closes the trade.
#[test]
fn trade_cancel_button_takes_the_acceptance_back_first() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.RequestTrade("Birch")
        Dialog("TRADE"):GetButton1():Click()
        A_Admin.AdvanceTime(.3)
        TradeFrameTradeButton:Click()
        A_Admin.AdvanceTime(.3)
        assert(TradeHighlightPlayer:IsShown() and not TradeFrameTradeButton:IsEnabled())
        TradeFrameCancelButton:Click()
        A_Admin.AdvanceTime(.3)
        assert(TradeFrame:IsShown() and not TradeHighlightPlayer:IsShown())
        assert(TradeFrameTradeButton:IsEnabled())
        TradeFrameCancelButton:Click()
        A_Admin.AdvanceTime(.3)
        assert(not TradeFrame:IsShown())
        "#,
    );
}

#[test]
fn role_poll_of_the_leader_opens_the_poll_window() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.SetPartySize(0)
        assert(InitiateRolePoll() == false and not RolePollPopup:IsShown())
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyLeader(0)
        assert(InitiateRolePoll() == true and RolePollPopup:IsShown())
        "#,
    );
}

#[test]
fn role_poll_window_gives_the_player_the_chosen_role() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.SetPartySize(2)
        InitiateRolePoll()
        assert(RolePollPopup:IsShown() and not RolePollPopup.acceptButton:IsEnabled())
        RolePollPopupRoleButtonHealer.checkButton:Click()
        RolePollPopup.acceptButton:Click()
        assert(not RolePollPopup:IsShown(), "the window closes")
        assert(UnitGroupRolesAssigned("player") == "HEALER")
        assert(select(12, GetRaidRosterInfo(1)) == "HEALER")
        assert(UnitGroupRolesAssigned("party1") == "NONE")
        "#,
    );
}

#[test]
fn main_tank_and_main_assist_come_from_the_chat_and_end_in_the_raid_menu() {
    let env = env();
    for (command, assignment) in [("/maintank", "MAINTANK"), ("/mainassist", "MAINASSIST")] {
        run(
            &env,
            &format!(
                r#"
                A_Admin.SetPartySize(8)
                DEFAULT_CHAT_FRAME.editBox:SetText("{command} raid3")
                DEFAULT_CHAT_FRAME.editBox:SendText()
                assert(GetPartyAssignment("{assignment}", "raid3"))
                assert(select(10, GetRaidRosterInfo(3)) == "{assignment}")
                assert(select(10, GetRaidRosterInfo(2)) == nil)
                MenuRow("RAID_PLAYER", "raid3", DEMOTE):Click()
                assert(not GetPartyAssignment("{assignment}", "raid3"))
                "#
            ),
        );
    }
}

#[test]
fn channel_invite_dialog_joins_or_declines() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.ReceiveChatChannelInvite("Lanterns", "Aster")
        Dialog("CHAT_CHANNEL_INVITE"):GetButton2():Click()
        assert(GetChannelName("Lanterns") == 0, "a declined channel is not joined")
        A_Admin.ReceiveChatChannelInvite("Anvils", "Aster")
        Dialog("CHAT_CHANNEL_INVITE"):GetButton1():Click()
        assert(GetChannelName("Anvils") == 1)
        assert(tContains(DEFAULT_CHAT_FRAME.channelList, "Anvils"), "its lines go to the chat window")
        "#,
    );
    assert!(env.state().borrow().pending_chat_channel_invites.is_empty());
}

/// The channel window lists the members, and the menu of a member gives the channel away.
#[test]
fn channel_window_shows_the_members_and_makes_one_the_owner() {
    let env = env();
    run(
        &env,
        r#"
        JoinPermanentChannel("Anvils")
        ChannelInvite("Anvils", "Aster")
        ToggleChannelFrame()
        A_Admin.AdvanceTime(.5)
        ChannelFrame:GetList():GetButtonForName("Anvils"):Click()
        A_Admin.AdvanceTime(.5)
        local rows = ChannelFrame.ChannelRoster.ScrollFrame.buttons
        assert(rows[1]:GetMemberName() == UnitName("player") and rows[1]:IsMemberOwner())
        assert(rows[2]:IsVisible() and rows[2]:GetMemberName() == "Aster")
        assert(not rows[2]:IsMemberOwner() and not rows[3]:IsVisible())
        rows[2]:Click("RightButton")
        OpenRow(CHAT_OWNER):Click()
        "#,
    );
    let owner = env.state().borrow().chat_channels[0].owner.clone();
    assert_eq!(owner.as_deref(), Some("Aster"));
}

/// The menu of an own channel asks for a password and invites; that of another's does not.
#[test]
fn channel_menu_invites_into_an_own_channel() {
    let env = env();
    run(
        &env,
        r#"
        JoinPermanentChannel("Anvils")
        ToggleChannelFrame()
        A_Admin.AdvanceTime(.5)
        local row = ChannelFrame:GetList():GetButtonForName("Anvils")
        row:Click("RightButton")
        OpenRow(CHAT_PASSWORD)
        OpenRow(PARTY_INVITE):Click()
        local dialog = Dialog("CHANNEL_INVITE")
        dialog:GetEditBox():SetText("Aster")
        dialog:GetButton1():Click()
        assert(GetNumChannelMembers() == 2)
        assert(IsChannelOwner("Anvils") and IsChannelModerator("Anvils"))
        SetChannelOwner("Anvils", "Aster")
        assert(not IsChannelOwner("Anvils") and not IsChannelModerator("Anvils"))
        assert(not IsChannelOwner("Unknown"))
        row:Click("RightButton")
        assert(not pcall(OpenRow, CHAT_PASSWORD) and OpenRow(CHAT_LEAVE))
        "#,
    );
}

/// The buttons of the spell confirmation answer the prompt.
#[test]
fn spell_confirmation_dialogs_answer_the_prompt() {
    let env = env();
    run(
        &env,
        r#"
        local kind = Enum.ConfirmationPromptUIType
        local function Queue(spellID, confirmType)
            A_Admin.QueueSpellConfirmationPrompt({
                spellID = spellID, confirmType = confirmType, text = "Leave the ship?",
                duration = 30, currencyID = 0, currencyCost = 0, difficultyID = 0,
                displayItemID = 0, itemContext = 0, treasureContextLevel = 0,
            })
            assert(#GetSpellConfirmationPromptsInfo() == 1)
        end
        Queue(401, kind.StaticText)
        Dialog("SPELL_CONFIRMATION_PROMPT"):GetButton1():Click()
        assert(#GetSpellConfirmationPromptsInfo() == 0, "accepted")
        Queue(402, kind.StaticText)
        Dialog("SPELL_CONFIRMATION_PROMPT"):GetButton2():Click()
        assert(#GetSpellConfirmationPromptsInfo() == 0, "declined")
        Queue(403, kind.SimpleWarning)
        Dialog("SPELL_CONFIRMATION_WARNING"):GetButton1():Click()
        assert(#GetSpellConfirmationPromptsInfo() == 0, "warning confirmed")
        "#,
    );
}

/// A right click on the buff button of a weapon enchant removes that enchant only.
#[test]
fn right_click_removes_a_weapon_enchant() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        for slot in &mut state.weapon_enchants[..2] {
            slot.push(WeaponEnchant {
                enchant_type: TEMPORARY_ENCHANT_TYPE,
                time_left: 60_000.0,
                charges: 1,
                enchant_id: 42,
                icon_id: 1,
            });
        }
    }
    run(
        &env,
        r#"
        A_Admin.FireEvent("WEAPON_ENCHANT_CHANGED")
        local function EnchantButton(slot)
            for _, button in ipairs(BuffFrame.auraFrames) do
                if button:IsShown() and button.auraType == "TempEnchant" and button:GetID() == slot then
                    return button
                end
            end
        end
        assert(EnchantButton(16) and EnchantButton(17), "one button for each weapon")
        EnchantButton(17):Click("RightButton")
        assert(EnchantButton(17), "the change is reported later")
        A_Admin.AdvanceTime(.1)
        assert(EnchantButton(16) and not EnchantButton(17))
        assert(GetWeaponEnchantInfo() and not select(5, GetWeaponEnchantInfo()))
        "#,
    );
}

/// Sells one Worn Shortsword (25) for 100 copper and two Refreshing Spring Waters (159), and buys
/// it; the merchant window stays open.
const BUY_FOR_TOKENS: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(1000)
    A_Admin.AddBagItem(0, 1, 159, 5)
    A_Admin.SetMerchantItems({25})
    A_Admin.SetMerchantOfferCost(1, 100, {{159, 2}})
    A_Admin.OpenMerchant()
    BuyMerchantItem(1)
    assert(GetMoney() == 900 and C_Item.GetItemCount(159) == 3 and C_Item.GetItemCount(25) == 1)
    showBackpack()
    SWORD = slotButton(0, 2)
"#;

/// A right click at the merchant asks before the refund; only Yes gives the price back.
#[test]
fn right_click_on_a_bought_item_refunds_it() {
    let env = env();
    run(&env, BUY_FOR_TOKENS);
    run(
        &env,
        r#"
        click(SWORD, "RightButton")
        local dialog = Dialog("CONFIRM_REFUND_TOKEN_ITEM")
        local text = dialog:GetTextFontString():GetText()
        assert(text:find(GetMoneyString(100), 1, true), text)
        assert(text:find((select(2, C_Item.GetItemInfo(159))), 1, true), text)
        dialog:GetButton2():Click()
        assert(GetMoney() == 900 and C_Item.GetItemCount(25) == 1, "No keeps the item")

        click(SWORD, "RightButton")
        Dialog("CONFIRM_REFUND_TOKEN_ITEM"):GetButton1():Click()
        assert(GetMoney() == 1000, GetMoney())
        assert(C_Item.GetItemCount(159) == 5 and C_Item.GetItemCount(25) == 0)
        assert(not C_Container.GetContainerItemPurchaseInfo(0, 2, false))
        "#,
    );
}

/// The player drops the held item on the merchant window.
#[test]
fn a_bought_item_dropped_on_the_merchant_window_is_refunded() {
    let env = env();
    run(&env, BUY_FOR_TOKENS);
    run(
        &env,
        r#"
        click(SWORD)
        assert(CursorHasItem())
        MerchantFrame:GetScript("OnMouseUp")(MerchantFrame, "LeftButton")
        Dialog("CONFIRM_REFUND_TOKEN_ITEM"):GetButton1():Click()
        assert(not CursorHasItem() and GetMoney() == 1000)
        assert(C_Item.GetItemCount(159) == 5 and C_Item.GetItemCount(25) == 0)
        "#,
    );
}

/// The paid tokens need more slots than the item leaves: nothing changes.
#[test]
fn a_refund_without_room_changes_nothing() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 25, 1)
        A_Admin.AddBagItem(0, 2, 25, 1)
        A_Admin.SetMerchantItems({6948})
        A_Admin.SetMerchantOfferCost(1, 0, {{25, 2}})
        A_Admin.OpenMerchant()
        BuyMerchantItem(1)
        assert(C_Item.GetItemCount(25) == 0)
        local stone
        for bag = 0, 4 do
            for slot = 1, C_Container.GetContainerNumSlots(bag) do
                if C_Container.GetContainerItemID(bag, slot) then
                    stone = {bag, slot}
                else
                    A_Admin.AddBagItem(bag, slot, 2092, 1)
                end
            end
        end
        C_Container.ContainerRefundItemPurchase(stone[1], stone[2], false)
        assert(C_Container.GetContainerItemID(stone[1], stone[2]) == 6948)
        assert(C_Item.GetItemCount(25) == 0, "no part of the price came back")
        assert(C_Container.GetContainerItemPurchaseInfo(stone[1], stone[2], false).itemCount == 1)
        "#,
    );
}

#[test]
fn the_refund_time_runs_with_the_game_clock() {
    let env = env();
    run(&env, BUY_FOR_TOKENS);
    run(
        &env,
        r#"
        local function Seconds()
            local info = C_Container.GetContainerItemPurchaseInfo(0, 2, false)
            return info and info.refundSeconds
        end
        local first = Seconds()
        assert(first > 7190 and first <= 7200, first)
        A_Admin.AdvanceTime(60)
        assert(Seconds() == first - 60, Seconds())
        A_Admin.AdvanceTime(first - 60)
        assert(Seconds() == nil)
        C_Container.ContainerRefundItemPurchase(0, 2, false)
        assert(GetMoney() == 900 and C_Item.GetItemCount(25) == 1, "the server refuses")
        "#,
    );
}

/// The client refuses a request without an item, without a purchase and without a merchant.
#[test]
fn a_refund_request_without_a_purchase_or_a_merchant_is_a_bag_error() {
    let env = env();
    run(&env, BUY_FOR_TOKENS);
    run(
        &env,
        r#"
        local errors = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, number, text)
            assert(number == LE_GAME_ERR_INTERNAL_BAG_ERROR and text == ERR_INTERNAL_BAG_ERROR, text)
            errors = errors + 1
        end)
        C_Container.ContainerRefundItemPurchase(0, 5, false) -- no item
        C_Container.ContainerRefundItemPurchase(0, 1, false) -- not bought
        HideUIPanel(MerchantFrame)
        C_Container.ContainerRefundItemPurchase(0, 2, false)
        assert(errors == 3 and GetMoney() == 900, errors)
        "#,
    );
}

/// The volume rows of the voice entry read and set the microphone, the speaker and another player.
#[test]
fn voice_entry_of_the_unit_menu_sets_the_volumes() {
    let env = env();
    env.exec("A_Admin.SetPartySize(1)").unwrap();
    run(
        &env,
        r#"
        assert(MenuRow("SELF", "player", VOICE_CHAT):IsEnabled())
        Menu.GetManager():CloseMenus()

        local own, other = {unit = "player"}, {unit = "party1"}
        assert(UnitPopupVoiceChatMicrophoneVolumeButtonMixin:CanShow(own))
        assert(not UnitPopupVoiceChatUserVolumeButtonMixin:CanShow(own))
        assert(not UnitPopupVoiceChatButtonMixin:CanShow(other), "the member is not in voice")
        A_Admin.SetPlayerUsingVoice(UnitGUID("party1"), true)
        assert(UnitPopupVoiceChatUserVolumeButtonMixin:CanShow(other))
        assert(MenuRow("PARTY", "party1", VOICE_CHAT):IsEnabled())
        Menu.GetManager():CloseMenus()

        for template, volume in pairs({
            UnitPopupVoiceMicrophoneVolumeTemplate = C_VoiceChat.GetInputVolume,
            UnitPopupVoiceSpeakerVolumeTemplate = C_VoiceChat.GetOutputVolume,
        }) do
            local row = CreateFrame("Frame", nil, UIParent, template)
            row.Slider:SetValue(35, true)
            assert(volume() == 35, template)
        end
        "#,
    );
}
