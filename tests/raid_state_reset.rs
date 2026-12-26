//! Leaving a group ends the raid and clears main tank and main assist.
#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const MAKE_RAID: &str = r#"
function MakeGroup()
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
end
function MakeRaid()
    MakeGroup();
    (ConvertToRaid or C_PartyInfo.ConvertToRaid)()
end
MakeRaid()
SetPartyAssignment("MAINTANK", "Thrynn")
assert(GetPartyAssignment("MAINTANK", "Thrynn"))
"#;

fn assert_raid_state_is_cleared_by(leave: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(MAKE_RAID).unwrap();
    env.exec(leave).unwrap();
    env.exec("MakeGroup()").unwrap();
    let is_raid = env.state().borrow().party_is_raid;
    assert_eq!(is_raid, None, "{leave}: the new group is a party");
    env.exec("MakeRaid(); assert(not GetPartyAssignment('MAINTANK', 'Thrynn'))")
        .unwrap();
}

#[test]
fn leaving_the_group_clears_the_raid_state() {
    assert_raid_state_is_cleared_by(if cfg!(modern_retail_api) {
        "C_PartyInfo.LeaveParty()"
    } else {
        "LeaveParty()"
    });
}

#[test]
fn an_empty_roster_clears_the_raid_state() {
    assert_raid_state_is_cleared_by("A_Admin.SetPartySize(0)");
}
