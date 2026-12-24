#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// No other player exists, so the invited one joins at once, as on the classics.
#[test]
fn c_party_info_invite_unit_adds_the_player_to_the_party() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.party_members.clear();
        sim.party_group_active = false;
        sim.party_is_raid = None;
        sim.party_leader_index = None;
    }
    env.exec(
        r##"
        A_Admin.SetManualClock(100)
        observedEvents = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("GROUP_ROSTER_UPDATE")
        listener:RegisterEvent("PARTY_INVITE_REQUEST")
        listener:SetScript("OnEvent", function(_, event)
            observedEvents[#observedEvents + 1] = event
        end)

        assert(not pcall(C_PartyInfo.InviteUnit))
        assert(select("#", C_PartyInfo.InviteUnit("Target-Realm")) == 0)
        A_Admin.AdvanceTime(.1)
        assert(IsInGroup() and GetNumGroupMembers() == 2 and UnitIsGroupLeader("player"))
        assert(table.concat(observedEvents, ",") == "GROUP_ROSTER_UPDATE")

        C_PartyInfo.InviteUnit("Target-Realm")
        A_Admin.AdvanceTime(.1)
        assert(GetNumGroupMembers() == 2 and #observedEvents == 1, "a member is not invited again")
        for _, name in ipairs({"Bea", "Cy", "Dee", "Eve"}) do C_PartyInfo.InviteUnit(name) end
        assert(GetNumGroupMembers() == 5 and not IsInRaid(), "a party has five members")
        "##,
    )
    .expect("the documented invite call fills the party");
}
