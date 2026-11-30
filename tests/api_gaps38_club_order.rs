//! Original Battle.net community sorting through the member model.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::club_model::{MEMBER, Member};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn original_community_sort_uses_member_display_names() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_FrameXMLUtil"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
            let id = seed_members(env);
            env.exec(&format!(r#"
                local club = '{}'
                local source = debug.getinfo(CommunitiesUtil.SortMemberInfo, "S").source
                assert(source:find("CommunitiesUtil.lua", 1, true))
                local a = C_Club.GetMemberInfo(club, '21')
                local b = C_Club.GetMemberInfo(club, '39')
                local c = C_Club.GetMemberInfo(club, '17')
                for _, input in ipairs({{ {{a,b,c}}, {{c,a,b}} }}) do
                    local result = CommunitiesUtil.SortMemberInfo(club, input)
                    assert(result[1].name == 'Aster' and result[2].name == 'Birch' and result[3].name == 'Cedar')
                end
            "#, id)).unwrap();
        },
    );
}

fn seed_members(env: &WowLuaEnv) -> String {
    let id: String = env
        .eval(
            r#"
        C_Club.CreateClub('Sort test', 'Sort', '', Enum.ClubType.BattleNet, 0)
        for _, club in ipairs(C_Club.GetSubscribedClubs()) do
            if club.name == 'Sort test' then return club.clubId end
        end
    "#,
        )
        .unwrap();
    let mut sim = env.state().borrow_mut();
    let club = sim.clubs.clubs.get_mut(&id).unwrap();
    club.members.extend([
        Member::new("21", "Cedar", MEMBER, false),
        Member::new("39", "Aster", MEMBER, false),
        Member::new("17", "Birch", MEMBER, false),
    ]);
    id
}
