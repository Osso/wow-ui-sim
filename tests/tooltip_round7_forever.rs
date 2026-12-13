//! Forever round-7 tooltip getters through original consumers.
//!
//! `GetPossession` follows the Forever action slot read by `GetPossessInfo(1)`;
//! `GetQuestLogSpecialItem` publishes an owned bag item for a supplied log
//! index (multiple copies publish the inventory-search result, VERIFIED
//! private-tooltip318-20261212/answer.md:13); `GetQuestPartyProgress`
//! publishes only a host-supplied snapshot (NON-NATIVE model, gap:
//! private-tooltip318-20261212/answer.md:18 builds rows from live party
//! quest-progress state). Each populated case uses two distinct inputs so
// a constant producer fails.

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
        removeOwnedCopies(1728)
        A_Admin.AddBagItem(0, 3, 6948, 1)
        A_Admin.AddBagItem(0, 4, 1728, 1)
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
        A_Admin.SetQuestLogSpecialItem(index, 1728)
        local directSword = C_TooltipInfo.GetQuestLogSpecialItem(index)
        assert(directSword and directSword.id == 1728, 'direct getter publishes replaced item')
        local _, sword = hover(index)
        assert(sword and sword.id == 1728, 'replaced supplied item must publish')
        assert(sword.lines[1].leftText == "Teebu's Blazing Longsword", 'second supplied item is published')
        A_Admin.AddBagItem(0, 5, 1728, 1)
        -- VERIFIED (private-tooltip318-20261212/answer.md:13): two owned copies
        -- publish the inventory-search result; ambiguity no longer misses.
        -- INFERRED (native order UNKNOWN, answer.md:12-14): lowest (bag, slot).
        local directAmbig = C_TooltipInfo.GetQuestLogSpecialItem(index)
        assert(directAmbig and directAmbig.id == 1728, 'multiple owned copies publish the inventory-search result')
        assert(directAmbig.guid == 'Item-0-4-1728', 'lowest (bag, slot) copy publishes its GUID')
        local shownAmbig, ambiguous = hover(index)
        assert(shownAmbig and ambiguous and ambiguous.id == 1728, 'hover publishes with multiple owned copies')
        A_Admin.RemoveBagItem(0, 4)
        local shown_again, unique = hover(index)
        assert(shown_again and unique and unique.id == 1728, 'remaining unique copy publishes again')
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

#[test]
fn forever_quest_party_progress_publishes_only_a_supplied_snapshot() {
    use wow_ui_sim::c_api::quest_party_progress::{
        QuestPartyProgressHeading, QuestPartyProgressParticipant, QuestPartyProgressRow,
        QuestPartyProgressSnapshot, QuestPartyProgressText,
    };
    let env = full_env();
    const QUEST_A: i32 = 990_701;
    const QUEST_B: i32 = 990_702;
    let snapshot =
        |title: &str, member: &str, guid: &str, objective: &str| QuestPartyProgressSnapshot {
            title: Some(QuestPartyProgressText {
                text: title.to_string(),
                color: (1.0, 0.0, 0.0),
            }),
            participants: vec![QuestPartyProgressParticipant {
                heading: Some(QuestPartyProgressHeading {
                    name: member.to_string(),
                    guid: guid.to_string(),
                    color: (0.0, 1.0, 0.0),
                }),
                exclude_when_ignoring_active_player: false,
                rows: vec![QuestPartyProgressRow {
                    text: objective.to_string(),
                    color: (0.0, 1.0, 0.0),
                    completed: false,
                    num_required: Some(3),
                    num_fulfilled: Some(1),
                    progress_bar_percent: Some(33.0),
                }],
            }],
        };
    {
        let mut sim = env.state().borrow_mut();
        sim.quest_log_entries.party_progress.insert(
            QUEST_A,
            snapshot(
                "First title",
                "First member",
                "Player-1-0001",
                "First objective",
            ),
        );
        sim.quest_log_entries.party_progress.insert(
            QUEST_B,
            snapshot(
                "Second title",
                "Second member",
                "Player-1-0002",
                "Second objective",
            ),
        );
    }
    env.exec(&format!(
        r#"
        local function requireSource(fn, suffix)
            local source = debug.getinfo(fn, 'S').source:gsub('\\', '/')
            assert(source:find(suffix, 1, true), source)
        end
        requireSource(GameTooltip.SetQuestPartyProgress, 'TooltipDataHandler.lua')
        assert(select('#', C_TooltipInfo.GetQuestPartyProgress(990799)) == 0, 'absent snapshot publishes nothing')
        local first = C_TooltipInfo.GetQuestPartyProgress({QUEST_A})
        assert(first and first.type == 24 and first.id == {QUEST_A}, 'first supplied snapshot publishes')
        assert(first.lines[1].type == 17 and first.lines[1].id == {QUEST_A}, 'title row carries the quest')
        assert(first.lines[2].type == 18 and first.lines[2].guid == 'Player-1-0001', 'first participant publishes')
        assert(first.lines[3].type == 8 and first.lines[3].numRequired == 3, 'first objective publishes')
        local second = C_TooltipInfo.GetQuestPartyProgress({QUEST_B})
        assert(second and second.id == {QUEST_B}, 'second supplied snapshot publishes')
        assert(second.lines[2].guid == 'Player-1-0002', 'second participant replaces the first')
        local omitted = C_TooltipInfo.GetQuestPartyProgress({QUEST_A}, true)
        assert(omitted and omitted.lines[1].type == 18, 'omitTitle removes only the title row')
        assert(omitted.lines[1].guid == 'Player-1-0001', 'omitTitle keeps the participant heading')
        assert(omitted.lines[2].type == 8 and omitted.lines[2].numRequired == 3, 'omitTitle keeps the objective row')
        assert(omitted.lines[2].leftText == 'First objective', 'omitTitle keeps the objective text')
        "#
    ))
    .unwrap();
}
