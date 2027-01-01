//! `C_LootHistory` of the classic clients. Contract: docs/specs/classic-loot-history.md.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::event_log;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// A party of three and a function that starts a roll for Thunderfury.
const PARTY: &str = r#"
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
    A_Admin.SetPartyMember(2, "Branna", 2, 20)
    Link = "|cffff8000|Hitem:19019::::::::|h[Thunderfury]|h|r"
    function start(rollID, options)
        A_Admin.StartLootRoll(rollID, 60000, "Thunderfury", 135349, 5, 80, Link, options)
    end
    function results(...)
        local out = {}
        for index = 1, select('#', ...) do out[index] = tostring((select(index, ...))) end
        return table.concat(out, " ")
    end
    function expect(expected, ...)
        assert(results(...) == expected, results(...) .. ", expected " .. expected)
    end
    function player(item, index) return C_LootHistory.GetPlayerInfo(item, index) end
"#;

fn party_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(PARTY).unwrap();
    env
}

fn loot_events(env: &WowLuaEnv, code: &str) -> Vec<String> {
    event_log::install(env);
    env.exec(code).unwrap();
    let mut events = event_log::take(env);
    events.retain(|event| event.contains("LOOT"));
    events
}

#[test]
fn a_roll_sends_its_history_events_in_the_native_order() {
    let env = party_env();
    let link: String = env.eval("return Link").unwrap();
    assert_eq!(
        loot_events(&env, "start(77)"),
        [
            "LOOT_HISTORY_FULL_UPDATE",
            "START_LOOT_ROLL|77|60000|nil",
            &format!("LOOT_ITEM_AVAILABLE|{link}|77"),
            "LOOT_HISTORY_AUTO_SHOW|77|false",
        ]
    );
    assert_eq!(
        loot_events(&env, "RollOnLoot(77, 1)"),
        ["CONFIRM_LOOT_ROLL|77|1"]
    );
    assert_eq!(
        loot_events(&env, "ConfirmLootRoll(77, 1)"),
        ["CANCEL_LOOT_ROLL|77", "LOOT_HISTORY_ROLL_CHANGED|1|1"]
    );
    let end = "A_Admin.EndLootRoll(77, {winner = 2, players = {[2] = {rollType = 1, roll = 87}}})";
    assert_eq!(
        loot_events(&env, end),
        [
            "LOOT_HISTORY_ROLL_CHANGED|1|2",
            "LOOT_HISTORY_ROLL_COMPLETE",
            "LOOT_ROLLS_COMPLETE|77",
        ]
    );
    assert_eq!(
        loot_events(&env, "A_Admin.EndLootRoll(77)"),
        ["LOOT_ROLLS_COMPLETE|77"]
    );
}

#[test]
fn an_item_that_does_not_bind_does_not_open_the_history() {
    let events = loot_events(&party_env(), "start(77, {bindOnPickup = false})");
    assert!(!events.iter().any(|event| event.contains("AUTO_SHOW")));
}

#[test]
fn an_open_roll_hides_rolls_and_a_complete_roll_sorts_its_players() {
    party_env()
        .exec(
            r#"
            local me = UnitName("player")
            local _, class = UnitClass("player")
            start(76)
            start(77)
            expect("2", C_LootHistory.GetNumItems())
            expect("77 " .. Link .. " 3 false nil false false", C_LootHistory.GetItem(1))
            expect("76 " .. Link .. " 3 false nil false false", C_LootHistory.GetItem(2))
            expect(me .. " " .. class .. " nil nil false true", player(1, 1))
            ConfirmLootRoll(77, 2)
            expect(me .. " " .. class .. " 2 nil false true", player(1, 1))
            expect("Branna PALADIN nil nil false false", player(1, 3))
            A_Admin.EndLootRoll(77, {
                winner = 3,
                players = {[1] = {roll = 99}, [3] = {rollType = 1, roll = 12}},
            })
            expect("77 " .. Link .. " 3 true 2 false false", C_LootHistory.GetItem(1))
            expect(me .. " " .. class .. " 2 99 false true", player(1, 1))
            expect("Branna PALADIN 1 12 true false", player(1, 2))
            expect("Thrynn WARRIOR 0 nil false false", player(1, 3))
            "#,
        )
        .unwrap();
}

#[test]
fn a_new_roll_for_the_same_item_replaces_its_row() {
    party_env()
        .exec(
            r#"
            start(77)
            A_Admin.EndLootRoll(77)
            start(76)
            start(77)
            expect("2", C_LootHistory.GetNumItems())
            expect("77 " .. Link .. " 3 false nil false false", C_LootHistory.GetItem(1))
            "#,
        )
        .unwrap();
}

#[test]
fn the_fifth_roll_waits_for_the_end_of_an_active_roll() {
    let env = party_env();
    let fifth = "for rollID = 1, 4 do start(rollID) end EventLog = {} start(5)";
    assert_eq!(
        loot_events(&env, fifth),
        ["LOOT_HISTORY_FULL_UPDATE", "LOOT_HISTORY_AUTO_SHOW|5|false"]
    );
    assert_eq!(
        loot_events(&env, "RollOnLoot(2, 0)"),
        [
            "CANCEL_LOOT_ROLL|2",
            "LOOT_HISTORY_ROLL_CHANGED|4|1",
            "START_LOOT_ROLL|5|60000|nil",
        ]
    );
}

#[test]
fn a_row_leaves_only_when_there_are_too_many_and_it_is_too_old() {
    let env = party_env();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        expect("10 600", C_LootHistory.GetExpiration())
        start(1)
        A_Admin.AdvanceTime(100)
        start(2)
        expect("", C_LootHistory.SetExpiration(1, 101))
        expect("2", C_LootHistory.GetNumItems())
        "#,
    )
    .unwrap();
    assert_eq!(
        loot_events(&env, "C_LootHistory.SetExpiration(1, 100)"),
        ["LOOT_HISTORY_FULL_UPDATE"]
    );
    env.exec(
        r#"
        expect("1", C_LootHistory.GetNumItems())
        expect("1 100", C_LootHistory.GetExpiration())
        A_Admin.AdvanceTime(1000)
        expect("1", C_LootHistory.GetNumItems())
        "#,
    )
    .unwrap();
}

#[test]
fn a_bad_index_gives_no_result_and_a_bad_type_is_an_error() {
    party_env()
        .exec(
            r#"
            start(77)
            for _, index in ipairs({0, -1, 2}) do
                expect("0", select('#', C_LootHistory.GetItem(index)))
                expect("0", select('#', player(index, 1)))
            end
            expect("0", select('#', player(1, 4)))
            expect("0", select('#', C_LootHistory.CanMasterLoot(1, 1)))
            expect("0", select('#', C_LootHistory.GiveMasterLoot(1, 1)))
            for _, name in ipairs({
                "GetItem", "GetPlayerInfo", "CanMasterLoot", "GiveMasterLoot", "SetExpiration",
            }) do
                local ok, message = pcall(C_LootHistory[name], {}, 1)
                assert(not ok and message:find("Usage: C_LootHistory." .. name, 1, true), name)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn the_stock_window_shows_the_winner() {
    let env = classic_env();
    env.exec(PARTY).unwrap();
    env.exec(
        r#"
        ToggleLootHistoryFrame()
        assert(LootHistoryFrame:IsShown())
        start(77)
        local row = LootHistoryFrame.itemFrames[1]
        expect("true 77 " .. Link, row:IsShown(), row.rollID, row.itemLink)
        A_Admin.EndLootRoll(77, {winner = 2, players = {[2] = {rollType = 1, roll = 87}}})
        expect("true Thrynn 87", row.WinnerName:IsShown(), row.WinnerName:GetText(), row.WinnerRoll:GetText())
        "#,
    )
    .unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

/// A loot window with Thunderfury, which binds, and a second item. Contract:
/// docs/specs/party-loot-method.md.
fn loot_window_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(PARTY).unwrap();
    env.exec(
        r#"
        A_Admin.ClearLoot()
        A_Admin.AddLootItem(19019, 1)
        A_Admin.AddLootItem(118, 1)
        A_Admin.OpenLoot(false)
        assert(LootFrame:IsShown() and LootButton1:IsShown() and LootButton2:IsShown())
        "#,
    )
    .unwrap();
    env
}

#[test]
fn an_item_that_binds_asks_before_the_player_takes_it() {
    let env = loot_window_env();
    env.exec(
        r#"
        LootButton1:Click()
        local dialog = select(2, StaticPopup_Visible('LOOT_BIND'))
        assert(dialog and GetItemCount(19019) == 0)
        dialog:GetButton1():Click()
        assert(GetItemCount(19019) == 1 and not LootButton1:IsShown())
        local potions = GetItemCount(118)
        LootButton2:Click()
        assert(GetItemCount(118) == potions + 1, 'the second slot keeps its index')
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_master_looter_gives_an_item_to_a_member() {
    let env = loot_window_env();
    env.exec(
        r#"
        assert(not IsMasterLooter() and GetMasterLootCandidate(1, 1) == nil)
        C_PartyInfo.SetLootMethod(Enum.LootMethod.Masterlooter, UnitName('player'))
        assert(IsMasterLooter())
        LootButton1:Click()
        assert(MasterLooterFrame:IsShown())
        local names, thrynn = 0, nil
        for key, frame in pairs(MasterLooterFrame) do
            if type(key) == 'string' and key:match('^player%d+$') and frame:IsShown() then
                names = names + 1
                if frame.Name:GetText() == 'Thrynn' then thrynn = frame end
            end
        end
        assert(names == 3 and thrynn, names)
        thrynn:Click()
        local dialog = select(2, StaticPopup_Visible('CONFIRM_LOOT_DISTRIBUTION'))
        dialog:GetButton1():Click()
        assert(GetItemCount(19019) == 0 and not LootSlotHasItem(1))
        assert(not LootButton1:IsShown() and LootButton2:IsShown())
        assert(GetMasterLootCandidate(2, 1) == nil, 'a common item is below the threshold')
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
