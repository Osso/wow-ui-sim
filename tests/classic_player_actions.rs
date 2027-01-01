#![cfg(classic_client_api)]
//! The player actions of Mists, Era and Anniversary. Stock consumers: the bindings TOGGLESHEATH,
//! FOLLOWTARGET and DISMOUNT, and `/follow` and `/dismount`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_toggle_changes_the_sheath_state_and_the_self_highlight() {
    run(r#"
        assert(GetSheathState() == 1, "weapons start sheathed")
        ToggleSheath()
        assert(GetSheathState() == 2)
        ToggleSheath()
        assert(GetSheathState() == 1)
        local first = ToggleSelfHighlight()
        assert(ToggleSelfHighlight() == not first)
    "#);
}

#[test]
fn a_followed_party_member_and_the_end_raise_their_events() {
    run(r#"
        A_Admin.SetPartySize(2)
        local events = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("AUTOFOLLOW_BEGIN")
        watcher:RegisterEvent("AUTOFOLLOW_END")
        watcher:SetScript("OnEvent", function(_, event, name)
            events[#events + 1] = event .. ":" .. tostring(name)
        end)
        FollowUnit("player")
        assert(#events == 0, "the player does not follow the player")
        FollowUnit("party1")
        A_Admin.EndAutoFollow()
        assert(events[1] == "AUTOFOLLOW_BEGIN:" .. UnitName("party1"), events[1])
        assert(events[2] == "AUTOFOLLOW_END:nil", events[2])
    "#);
}

#[test]
fn dismount_and_the_player_states_follow_the_host() {
    run(r#"
        A_Admin.SetMounted(true)
        assert(IsMounted())
        Dismount()
        assert(not IsMounted())
        assert(not IsOutOfBounds() and not UnitIsControlling("player"))
        A_Admin.SetOutOfBounds(true)
        A_Admin.SetControllingUnit(true)
        assert(IsOutOfBounds() and UnitIsControlling("player"))
        assert(GetAllowLowLevelRaid() == false)
        SetAllowLowLevelRaid(true)
        assert(GetAllowLowLevelRaid() == true)
    "#);
}

#[test]
fn old_queries_of_retail_answer_from_the_same_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        CreateNewRaidProfile("Healers")
        SetRaidProfileOption("Healers", "displayPets", true)
        assert(GetRaidProfileOption("Healers", "displayPets") == true)

        GuildControlSetRank(2)
        assert(GuildControlGetRank() == 2)

        PlaceRaidMarker(3)
        assert(IsRaidMarkerActive(3))
        ClearRaidMarker()
        assert(not IsRaidMarkerActive(3))

        assert(UnitInPhase("player") and not UnitInPhase("party4"))
        assert(AreHighResTexturesAvailable())
        assert(NUM_LE_ITEM_QUALITYS == 9 and LE_UNIT_STAT_SPIRIT == 5)
        "#,
    )
    .unwrap();
}
