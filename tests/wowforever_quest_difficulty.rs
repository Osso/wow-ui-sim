//! Supplied quest difficulty on declared profiles, plus Forever title consumers.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn supplied_difficulty_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    #[cfg(feature = "client-wowforever")]
    crate::quest_scenario::supply(&env);
    env
}

#[test]
fn forever_quest_difficulty_raw_publication_reads_seed_and_live_state() {
    let env = supplied_difficulty_env();
    env.exec(
        r##"
        local get = rawget(C_QuestLog, "GetQuestDifficultyLevel")
        assert(type(get) == "function", "raw quest difficulty publication")
        for _, id in ipairs({80000, 80001, 90001, 90101}) do
            assert(select("#", get(id)) == 1)
            assert(get(id) == 80)
        end
        "##,
    )
    .unwrap();
    {
        let mut state = env.state().borrow_mut();
        let entry = state
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|entry| entry.quest_id == 80000)
            .unwrap();
        entry.level = 37;
    }
    let level: i32 = env
        .eval("return C_QuestLog.GetQuestDifficultyLevel(80000)")
        .unwrap();
    assert_eq!(level, 37);
    {
        let mut state = env.state().borrow_mut();
        let entry = state
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|entry| entry.quest_id == 80000)
            .unwrap();
        entry.quest_id = 456789;
        entry.level = 23;
    }
    let level: i32 = env
        .eval("return C_QuestLog.GetQuestDifficultyLevel(456789)")
        .unwrap();
    assert_eq!(level, 23);
    let fresh = supplied_difficulty_env();
    fresh
        .exec(
            r#"
        local get = rawget(C_QuestLog, "GetQuestDifficultyLevel")
        assert(type(get) == "function")
        assert(get(80000) == 80, "fresh environment owns independent seed")
        assert(not pcall(get, 456789), "other environment's row must not leak")
        "#,
        )
        .unwrap();
}

#[test]
fn forever_quest_difficulty_rejects_invalid_and_unrepresented_ids_explicitly() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local get = rawget(C_QuestLog, "GetQuestDifficultyLevel")
        assert(type(get) == "function")
        local function rejects(value)
            local ok, err = pcall(get, value)
            assert(not ok, "invalid or missing data must fail")
            assert(type(err) == "string" and err:find("C_QuestLog.GetQuestDifficultyLevel", 1, true))
            assert(err:find("questID", 1, true))
        end
        local ok, err = pcall(get)
        assert(not ok and err:find("questID", 1, true))
        rejects(nil)
        for _, value in ipairs({"80000", false, {}, 80000.5, 0/0, math.huge, -math.huge, 2147483648}) do
            rejects(value)
        end
        for _, value in ipairs({-1, 0, 80002, 999999}) do
            rejects(value)
        end
        local absent, message = pcall(get, 999999)
        assert(not absent and message:find("999999", 1, true))
        "#,
    )
    .unwrap();
    env.state().borrow_mut().quest_log_entries.entries.clear();
    env.exec(
        r#"
        local ok, err = pcall(C_QuestLog.GetQuestDifficultyLevel, 80000)
        assert(not ok and err:find("80000", 1, true), "removed row must not use catalog/default")
        "#,
    )
    .unwrap();
}

#[test]
fn declared_profile_quest_difficulty_missing_inputs_prepare_fair() {
    let env = WowLuaEnv::new().unwrap();
    // WM89 §4: a quest ID below 1 and an unknown quest ID prepare Fair, not an error.
    env.exec(
        r#"
        local fair = Enum.RelativeContentDifficulty.Fair
        for _, id in ipairs({ 0, -1, 999999 }) do
            assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(id) == fair, id)
        end
        "#,
    )
    .expect("missing quest rows must prepare Fair");
    env.state().borrow_mut().player.present = false;
    env.exec(
        r#"
        assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(80000)
            == Enum.RelativeContentDifficulty.Fair)
        "#,
    )
    .expect("a missing player must prepare Fair");
    {
        let mut state = env.state().borrow_mut();
        state.player.present = true;
        state.quest_log_entries.entries.clear();
    }
    env.exec(
        r#"
        assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(80000)
            == Enum.RelativeContentDifficulty.Fair)
        "#,
    )
    .expect("removed rows must prepare Fair, not use a catalog default");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_quest_difficulty_stored_level_without_tuning() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.player.level = 50;
        let base = state.quest_log_entries.entries[0].clone();
        state.quest_log_entries.entries = [45, 44, 52, 53, 55]
            .into_iter()
            .enumerate()
            .map(|(index, level)| {
                let mut row = base.clone();
                row.quest_id = 51000 + index as i32;
                row.level = level;
                row
            })
            .collect();
    }
    // WM89 §4: without a ContentTuning record Forever compares the stored quest level, and
    // §3 keeps inclusive Easy at the absent-row boundary of 5.
    env.exec(
        r#"
        local expected = { 'Easy', 'Trivial', 'Fair', 'Difficult', 'Impossible' }
        for i, name in ipairs(expected) do
            assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(50999 + i)
                == Enum.RelativeContentDifficulty[name], name)
        end
        "#,
    )
    .expect("the stored quest level must drive the Forever difference");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_quest_difficulty_absent_curve_boundaries() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.player.level = 80;
        let base = state.quest_log_entries.entries[0].clone();
        state.quest_log_entries.entries = [78, 77, 76, 75, 74]
            .into_iter()
            .enumerate()
            .map(|(index, level)| {
                let mut row = base.clone();
                row.quest_id = 50000 + index as i32;
                row.level = level;
                row
            })
            .collect();
    }
    load_forever_title_consumer(&env);
    // WM89: five is the absent-configuration range, not a known populated curve value.
    env.exec(
        r#"
        local expected = { 'Fair', 'Easy', 'Easy', 'Easy', 'Trivial' }
        local colors = { 'difficult', 'standard', 'standard', 'standard', 'trivial' }
        for i, name in ipairs(expected) do
            local difficulty = C_PlayerInfo.GetContentDifficultyQuestForPlayer(49999 + i)
            assert(GetDifficultyColor(difficulty) == QuestDifficultyColors[colors[i]], colors[i])
            assert(difficulty == Enum.RelativeContentDifficulty[name], name)
        end
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
fn load_forever_title_consumer(env: &WowLuaEnv) {
    // Explicit test dependencies, not alternate production implementations.
    env.exec(
        r#"
        DifficultyUtil = {}
        QuestDifficultyColors = {difficult={r=0.2, g=0.4, b=0.6}, standard={}, trivial={}}
        QuestDifficultyHighlightColors = {difficult={r=0.3, g=0.5, b=0.7}}
        CVarCallbackRegistry = {enabled=true}
        function CVarCallbackRegistry:GetCVarValueBool(name)
            assert(name == "showQuestDifficultyColor")
            return self.enabled
        end
        function { r = r, g = g, b = b, a = a }
            assert(r == 0.2 and g == 0.4 and b == 0.6 and a == 1)
            return {WrapTextInColorCode=function(self, text) return "|cff336699" .. text .. "|r" end}
        end
        "#,
    )
    .unwrap();
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    for file in [
        "Blizzard_FrameXMLUtil/Mainline/DifficultyUtil.lua",
        "Blizzard_FrameXMLUtil/Camelot/QuestUtilsOverrides.lua",
    ] {
        let source =
            std::fs::read_to_string(cache.join(file)).expect("synced whole Forever consumer");
        env.exec(&source).unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_quest_difficulty_whole_vendor_title_consumer_uses_live_level() {
    let env = crate::quest_scenario::new_env();
    {
        let mut state = env.state().borrow_mut();
        state.player.level = 37;
        for entry in &mut state.quest_log_entries.entries {
            if entry.quest_id == 80000 || entry.quest_id == 80001 {
                entry.level = 37;
            }
            if entry.quest_id == 80001 {
                entry.tag_id = Some(1);
            }
        }
    }
    load_forever_title_consumer(&env);
    env.exec(
        r#"
        assert(C_QuestLog.IsEliteQuest(999999) == false)
        assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(80000) == Enum.RelativeContentDifficulty.Fair)
        assert(SetQuestTitleLevelAndDifficultyColor(80000, "Expedition") == "|cff336699[37] Expedition|r")
        assert(SetQuestTitleLevelAndDifficultyColor(80001, "Gates") == "|cff336699[37+] Gates|r")
        CVarCallbackRegistry.enabled = false
        assert(SetQuestTitleLevelAndDifficultyColor(80000, "Expedition") == "[37] Expedition")
        assert(SetQuestTitleLevelAndDifficultyColor(80001, "Gates") == "[37+] Gates")

        local eliteID = secretwrap(80001)
        assert(C_QuestLog.IsEliteQuest(eliteID))
        assert(C_PlayerInfo.GetContentDifficultyQuestForPlayer(eliteID) == Enum.RelativeContentDifficulty.Fair)

        local function taintedQuery(query)
            debug.setstacktaint("QuestDifficultyProbe")
            return query(eliteID)
        end
        assert(not pcall(taintedQuery, C_QuestLog.IsEliteQuest))
        assert(not pcall(taintedQuery, C_PlayerInfo.GetContentDifficultyQuestForPlayer))
        "#,
    )
    .unwrap();
}
