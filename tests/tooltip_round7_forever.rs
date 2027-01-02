//! Forever round-7 tooltip getters through original consumers.
//!
//! `GetPossession` follows the Forever action slot read by `GetPossessInfo(1)`;
//! `GetQuestLogSpecialItem` publishes an owned bag item for a supplied log
//! index (multiple copies publish the inventory-search result, VERIFIED
//! private-tooltip318-20261212/answer.md:13); `GetQuestPartyProgress`
//! reads the quest log and the party. Each populated case uses two distinct inputs so
//! a constant producer fails.

#![cfg(all(
    feature = "optional-tests",
    any(feature = "client-wowforever", feature = "client-retail")
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;

fn full_env() -> WowLuaEnv {
    tooltip_full_env_helpers::load_full_env_without_post_load()
}

// Retail reads the shared possession spell ID through `PossessButtonMixin`;
// this test pins the Forever action-slot path behind `GetPossessInfo(1)`.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_possession_hover_reads_the_forever_action_slot() {
    let env = full_env();
    env.exec(
        r#"
        local function requireSource(fn, suffix)
            local source = debug.getinfo(fn, 'S').source:gsub('\\', '/')
            assert(source:find(suffix, 1, true), source)
        end
        requireSource(PossessButtonMixin.OnEnter, 'PossessActionBar.lua')
        requireSource(GameTooltip.SetPossession, 'TooltipDataHandler.lua')
        A_Admin.SetPossessBarVisible(true)
        A_Admin.SetPossessActionSlot(1, [[Interface\Icons\Spell_Frost_FrostBolt02]], 116, true)
        A_Admin.FireEvent('UPDATE_POSSESS_BAR')
        local _, spellID = GetPossessInfo(1)
        assert(spellID == 116, 'fixture spell must reach GetPossessInfo(1)')
        local button = PossessActionBar.actionButtons[1]
        assert(button, 'original possess button must exist')
        GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
        button:GetScript('OnEnter')(button, true)
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetPossession', 'original possession accessor ran')
        assert(data and data.id == 116, 'possession tooltip must publish the action-slot spell')
        assert(data.lines[1].leftText == 'Frostbolt', 'first supplied spell is published')
        button:GetScript('OnLeave')(button)
        A_Admin.SetPossessActionSlot(1, [[Interface\Icons\Spell_Fire_FlameBolt]], 133, true)
        A_Admin.FireEvent('UPDATE_POSSESS_BAR')
        GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
        button:GetScript('OnEnter')(button, true)
        local replaced = GameTooltip:GetPrimaryTooltipData()
        assert(replaced and replaced.id == 133, 'replaced action-slot spell replaces the tooltip')
        assert(replaced.lines[1].leftText == 'Fireball', 'second supplied spell is published')
        "#,
    )
    .unwrap();
}

#[test]
fn forever_possession_empty_and_cancel_slots_publish_no_spell_tooltip() {
    let env = full_env();
    env.exec(
        r#"
        assert(select('#', C_TooltipInfo.GetPossession(1)) == 0, 'empty slot publishes nothing')
        assert(select('#', C_TooltipInfo.GetPossession(2)) == 0, 'cancel slot publishes no spell tooltip')
        A_Admin.SetPossessActionSlot(2, [[Interface\Icons\Ability_Hunter_BeastCall]], 883, true)
        A_Admin.SetPossessActionSlot(1, [[Interface\Icons\Spell_Frost_FrostBolt02]], 116, true)
        assert(select('#', C_TooltipInfo.GetPossession(2)) == 0, 'populated cancel slot still publishes nothing')
        local data = C_TooltipInfo.GetPossession(1)
        assert(data and data.id == 116, 'first slot still publishes its spell')
        "#,
    )
    .unwrap();
}

// The objective-tracker hover is only loaded in the Forever startup env
// used here; Retail covers the same getter through the tracker fixture
// in forever_visible_ui_16 and the cache-context audit test.
#[cfg(feature = "client-wowforever")]
#[test]
// VERIFIED (private-tooltip318-20261212/answer.md:13): multiple owned
// copies publish whatever single inventory search returns; no uniqueness
// requirement. Renamed from `..._requires_a_unique_owned_instance`.
fn forever_quest_special_item_hover_publishes_owned_instance() {
    let env = full_env();
    env.exec(
        r#"
        local function requireSource(fn, suffix)
            local source = debug.getinfo(fn, 'S').source:gsub('\\', '/')
            assert(source:find(suffix, 1, true), source)
        end
        requireSource(QuestObjectiveItemButtonMixin.OnEnter, 'Blizzard_ObjectiveTrackerShared.lua')
        requireSource(GameTooltip.SetQuestLogSpecialItem, 'TooltipDataHandler.lua')
        local function hover(index)
            local button = CreateFrame('Button')
            button:SetAttribute('questLogIndex', index)
            GameTooltip:Hide(); GameTooltip:ClearLines()
            QuestObjectiveItemButtonMixin.OnEnter(button)
            return GameTooltip:IsShown(), GameTooltip:GetPrimaryTooltipData()
        end
        local function removeOwnedCopies(itemID)
            for bag = 0, 4 do
                for slot = 1, C_Container.GetContainerNumSlots(bag) do
                    if C_Container.GetContainerItemID(bag, slot) == itemID then
                        A_Admin.RemoveBagItem(bag, slot)
                    end
                end
            end
        end
        A_Admin.SetQuestLogEntry(880001, 'Audit Supply Signal', false)
        local index = assert(C_QuestLog.GetLogIndexForQuestID(880001))
        removeOwnedCopies(6948)
        removeOwnedCopies(159)
        A_Admin.AddBagItem(0, 3, 6948, 1)
        A_Admin.AddBagItem(0, 4, 159, 1)
        A_Admin.SetQuestLogSpecialItem(index, 6948)
        C_QuestLog.AddQuestWatch(880001)
        A_Admin.FireEvent('QUEST_LOG_UPDATE')
        local direct = C_TooltipInfo.GetQuestLogSpecialItem(index)
        assert(direct and direct.id == 6948, 'direct getter publishes unique owned hearthstone')
        local shown, data = hover(index)
        assert(shown, 'hover shows the tooltip for a unique owned hearthstone')
        assert(data and data.id == 6948, 'unique owned hearthstone must publish')
        assert(data.lines[1].leftText == 'Hearthstone', 'first supplied item is published')
        assert(data.guid == C_TooltipInfo.GetBagItem(0, 3).guid, 'published GUID is the owned instance')
        A_Admin.SetQuestLogSpecialItem(index, 159)
        local directWater = C_TooltipInfo.GetQuestLogSpecialItem(index)
        assert(directWater and directWater.id == 159, 'direct getter publishes replaced item')
        local _, water = hover(index)
        assert(water and water.id == 159, 'replaced supplied item must publish')
        assert(water.lines[1].leftText == "Refreshing Spring Water", 'second supplied item is published')
        A_Admin.AddBagItem(0, 5, 159, 1)
        -- VERIFIED (private-tooltip318-20261212/answer.md:13): two owned copies
        -- publish the inventory-search result; ambiguity no longer misses.
        -- INFERRED (native order UNKNOWN, answer.md:12-14): lowest (bag, slot).
        local directAmbig = C_TooltipInfo.GetQuestLogSpecialItem(index)
        assert(directAmbig and directAmbig.id == 159, 'multiple owned copies publish the inventory-search result')
        assert(directAmbig.guid == 'Item-0-4-159', 'lowest (bag, slot) copy publishes its GUID')
        local shownAmbig, ambiguous = hover(index)
        assert(shownAmbig and ambiguous and ambiguous.id == 159, 'hover publishes with multiple owned copies')
        A_Admin.RemoveBagItem(0, 4)
        local shown_again, unique = hover(index)
        assert(shown_again and unique and unique.id == 159, 'remaining unique copy publishes again')
        A_Admin.RemoveBagItem(0, 5)
        local hidden, missing = hover(index)
        assert(not hidden and missing == nil, 'catalog data alone publishes nothing')
        assert(select('#', C_TooltipInfo.GetQuestLogSpecialItem(index)) == 0, 'miss returns zero values')
        "#,
    )
    .unwrap();
}

// Mixed context regression: a valid quest index with an explicit quest-ID
// request context, a legacy item ID, and exactly one owned copy must not
// resolve the legacy item when no cache record exists for the quest.
#[test]
fn quest_special_item_request_context_without_cache_record_publishes_nothing() {
    let env = full_env();
    env.exec(
        r#"
        A_Admin.SetQuestLogEntry(880318, 'Mixed Context Audit', false)
        local index = assert(C_QuestLog.GetLogIndexForQuestID(880318))
        __mixedQuestIndex318b = index
        for bag = 0, 4 do
            for slot = 1, C_Container.GetContainerNumSlots(bag) do
                if C_Container.GetContainerItemID(bag, slot) == 6948 then
                    A_Admin.RemoveBagItem(bag, slot)
                end
            end
        end
        A_Admin.AddBagItem(0, 3, 6948, 1)
        local owned = 0
        for bag = 0, 4 do
            for slot = 1, C_Container.GetContainerNumSlots(bag) do
                if C_Container.GetContainerItemID(bag, slot) == 6948 then
                    owned = owned + 1
                end
            end
        end
        assert(owned == 1, 'fixture owns exactly one Hearthstone')
        "#,
    )
    .unwrap();
    let quest_index: i32 = env.eval("return __mixedQuestIndex318b").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let inputs = &mut sim.quest_log_entries.quest_special_item_inputs;
        inputs.quest_ids_by_log_index.insert(quest_index, 880318);
        inputs
            .special_item_ids_by_log_index
            .insert(quest_index, 6948);
        assert!(
            !inputs.cached_quest_records.contains_key(&880318),
            "fixture must have no cache record for the quest"
        );
    }
    env.exec(
        "assert(select('#', C_TooltipInfo.GetQuestLogSpecialItem(__mixedQuestIndex318b)) == 0, 'request context without cache record publishes nothing')",
    )
    .unwrap();
    // Control: without the request context the same fixture publishes the
    // unique owned copy, so the zero result above is context gating.
    env.state()
        .borrow_mut()
        .quest_log_entries
        .quest_special_item_inputs
        .quest_ids_by_log_index
        .remove(&quest_index);
    env.exec(
        r#"
        local data = C_TooltipInfo.GetQuestLogSpecialItem(__mixedQuestIndex318b)
        assert(data and data.id == 6948, 'legacy path publishes the unique owned copy without context')
        "#,
    )
    .unwrap();
}

/// A quest of the player with one open and one finished objective. Returns the GUID of `party1`.
fn supply_party_quest(env: &WowLuaEnv, quest_id: i32) -> String {
    use wow_ui_sim::c_api::quest_objectives::{QuestObjective, QuestObjectiveProgress};
    use wow_ui_sim::lua_api::state::QuestLogEntry;
    env.exec("A_Admin.SetPartySize(1)").unwrap();
    let objective = |text: &str, objective_type: &str, num_fulfilled| QuestObjective {
        text: text.into(),
        objective_type: objective_type.into(),
        finished: num_fulfilled == 3,
        num_fulfilled,
        num_required: 3,
        criteria_id: None,
        optional: false,
    };
    let mut sim = env.state().borrow_mut();
    let log = &mut sim.quest_log_entries;
    let entry = QuestLogEntry::new_supplied(quest_id, "Supplied title".into(), false);
    log.entries.push(entry);
    log.objective_progress.insert(
        quest_id,
        QuestObjectiveProgress {
            objectives: vec![
                objective("1/3 Open", "progressbar", 1),
                objective("3/3 Done", "monster", 3),
            ],
            percentage: Some(33.0),
            declared_objective_count: None,
        },
    );
    sim.party_members[0].guid.clone()
}

/// Reads rows as `type:text`, with the stock setter as the source of the function.
const QUEST_ROWS: &str = r#"
function ReadRows(data)
    local rows = {}
    for i, line in ipairs(data.lines) do rows[i] = line.type .. ':' .. line.leftText end
    return table.concat(rows, '|')
end
local source = debug.getinfo(GameTooltip.SetQuestPartyProgress, 'S').source:gsub('\\', '/')
assert(source:find('TooltipDataHandler.lua', 1, true), source)
"#;

#[test]
fn quest_party_progress_follows_the_quest_log_and_the_party() {
    let env = full_env();
    const QUEST: i32 = 990_701;
    let member = supply_party_quest(&env, QUEST);
    env.exec(QUEST_ROWS).unwrap();
    env.exec(&format!(
        r#"
        local QUEST, MEMBER = {QUEST}, '{member}'
        local player, other = UnitName('player'), UnitName('party1')
        assert(select('#', C_TooltipInfo.GetQuestPartyProgress(990799)) == 0, 'unknown quest')
        local data = C_TooltipInfo.GetQuestPartyProgress(QUEST)
        assert(data.type == 24 and data.id == QUEST)
        local expected = '17:Supplied title|18:' .. player .. '|8:1/3 Open|8:3/3 Done|18:'
            .. other .. '|8:' .. QUEST_PROGRESS_TOOLTIP_NOT_ON_QUEST
        assert(ReadRows(data) == expected, ReadRows(data))
        local title, heading, open, done = unpack(data.lines)
        assert(title.id == QUEST and heading.guid == UnitGUID('player'))
        assert(data.lines[5].guid == MEMBER)
        assert(open.completed == false and open.numRequired == 3 and open.numFulfilled == 1)
        assert(open.progressBarPercent == 33 and open.wrapText == true)
        assert(done.completed == true and done.progressBarPercent == nil)
        assert(math.abs(done.leftColor.r - 128 / 255) < 0.01 and open.leftColor.r == 1)
        assert(select('#', C_TooltipInfo.GetQuestPartyProgress(QUEST, true, true)) == 0,
            'no other participant is on the quest')
        "#
    ))
    .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let log = &mut sim.quest_log_entries;
        log.party_quest_ids.entry(member).or_default().insert(QUEST);
        let entry = log.entries.iter_mut().find(|entry| entry.quest_id == QUEST);
        entry.unwrap().is_complete = true;
    }
    env.exec(&format!(
        r#"
        local player, other = UnitName('player'), UnitName('party1')
        local ready = '8:' .. QUEST_PROGRESS_TOOLTIP_QUEST_READY_FOR_TURN_IN
        local onQuest = '8:' .. QUEST_PROGRESS_TOOLTIP_QUEST_ON_QUEST
        local rows = ReadRows(C_TooltipInfo.GetQuestPartyProgress({QUEST}, true))
        assert(rows == '18:' .. player .. '|' .. ready .. '|18:' .. other .. '|' .. onQuest, rows)
        rows = ReadRows(C_TooltipInfo.GetQuestPartyProgress({QUEST}, true, true))
        assert(rows == '18:' .. other .. '|' .. onQuest, rows)
        A_Admin.SetPartySize(0)
        rows = ReadRows(C_TooltipInfo.GetQuestPartyProgress({QUEST}))
        assert(rows == '17:Supplied title|' .. ready, rows)
        "#
    ))
    .unwrap();
}
