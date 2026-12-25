//! One watched faction, so that the second status bar shows. Only the shipped scenario has one.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Host input for one watched ordinary faction. Retail and Forever back
/// `C_Reputation` with the empty host-fed model since 8fd3fd2819, so tests that
/// need a watched reputation supply it through `A_Admin.SetReputationFactions`
/// (docs/admin-api/reputation.md).
const WATCHED_REPUTATION_LUA: &str = r#"
    A_Admin.SetReputationFactions({ {
        factionID = 2590, name = "Council of Dornogal", reaction = 5,
        currentReactionThreshold = 3000, nextReactionThreshold = 9000,
        currentStanding = 4500, isWatched = true,
    } })
"#;

pub fn supply_watched_reputation(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        env.exec(WATCHED_REPUTATION_LUA)
            .expect("A_Admin.SetReputationFactions accepts one watched faction");
    }
    #[cfg(not(modern_retail_api))]
    {
        fill_watched_reputation(&mut env.state().borrow_mut());
        env.fire_event("UPDATE_FACTION")
            .expect("the reputation bar reads the watched faction");
    }
}

/// The classic clients have no admin input for their list and start without a watched faction.
#[cfg(feature = "client-mists")]
fn fill_watched_reputation(state: &mut wow_ui_sim::lua_api::state::SimState) {
    state.reputation.factions = vec![wow_ui_sim::c_api::reputation_model::ReputationFaction {
        faction_id: 1269,
        name: Some("Golden Lotus".to_owned()),
        reaction: 5,
        bottom: 3_000,
        top: 9_000,
        standing: 4_500,
        reputation_index: Some(167),
        ..Default::default()
    }];
    state.watched_reputation_slot = Some(167);
}

/// Wrath, Era and Anniversary read `SimState.factions`.
#[cfg(all(not(modern_retail_api), not(feature = "client-mists")))]
fn fill_watched_reputation(state: &mut wow_ui_sim::lua_api::state::SimState) {
    state.factions = vec![wow_ui_sim::lua_api::state::FactionEntry {
        faction_id: 72,
        name: "Stormwind".into(),
        standing: 5,
        bottom: 3_000,
        top: 9_000,
        earned: 4_500,
        has_rep: true,
        is_watched: true,
        ..Default::default()
    }];
    state.watched_faction_index = 1;
}
