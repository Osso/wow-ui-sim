//! The quests of the shown map, and their order on the world map and the watch frame.

use super::{open_env, run};
use wow_ui_sim::lua_api::WowLuaEnv;

/// `WorldMapArea` ID and zone name.
type Zone = (i32, &'static str);
const ELWYNN: Zone = (30, "Elwynn Forest");
const DUN_MOROGH: Zone = (27, "Dun Morogh");

/// `(quest ID, complete, zone)` of one supplied quest.
type Supplied = (i32, bool, Zone);

const ASSERTIONS: &str = r#"
local function joined(complete, open)
    local ids = {}
    for _, id in ipairs(complete) do ids[#ids + 1] = id end
    for _, id in ipairs(open) do ids[#ids + 1] = id end
    return ids
end

local function hidden(name)
    return not _G[name] or not _G[name]:IsShown()
end

-- The map list and its icons hold the `complete` quests first, then the `open` ones.
function AssertMapQuests(complete, open)
    local ids = joined(complete, open)
    assert(QuestMapUpdateAllQuests() == #ids, "count " .. QuestMapUpdateAllQuests())
    assert(WorldMapFrame.numQuests == #ids, "listed " .. tostring(WorldMapFrame.numQuests))
    for i, id in ipairs(ids) do
        local questID, row = QuestPOIGetQuestIDByVisibleIndex(i)
        assert(questID == id, i .. ": " .. tostring(questID))
        assert(GetQuestLogTitle(row) == "Quest " .. id, "row " .. row)
        local frame = _G["WorldMapQuestFrame" .. i]
        assert(frame:IsShown() and frame.questId == id, "frame " .. i)
        local kind, number = 4, i
        if i > #complete then kind, number = 1, i - #complete end
        assert(frame.poiIcon == _G["poiWorldMapPOIFrame" .. kind .. "_" .. number], "icon " .. i)
        assert(frame.poiIcon.questId == id, "icon quest " .. i)
    end
    assert(QuestPOIGetQuestIDByVisibleIndex(#ids + 1) == nil)
    assert(hidden("poiWorldMapPOIFrame4_" .. #complete + 1), "extra complete icon")
    assert(hidden("poiWorldMapPOIFrame1_" .. #open + 1), "extra numbered icon")
end

-- Watch frame icons: complete on the map (2), open on the map (1), complete elsewhere (3).
function AssertWatchIcons(inside, open, outside)
    for kind, ids in pairs({ [2] = inside, [1] = open, [3] = outside }) do
        for i, id in ipairs(ids) do
            local icon = _G["poiWatchFrameLines" .. kind .. "_" .. i]
            assert(icon and icon:IsShown() and icon.questId == id, "watch " .. kind .. "_" .. i)
        end
        assert(hidden("poiWatchFrameLines" .. kind .. "_" .. #ids + 1), "extra watch " .. kind)
    end
end
"#;

/// The world map open on Elwynn Forest.
fn open_zone_map() -> WowLuaEnv {
    let env = open_env();
    run(&env, ASSERTIONS);
    run(
        &env,
        r#"A_Admin.SetZone("Elwynn Forest", 12); ToggleFrame(WorldMapFrame)"#,
    );
    env
}

/// Replaces the quest log with copies of its first quest, which has objectives.
fn supply_log(env: &WowLuaEnv, quests: &[Supplied]) {
    let mut sim = env.state().borrow_mut();
    let log = &mut sim.quest_log_entries;
    let template = log.entries[0].clone();
    let progress = log.objective_progress[&template.quest_id].clone();
    log.entries.clear();
    for &(quest_id, complete, (map_area, zone)) in quests {
        let mut quest = template.clone();
        quest.quest_id = quest_id;
        quest.title = format!("Quest {quest_id}");
        quest.is_complete = complete;
        quest.wrath.zone = Some(zone.into());
        quest.wrath.map_area = Some((map_area, 0));
        log.objective_progress.insert(quest_id, progress.clone());
        log.entries.push(quest);
    }
}

fn update_quest_log(env: &WowLuaEnv) {
    env.fire_event("QUEST_LOG_UPDATE")
        .expect("quest log update");
}

fn show_log(env: &WowLuaEnv, quests: &[Supplied]) {
    supply_log(env, quests);
    update_quest_log(env);
}

#[test]
fn map_lists_complete_quests_before_open_ones() {
    let env = open_zone_map();
    show_log(&env, &[(81001, true, ELWYNN), (81002, true, ELWYNN)]);
    run(&env, "AssertMapQuests({ 81001, 81002 }, {})");
    show_log(&env, &[(81001, false, ELWYNN), (81002, false, ELWYNN)]);
    run(&env, "AssertMapQuests({}, { 81001, 81002 })");
    show_log(
        &env,
        &[
            (81001, false, ELWYNN),
            (81002, true, ELWYNN),
            (81003, false, ELWYNN),
            (81004, true, ELWYNN),
        ],
    );
    run(&env, "AssertMapQuests({ 81002, 81004 }, { 81001, 81003 })");
    show_log(&env, &[]);
    run(&env, "AssertMapQuests({}, {})");
}

#[test]
fn map_counts_a_failed_quest_as_open_and_one_without_objectives_as_complete() {
    let env = open_zone_map();
    supply_log(&env, &[(81001, true, ELWYNN), (81002, false, ELWYNN)]);
    {
        let mut sim = env.state().borrow_mut();
        let log = &mut sim.quest_log_entries;
        log.entries[0].is_failed = true;
        log.objective_progress.remove(&81002);
    }
    update_quest_log(&env);
    run(&env, "AssertMapQuests({ 81002 }, { 81001 })");
}

#[test]
fn map_and_watch_frame_follow_the_zone_of_the_map() {
    let env = open_zone_map();
    show_log(
        &env,
        &[
            (81001, false, DUN_MOROGH),
            (81002, false, ELWYNN),
            (81003, true, DUN_MOROGH),
            (81004, true, ELWYNN),
        ],
    );
    run(
        &env,
        "for row = 1, GetNumQuestLogEntries() do AddQuestWatch(row) end",
    );
    update_quest_log(&env);
    run(
        &env,
        r#"
        AssertMapQuests({ 81004 }, { 81002 })
        AssertWatchIcons({ 81004 }, { 81002 }, { 81003 })
        SetMapByID(27)
        AssertMapQuests({ 81003 }, { 81001 })
        AssertWatchIcons({ 81003 }, { 81001 }, { 81004 })
        SetMapZoom(2)
        AssertMapQuests({}, {})
        AssertWatchIcons({}, {}, { 81003, 81004 })
        "#,
    );
}
