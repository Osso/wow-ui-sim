#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

use wow_ui_sim::lua_api::{FactionParagonInfo, WowLuaEnv};

fn supply_rewards(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.major_factions.entry(2590).or_default().faction_id = 2590;
    sim.major_factions.remove(&47);
    sim.reputation.paragon.qualified.insert(2590);
    sim.faction_paragon.insert(
        2590,
        FactionParagonInfo {
            current_value: 12500,
            threshold: 10000,
            reward_quest_id: 53982,
            has_reward_pending: true,
            too_low_level_for_paragon: false,
            paragon_storage_level: 3,
        },
    );
}

#[test]
fn original_panel_displays_pending_paragon_reward() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    supply_rewards(&env);
    let supply = if cfg!(feature = "client-ptr") {
        "local function supply(rows) __wow_reputation_state.factions = rows end"
    } else {
        "local supply = A_Admin.SetReputationFactions"
    };
    env.exec(&[supply, r#"
            local function row(id, name)
                return {factionID=id, name=name, description=name, reaction=8,
                    currentReactionThreshold=42000, nextReactionThreshold=43000, currentStanding=42500}
            end
            supply({row(2590,'Council of Dornogal'), row(47,'Ironforge')})
        "#].join("\n")).unwrap();
    env.exec(include_str!("fixtures/reputation/paragon.lua"))
        .unwrap();
    check_catalog_without_reward(&env);
}

fn check_catalog_without_reward(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.reputation.paragon.catalog.insert(2590);
        sim.reputation.paragon.qualified.remove(&2590);
    }
    env.exec(
        r#"
        assert(C_Reputation.IsMajorFaction(2590))
        assert(not C_Reputation.IsFactionParagonForCurrentPlayer(2590))
        assert(select('#', C_Reputation.GetFactionParagonInfo(2590)) == 6)
    "#,
    )
    .unwrap();
    env.state().borrow_mut().faction_paragon.remove(&2590);
    env.exec(
        r#"
        assert(C_Reputation.IsFactionParagon(2590))
        assert(select('#', C_Reputation.GetFactionParagonInfo(2590)) == 0)
    "#,
    )
    .unwrap();
}
