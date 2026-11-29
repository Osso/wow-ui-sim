//! Explicit simulator-authored quest inputs for tests that previously used the
//! shared Retail scenario. No gameplay default or Camelot catalog is replaced.

use wow_ui_sim::c_api::quest_objectives::{QuestObjective, QuestObjectiveProgress};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{QuestLogEntry, QuestScenario};

pub const HOME_MAP: i32 = 1436; // Westfall
pub const TASK_MAP: i32 = 1429; // Elwynn Forest

pub fn new_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    supply(&env);
    env
}

pub fn supply(env: &WowLuaEnv) {
    let mut scenario = QuestScenario::default();
    scenario.entries = vec![
        ordinary(80000, "The Lost Expedition", false, Some((0.45, 0.35))),
        ordinary(80001, "Defending the Gates", true, None),
        task(90001, TASK_MAP, "Glittering Geodes", (0.52, 0.63)),
        task(90101, HOME_MAP, "Earthen Relic Recovery", (0.62, 0.58)),
    ];
    scenario.completed.extend([79999, 80001]);
    supply_ordinary_details(&mut scenario);
    supply_map_tasks(&mut scenario);
    env.supply_quest_scenario(scenario).unwrap();
    env.exec("TEST_QUEST_MAP=1436; TEST_TASK_MAP_A=1429; TEST_TASK_MAP_B=1426; TEST_TASK_MAP_C=1433; TEST_TASK_MAPS={1436,1432,1431,1429,1426,1433,1411}").unwrap();
}

fn ordinary(id: i32, title: &str, complete: bool, waypoint: Option<(f64, f64)>) -> QuestLogEntry {
    let mut row = QuestLogEntry::new_supplied(id, title.into(), complete);
    row.level = 80;
    row.map_id = Some(HOME_MAP);
    row.tag_id = Some(0);
    row.waypoint = waypoint;
    row
}

fn task(id: i32, map: i32, title: &str, position: (f64, f64)) -> QuestLogEntry {
    let mut row = ordinary(id, title, false, Some(position));
    row.map_id = Some(map);
    row.is_world_quest = true;
    row.is_replayable = true;
    row.info_flags.is_task = true;
    row.tag_id = Some(2);
    row
}

fn objective(text: &str, kind: &str, value: i32, required: i32) -> QuestObjective {
    QuestObjective {
        text: text.into(),
        objective_type: kind.into(),
        finished: value == required,
        num_fulfilled: value,
        num_required: required,
        criteria_id: None,
    }
}

fn ordinary_details() -> [(i32, &'static str, Vec<QuestObjective>); 3] {
    [
        (
            80000,
            "An old journal found near the quarry entrance describes an Ironforge expedition that went missing decades ago. Scattered relics hint at their path deeper underground. Collect what remains and piece together what happened.",
            vec![
                objective("Ironforge Relics collected: 3/5", "item", 3, 5),
                objective("Explore the Old Quarry", "event", 0, 1),
            ],
        ),
        (
            80001,
            "The Stormwind gate guards are under constant pressure from the gnoll raiders that have been sighted along the forest road. Lend your strength to the defense until reinforcements arrive from Goldshire.",
            vec![objective(
                "Stormwind Guards defended: 7/10",
                "monster",
                7,
                10,
            )],
        ),
        (
            80002,
            "The quartermaster at the forward camp is running low on provisions. Gather supplies from the nearby farmsteads and deliver them before nightfall.",
            vec![
                objective("Supplies gathered: 5/5", "item", 5, 5),
                objective("Deliver to Quartermaster", "event", 0, 1),
            ],
        ),
    ]
}

fn supply_ordinary_details(scenario: &mut QuestScenario) {
    for (id, description, objectives) in ordinary_details() {
        scenario.descriptions.insert(id, description.into());
        scenario.objectives.insert(
            id,
            QuestObjectiveProgress {
                objectives,
                ..Default::default()
            },
        );
    }
}

fn supply_map_tasks(scenario: &mut QuestScenario) {
    for (id, map, x, y, title, count) in [
        (90101, HOME_MAP, 0.45, 0.35, "Earthen Relic Recovery", 1),
        (90102, HOME_MAP, 0.62, 0.58, "Arathi Signal Fires", 2),
        (90103, 1432, 0.40, 0.50, "Crystal Shard Collection", 3),
        (90104, 1431, 0.55, 0.45, "Kobold Tunnel Collapse", 1),
        (90001, TASK_MAP, 0.52, 0.63, "Glittering Geodes", 1),
        (90002, TASK_MAP, 0.38, 0.41, "Temporal Rift Collapse", 1),
        (90003, 1426, 0.47, 0.55, "Frozen Tuskarr Supplies", 3),
        (90004, 1426, 0.62, 0.32, "Brackenhide Gnolls", 1),
        (90005, 1433, 0.71, 0.48, "Storm-Charged Hunt", 1),
        (90006, 1433, 0.35, 0.62, "Centaur Caravan Defense", 2),
        (90007, 1411, 0.58, 0.70, "Lava Surge Containment", 1),
        (90008, 1411, 0.44, 0.35, "Djaradin Weapon Cache", 2),
    ] {
        scenario.map_tasks.push(task(id, map, title, (x, y)));
        scenario.objectives.insert(
            id,
            QuestObjectiveProgress {
                declared_objective_count: Some(count),
                ..Default::default()
            },
        );
    }
}
