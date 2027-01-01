pub(super) use sim_social::c_api::pvp_match_type::register;
pub(crate) use sim_social::c_api::pvp_match_type::register_admin;
mod scoreboard;
#[cfg(modern_retail_api)]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) use scoreboard::active_match_state;

#[cfg(all(test, not(feature = "client-wrath")))]
const PVP_PREDICATE_PROBE: &str = r##"
        assert(C_PvP.IsInBrawl() == false)
        assert(C_PvP.IsSoloShuffle() == false)
        assert(select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
        A_Admin.SetBattlefieldArena(true)
        A_Admin.SetPvPMatch({ brawl = true, soloShuffle = true, factional = false })
        assert(C_PvP.IsInBrawl() == true)
        assert(C_PvP.IsSoloShuffle() == true)
        A_Admin.SetPvPMatch({ brawl = false, soloShuffle = false, factional = false })
        assert(C_PvP.IsInBrawl() == false)
        A_Admin.SetBattlefieldArena(false)
    "##;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn pvp_predicates_are_state_backed_and_arena_cc_returns_zero_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(PVP_PREDICATE_PROBE)
        .unwrap();
}
