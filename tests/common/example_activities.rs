//! Group-finder activities that tests use, by their name in the client.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile, DEFAULT_MAX_PLAYER_LEVEL};
use wow_ui_sim::lua_api::WowLuaEnv;

const RETAIL: &[(&str, &str)] = &[
    ("dungeon", "Ruby Life Pools (Mythic Keystone)"),
    ("secondDungeon", "Altar of Fangs (Mythic Keystone)"),
    ("thirdDungeon", "Murder Row (Mythic Keystone)"),
    // Not recommended.
    ("oldDungeon", "Scholomance (Normal)"),
    ("raid", "The Venomous Abyss (Normal)"),
    ("heroicRaid", "The Venomous Abyss (Heroic)"),
    ("worldBosses", "World Bosses (Midnight)"),
    ("arena", "Arena (2v2)"),
    ("quests", "Harandar"),
    ("custom", "Custom PvE"),
];
const MISTS: &[(&str, &str)] = &[
    ("dungeon", "Temple of the Jade Serpent (Heroic)"),
    ("secondDungeon", "Scholomance (Heroic)"),
    ("raid", "Mogu'shan Vaults (25 Normal)"),
];
/// Era, Anniversary, Forever and Wrath.
const VANILLA: &[(&str, &str)] = &[
    ("dungeon", "Deadmines"),
    ("secondDungeon", "Wailing Caverns"),
    ("raid", "Molten Core"),
];

fn names() -> &'static [(&'static str, &'static str)] {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => RETAIL,
        ClientProfile::Mists => MISTS,
        _ => VANILLA,
    }
}

/// The activity ID of `role`, such as `dungeon` or `raid`.
pub fn example_activity(env: &WowLuaEnv, role: &str) -> u32 {
    let (_, name) = names().iter().find(|(key, _)| *key == role).expect(role);
    let sim = env.state().borrow();
    let mut rows = sim.lfg_activities.iter();
    rows.find(|row| row.full_name == *name)
        .expect(name)
        .activity_id
}

/// Makes the Lua table `ExampleActivity`: role -> activity ID. The player gets the level
/// that opens each of them.
pub fn name_example_activities(env: &WowLuaEnv) {
    env.state().borrow_mut().player.level = DEFAULT_MAX_PLAYER_LEVEL;
    env.exec("ExampleActivity = {}").unwrap();
    for (role, _) in names() {
        let id = example_activity(env, role);
        env.exec(&format!("ExampleActivity.{role} = {id}")).unwrap();
    }
}
