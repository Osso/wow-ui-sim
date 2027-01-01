#![cfg(feature = "client-retail")]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipRecord;
use wow_ui_sim::lua_api::WowLuaEnv;

const TALENT_ID: i32 = 91_001;

fn record() -> PvpTalentTooltipRecord {
    PvpTalentTooltipRecord {
        spell_id: 116,
        ..PvpTalentTooltipRecord::default()
    }
}

fn env() -> WowLuaEnv {
    let env = crate::tooltip_full_env_helpers::load_full_env_without_post_load();
    env.exec(
        r#"
        function TestGetPvpTalent(...)
            GameTooltip:Hide()
            GameTooltip:ClearHandlerInfo()
            GameTooltip:ClearLines()
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetPvpTalent(...)
            local info = GameTooltip:GetPrimaryTooltipInfo()
            assert(info and info.getterName == "GetPvpTalent",
                "the original accessor must dispatch C_TooltipInfo.GetPvpTalent")
            return GameTooltip:GetPrimaryTooltipData()
        end
        "#,
    )
    .expect("test wrapper should call the original TooltipDataHandler accessor");
    env
}

fn supply_record(env: &WowLuaEnv, talent_id: i32, record: PvpTalentTooltipRecord) {
    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .catalog
        .insert(talent_id, record);
}

#[test]
fn retail_pvp_talent_catalog_uses_exported_rows_without_inventing_grants() {
    let env = WowLuaEnv::new().unwrap();
    let state = env.state().borrow();
    let catalog = &state.pvp_talent_tooltip.catalog;
    assert_eq!(catalog.len(), 407);
    let spellwarding = catalog.get(&5573).expect("exported talent 5573");
    assert_eq!(spellwarding.spell_id, 204018);
    assert_eq!(spellwarding.overrides_spell_id, 0);
    assert_eq!(spellwarding.level_required, 25);
    assert_eq!(spellwarding.category_position_mask, 15);
    assert!(spellwarding.eligibility_by_position.is_empty());
    assert!(!spellwarding.grant_rejected_by_item);
    assert_eq!(spellwarding.granted_item_id, None);
    assert!(!spellwarding.granted_by_essence);
    let guardian = catalog.get(&94).expect("exported talent 94");
    assert_eq!(
        (guardian.spell_id, guardian.overrides_spell_id),
        (228049, 86659)
    );
    assert_eq!(guardian.level_required, 40);
    assert!(
        !catalog.contains_key(&i32::MAX),
        "absent IDs stay catalog misses"
    );
}

fn env_with_pvp_talent_getter_spy() -> WowLuaEnv {
    tooltip_full_env_helpers::load_full_env_without_post_load_with_addon_hook(|env, addon_name| {
        if addon_name == "Blizzard_SharedXMLGame" {
            env.exec(
                r#"
                    __pvpTalentGetterCalls = 0
                    __pvpTalentGetterArguments = nil
                    local originalGetPvpTalent = C_TooltipInfo.GetPvpTalent
                    C_TooltipInfo.GetPvpTalent = function(...)
                        __pvpTalentGetterCalls = __pvpTalentGetterCalls + 1
                        __pvpTalentGetterArguments = { ... }
                        return originalGetPvpTalent(...)
                    end
                    "#,
            )
            .expect("install pass-through PvP getter spy before TooltipDataHandler loads");
        }
    })
}

#[test]
fn game_tooltip_pvp_talent_default_catalog_shows_spell_and_verified_unlock_line() {
    let env = env_with_pvp_talent_getter_spy();
    {
        let mut state = env.state().borrow_mut();
        state.player.level = 20;
        state.player.effective_level = 0;
        state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
    }
    env.exec(
        r#"
        assert(type(GameTooltip.SetPvpTalent) == "function",
            "the original TooltipDataHandler accessor is installed")
        GameTooltip:Hide()
        GameTooltip:ClearHandlerInfo()
        GameTooltip:ClearLines()
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPvpTalent(5573)
        assert(GameTooltip:IsShown(), "SetPvpTalent displays the tooltip")
        assert(GameTooltip:NumLines() > 0, "the tooltip has visible spell content")
        assert(__pvpTalentGetterCalls == 1
            and __pvpTalentGetterArguments[1] == 5573,
            "the pass-through spy records the original accessor call")
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.id == 204018, "the verified SpellID supplies tooltip identity")
        local ordinary = C_TooltipInfo.GetSpellByID(204018)
        assert(#data.lines == #ordinary.lines + 1,
            "only the verified early unlock annotation is added")
        local shown = {}
        for _, dataLine in ipairs(data.lines) do
            if dataLine.leftText ~= "" or (dataLine.rightText or "") ~= "" then
                shown[#shown + 1] = dataLine
            end
        end
        assert(GameTooltip:NumLines() == #shown,
            "the tooltip shows every published content line with a text")
        for index, dataLine in ipairs(shown) do
            local visibleLine = _G["GameTooltipTextLeft" .. index]
            assert(visibleLine:GetText() == dataLine.leftText,
                "visible text matches the tooltip data line")
        end
        local info = GameTooltip:GetPrimaryTooltipInfo()
        assert(info and info.getterName == "GetPvpTalent",
            "the primary tooltip record names the original getter")
        local finalLine = data.lines[#data.lines]
        assert(finalLine.leftText == UNLOCKED_AT_LEVEL:format(25),
            "LevelRequired supplies the only verified annotation")
        assert(finalLine.wrapText == nil, "the early unlock annotation is unwrapped")
        local r, g, b = HOSTILE_STATUS_COLOR:GetRGB()
        assert(math.abs(finalLine.leftColor.r - r) < 0.01
            and math.abs(finalLine.leftColor.g - g) < 0.01
            and math.abs(finalLine.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

#[test]
fn default_pvp_talent_catalog_does_not_invent_eligibility_annotations() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.player.level = 80;
        state.player.effective_level = 0;
        state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
    }
    env.exec(
        r#"
        for _, case in ipairs({ {5573, 204018}, {51, 236180} }) do
            local data = C_TooltipInfo.GetPvpTalent(case[1])
            local ordinary = C_TooltipInfo.GetSpellByID(case[2])
            assert(data and data.id == case[2], "default catalog must supply the primary spell")
            assert(#data.lines == #ordinary.lines, "unknown eligibility and grant results add no lines")
        end
        "#,
    )
    .unwrap();
}

#[test]
fn get_pvp_talent_is_registered_on_retail() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let getter_type: String = env
        .eval(
            r#"
            local namespace = rawget(_G, "C_TooltipInfo")
            return type(namespace and rawget(namespace, "GetPvpTalent"))
            "#,
        )
        .expect("GetPvpTalent registration probe should run");

    assert_eq!(getter_type, "function");
}

#[test]
fn game_tooltip_pvp_talent_uses_resolved_spell_and_replacement_line() {
    let env = env();
    let mut talent = record();
    talent.overrides_spell_id = 853;
    talent.category_position_mask = 1;
    talent.eligibility_by_position.insert(0, true);
    supply_record(&env, TALENT_ID, talent);
    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .groups
        .insert(0, [None; 4]);
    {
        let mut state = env.state().borrow_mut();
        state.pvp_talent_tooltip.resolved_spell_ids.insert(116, 133);
        // The replacement resolver excludes the primary candidate.
        state.pvp_talent_tooltip.resolved_spell_ids.insert(853, 116);
    }

    env.exec(
        r#"
        assert(type(GameTooltip.SetPvpTalent) == "function",
            "Retail TooltipDataHandler accessor must be selected")
        local data = TestGetPvpTalent(91001)
        local displayed = C_TooltipInfo.GetSpellByID(133)
        local replacement = C_TooltipInfo.GetSpellByID(853)
        local lines = data.lines
        assert(data.type == 1 and data.id == 133)
        assert(data.dataInstanceID ~= nil)
        assert(lines[1].leftText == displayed.lines[1].leftText)
        assert(#lines == #displayed.lines + 2,
            "replacement and talent annotation follow ordinary spell content")
        local line = lines[#lines - 1]
        assert(line.type == 0)
        assert(line.leftText == REPLACES_SPELL:format(replacement.lines[1].leftText))
        assert(lines[#lines].leftText == TALENT_TOOLTIP_ADDPREVIEWPOINT,
            "talent annotation follows REPLACES_SPELL")
        local first = TestGetPvpTalent(91001)
        local second = TestGetPvpTalent(91001)
        assert(second.dataInstanceID == first.dataInstanceID + 1,
            "populated tooltips use the shared incrementing instance counter")
        "#,
    )
    .unwrap();

    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .resolved_spell_ids
        .insert(853, u32::MAX);
    let mut unresolved_replacement = record();
    unresolved_replacement.overrides_spell_id = 853;
    supply_record(&env, TALENT_ID + 4, unresolved_replacement);
    env.exec(
        r#"
        local data = TestGetPvpTalent(91005)
        local direct = C_TooltipInfo.GetSpellByID(133)
        assert(#data.lines == #direct.lines,
            "a resolved replacement without a spell-name row adds no line")
        "#,
    )
    .unwrap();

    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .resolved_spell_ids
        .clear();
    let mut no_override = record();
    no_override.spell_id = 116;
    supply_record(&env, TALENT_ID + 1, no_override);
    env.exec(
        r#"
        local data = TestGetPvpTalent(91002)
        local direct = C_TooltipInfo.GetSpellByID(116)
        assert(data.id == 116 and #data.lines == #direct.lines,
            "an empty resolver map means identity; zero OverridesSpellID adds no line")
        "#,
    )
    .unwrap();

    let mut missing_override = record();
    missing_override.overrides_spell_id = u32::MAX;
    supply_record(&env, TALENT_ID + 3, missing_override);
    env.exec(
        r#"
        local data = TestGetPvpTalent(91004)
        local direct = C_TooltipInfo.GetSpellByID(116)
        assert(#data.lines == #direct.lines,
            "an override without an original spell row adds no line")
        "#,
    )
    .unwrap();

    // Mend Pet has the attribute that hides the line. Mana Tea has only the one that hides the cost.
    let mut suppressed = record();
    suppressed.overrides_spell_id = 136;
    supply_record(&env, TALENT_ID + 2, suppressed);
    env.exec(
        r#"
        local data = TestGetPvpTalent(91003)
        local direct = C_TooltipInfo.GetSpellByID(133)
        assert(#data.lines == #direct.lines,
            "an attribute of the replaced spell hides the line")
        "#,
    )
    .unwrap();

    let mut without_cost = record();
    without_cost.overrides_spell_id = 115869;
    supply_record(&env, TALENT_ID + 5, without_cost);
    env.exec(
        r#"
        local data = TestGetPvpTalent(91006)
        local direct = C_TooltipInfo.GetSpellByID(133)
        assert(#data.lines == #direct.lines + 1,
            "the attribute that hides the cost does not hide the line")
        "#,
    )
    .unwrap();
}

#[test]
fn game_tooltip_pvp_talent_local_annotation_predicates() {
    let env = env();
    let mut talent = record();
    talent.level_required = 75;
    talent.category_position_mask = 1;
    talent.eligibility_by_position.insert(0, true);
    supply_record(&env, TALENT_ID, talent);
    {
        let mut state = env.state().borrow_mut();
        state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
        state.player.level = 70;
        state.player.effective_level = 0;
    }

    env.exec(
        r#"
        assert(C_SpecializationInfo.GetActiveSpecGroup() == 1)
        local data = TestGetPvpTalent(91001)
        local line = data.lines[#data.lines]
        assert(line.leftText == UNLOCKED_AT_LEVEL:format(75))
        assert(line.type == 0 and line.wrapText == nil,
            "early unlock line is plain and does not use the later wrap helper")
        local r, g, b = HOSTILE_STATUS_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();

    env.state().borrow_mut().player.level = 80;
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local line = data.lines[#data.lines]
        assert(line.leftText == TALENT_TOOLTIP_ADDPREVIEWPOINT)
        assert(line.type == 0 and line.wrapText == true)
        local r, g, b = FRIENDLY_STATUS_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)

        local explicitGroup = TestGetPvpTalent(91001, false, 1, 0)
        assert(explicitGroup.lines[#explicitGroup.lines].leftText
            == TALENT_TOOLTIP_ADDPREVIEWPOINT,
            "one-based group 1 selects the active group")
        "#,
    )
    .unwrap();

    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .groups
        .insert(1, [None; 4]);
    for position in 0..4 {
        let mut selected_group = [None; 4];
        selected_group[position] = Some(TALENT_ID);
        env.state()
            .borrow_mut()
            .pvp_talent_tooltip
            .groups
            .insert(0, selected_group);
        env.exec(
            r#"
            local direct = C_TooltipInfo.GetSpellByID(116)
            local selected = TestGetPvpTalent(91001)
            assert(#selected.lines == #direct.lines,
                "a talent in each active position has no eligibility line")
            "#,
        )
        .unwrap();
    }
    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local otherGroup = TestGetPvpTalent(91001, false, 2, 0)
        assert(#otherGroup.lines == #direct.lines,
            "a non-current group suppresses local annotations")
        local unknownGroup = TestGetPvpTalent(91001, false, 99, 0)
        assert(#unknownGroup.lines == #direct.lines,
            "an out-of-range group has no local context")
        "#,
    )
    .unwrap();

    {
        let mut state = env.state().borrow_mut();
        state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
        state
            .pvp_talent_tooltip
            .catalog
            .get_mut(&TALENT_ID)
            .unwrap()
            .category_position_mask = 0;
    }
    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local masked = TestGetPvpTalent(91001)
        assert(#masked.lines == #direct.lines,
            "a category mask that excludes the position cannot preview")
        "#,
    )
    .unwrap();

    {
        let mut state = env.state().borrow_mut();
        let talent = state
            .pvp_talent_tooltip
            .catalog
            .get_mut(&TALENT_ID)
            .unwrap();
        talent.category_position_mask = 1;
        talent.eligibility_by_position.insert(1, true);
    }
    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local secondPosition = TestGetPvpTalent(91001, false, 1, 1)
        assert(#secondPosition.lines == #direct.lines,
            "talentIndex 1 stays position 1; it is not decremented")
        "#,
    )
    .unwrap();

    {
        let mut state = env.state().borrow_mut();
        let talent = state
            .pvp_talent_tooltip
            .catalog
            .get_mut(&TALENT_ID)
            .unwrap();
        talent.category_position_mask = 8;
        talent.eligibility_by_position.insert(3, true);
    }
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001, false, 1, 3)
        assert(data.lines[#data.lines].leftText == TALENT_TOOLTIP_ADDPREVIEWPOINT,
            "the fourth local position is included")
        "#,
    )
    .unwrap();
}

#[test]
fn game_tooltip_pvp_talent_missing_eligibility_and_level_error() {
    let env = env();
    let mut talent = record();
    talent.level_required = 70;
    talent.category_position_mask = 1;
    supply_record(&env, TALENT_ID, talent);
    {
        let mut state = env.state().borrow_mut();
        state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
        state.player.level = 80;
        state.player.effective_level = 0;
        state.player_xp.rest_state = 1;
    }

    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local unmodeled = TestGetPvpTalent(91001)
        assert(#unmodeled.lines == #direct.lines,
            "a missing eligibility-helper result emits no guessed message")
        "#,
    )
    .unwrap();

    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .catalog
        .get_mut(&TALENT_ID)
        .unwrap()
        .eligibility_by_position
        .insert(0, false);
    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local resting = TestGetPvpTalent(91001)
        assert(resting.lines[#resting.lines].leftText == TALENT_TOOLTIP_ADD_REST_ERROR_PVP,
            "a supplied failure uses the default rest error, not inferred XP state")
        "#,
    )
    .unwrap();

    {
        let mut state = env.state().borrow_mut();
        state.player_xp.rest_state = 0;
        state.player.is_resting = true;
    }
    env.exec(
        r#"
        local direct = C_TooltipInfo.GetSpellByID(116)
        local resting_player = TestGetPvpTalent(91001)
        assert(resting_player.lines[#resting_player.lines].leftText == TALENT_TOOLTIP_ADD_REST_ERROR_PVP,
            "the supplied failure is not overridden by inferred resting-player state")
        "#,
    )
    .unwrap();

    {
        let mut state = env.state().borrow_mut();
        let talent = state
            .pvp_talent_tooltip
            .catalog
            .get_mut(&TALENT_ID)
            .unwrap();
        talent.eligibility_level_failed = true;
        state.player.is_resting = false;
    }
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local line = data.lines[#data.lines]
        assert(line.leftText == UNLOCKED_AT_LEVEL:format(70)
            and line.type == 0 and line.wrapText == true,
            "a supplied later level failure uses the wrapped unlock line")
        local r, g, b = HOSTILE_STATUS_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

#[test]
fn game_tooltip_pvp_talent_failure_and_inspect_annotations() {
    let env = env();
    seed_failure_annotation_state(&env);
    assert_combat_annotation(&env);
    prepare_rest_failure_state(&env);
    assert_rest_annotation(&env);
    prepare_grant_rejection_state(&env);
    assert_grant_precedes_combat(&env);
    prepare_item_grant_state(&env);
    assert_item_grant_annotation(&env);
    mark_grant_by_essence(&env);
    assert_essence_annotation(&env);
    prepare_inspect_grant_state(&env);
    assert_inspect_grant_annotation(&env);
    clear_inspect_grant_item(&env);
    assert_inspect_without_grant(&env);
}

fn seed_failure_annotation_state(env: &WowLuaEnv) {
    let mut talent = record();
    talent.category_position_mask = 1;
    talent.eligibility_by_position.insert(0, false);
    supply_record(env, TALENT_ID, talent);
    let mut state = env.state().borrow_mut();
    state.pvp_talent_tooltip.groups.insert(0, [None; 4]);
    state.player.level = 80;
    state.player.in_combat = true;
}

fn assert_combat_annotation(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local line = data.lines[#data.lines]
        assert(line.leftText == TALENT_TOOLTIP_ADD_COMBAT_ERROR)
        assert(line.type == 0 and line.wrapText == true)
        local r, g, b = HOSTILE_STATUS_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

fn prepare_rest_failure_state(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.player.in_combat = false;
    state.player.is_resting = false;
    state.player_xp.rest_state = 0;
}

fn assert_rest_annotation(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local line = data.lines[#data.lines]
        assert(line.leftText == TALENT_TOOLTIP_ADD_REST_ERROR_PVP)
        assert(line.type == 0 and line.wrapText == true)
        local r, g, b = HOSTILE_STATUS_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

fn prepare_grant_rejection_state(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let talent = state
        .pvp_talent_tooltip
        .catalog
        .get_mut(&TALENT_ID)
        .unwrap();
    talent.grant_rejected_by_item = true;
    talent.granted_item_id = Some(6948);
    state.player.in_combat = true;
}

fn assert_grant_precedes_combat(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local lines = data.lines
        assert(lines[#lines].leftText == TALENT_GRANTED_BY_ITEM:format("Hearthstone"),
            "grant rejection precedes combat")
        assert(lines[#lines - 1].type == 1 and lines[#lines - 2].type == 1)
        "#,
    )
    .unwrap();
}

fn prepare_item_grant_state(env: &WowLuaEnv) {
    env.state().borrow_mut().player.in_combat = false;
    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .catalog
        .get_mut(&TALENT_ID)
        .unwrap()
        .granted_item_id = Some(6948);
}

fn assert_item_grant_annotation(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local lines = data.lines
        assert(lines[#lines].leftText == TALENT_GRANTED_BY_ITEM:format("Hearthstone"))
        assert(lines[#lines - 1].type == 1 and lines[#lines - 2].type == 1,
            "item grants have two blank rows before the item message")
        assert(lines[#lines].wrapText == true)
        local r, g, b = REFUND_TOOLTIP_COLOR:GetRGB()
        assert(math.abs(lines[#lines].leftColor.r - r) < 0.01
            and math.abs(lines[#lines].leftColor.g - g) < 0.01
            and math.abs(lines[#lines].leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

fn mark_grant_by_essence(env: &WowLuaEnv) {
    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .catalog
        .get_mut(&TALENT_ID)
        .unwrap()
        .granted_by_essence = true;
}

fn assert_essence_annotation(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001)
        local lines = data.lines
        assert(lines[#lines].leftText == PVP_TALENT_GRANTED_BY_AZERITE_ESSENCE)
        assert(lines[#lines].type == 0 and lines[#lines].wrapText == true)
        assert(lines[#lines - 1].type == 1,
            "the essence message replaces the item message")
        local r, g, b = REFUND_TOOLTIP_COLOR:GetRGB()
        assert(math.abs(lines[#lines].leftColor.r - r) < 0.01
            and math.abs(lines[#lines].leftColor.g - g) < 0.01
            and math.abs(lines[#lines].leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

fn prepare_inspect_grant_state(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let talent = state
        .pvp_talent_tooltip
        .catalog
        .get_mut(&TALENT_ID)
        .unwrap();
    talent.level_required = 75;
    talent.eligibility_by_position.insert(0, true);
    talent.eligibility_level_failed = false;
    state
        .pvp_talent_tooltip
        .groups
        .insert(0, [Some(TALENT_ID), None, None, None]);
    state.inspect_specialization_cache = Some(("inspect-guid".to_string(), 65));
    state
        .pvp_talent_tooltip
        .inspect_grant_item_ids
        .insert(("inspect-guid".to_string(), TALENT_ID), 6948);
    state.player.level = 1;
    state.player.in_combat = false;
    state.player.is_resting = false;
    state.player_xp.rest_state = 0;
}

fn assert_inspect_grant_annotation(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001, true, 2, 1)
        local line = data.lines[#data.lines]
        assert(line.leftText == TALENT_GRANTED_BY_ITEM:format("Hearthstone"))
        assert(line.type == 0)
        for _, candidate in ipairs(data.lines) do
            assert(candidate.leftText ~= UNLOCKED_AT_LEVEL:format(75)
                and candidate.leftText ~= TALENT_TOOLTIP_ADDPREVIEWPOINT,
                "inspect bypasses local level and selection annotations")
        end
        assert(line.wrapText == true)
        local r, g, b = ITEM_LEGENDARY_COLOR:GetRGB()
        assert(math.abs(line.leftColor.r - r) < 0.01
            and math.abs(line.leftColor.g - g) < 0.01
            and math.abs(line.leftColor.b - b) < 0.01)
        "#,
    )
    .unwrap();
}

fn clear_inspect_grant_item(env: &WowLuaEnv) {
    env.state()
        .borrow_mut()
        .pvp_talent_tooltip
        .inspect_grant_item_ids
        .remove(&("inspect-guid".to_string(), TALENT_ID));
}

fn assert_inspect_without_grant(env: &WowLuaEnv) {
    env.exec(
        r#"
        local data = TestGetPvpTalent(91001, true, 2, 1)
        local direct = C_TooltipInfo.GetSpellByID(116)
        assert(#data.lines == #direct.lines,
            "inspect mode adds no item line without a granting-item result")
        "#,
    )
    .unwrap();
}

#[cfg(feature = "optional-tests")]
mod r73 {
    use super::*;
    use wow_ui_sim::c_api::c_spec::PvpTalentInfoRecord;
    use wow_ui_sim::c_api::c_tooltip_info_pvp_talent::PvpTalentSlotInput;

    // INFERRED (simulator mapping): explicit host input for the original UI lookup;
    // it does not model native PvP talent acquisition.
    fn supplied_talent_info(selected: bool) -> PvpTalentInfoRecord {
        PvpTalentInfoRecord {
            talent_id: 5573,
            name: "Fixture talent".into(),
            icon: Some(204018),
            selected,
            available: true,
            spell_id: 204018,
            unlocked: Some(true),
            tier: 0,
            column: 0,
            known: true,
            granted_by_aura: false,
            dependencies_unmet: false,
            dependencies_unmet_reason: None,
        }
    }

    fn panel(selected: bool, level: i32) -> WowLuaEnv {
        let env = panel_env(selected, level);
        show_panel_and_capture_slot(&env);
        env
    }

    fn panel_env(selected: bool, level: i32) -> WowLuaEnv {
        let env = crate::common::panel_fixtures::setup_env_with_inputs(|env| {
            seed_panel_inputs(env, selected, level);
            install_pvp_talent_call_spy(env);
        });
        crate::common::supply_empty_forever_spellbook_outfits(&env);
        env
    }

    fn seed_panel_inputs(env: &WowLuaEnv, selected: bool, level: i32) {
        let mut sim = env.state().borrow_mut();
        sim.player.level = level;
        sim.player.effective_level = 0;
        sim.pvp_talents
            .info_by_id
            .insert(5573, supplied_talent_info(selected));
        sim.pvp_talent_tooltip
            .groups
            .insert(0, [selected.then_some(5573), None, None, None]);
        sim.pvp_talent_tooltip.slots.insert(
            1,
            PvpTalentSlotInput {
                enabled: true,
                level: 20,
                available_talent_ids: vec![5573],
            },
        );
    }

    fn install_pvp_talent_call_spy(env: &WowLuaEnv) {
        env.exec(
            r#"
                __r73Calls = {}
                local original = C_TooltipInfo.GetPvpTalent
                C_TooltipInfo.GetPvpTalent = function(...)
                    table.insert(__r73Calls, {...})
                    return original(...)
                end
            "#,
        )
        .unwrap();
    }

    fn show_panel_and_capture_slot(env: &WowLuaEnv) {
        env.exec(
            r#"
            PlayerSpellsUtil.ToggleClassTalentFrame()
            assert(PlayerSpellsFrame:IsShown())
            assert(PlayerSpellsFrame.TalentsFrame:IsShown())
            __r73Tray = PlayerSpellsFrame.TalentsFrame.PvPTalentSlotTray
            __r73Slot = __r73Tray.Slots[1]
            assert(__r73Slot, "original slot template exists")
        "#,
        )
        .unwrap();
    }

    fn hover(env: &WowLuaEnv, selected: bool, expected: &str) {
        if selected {
            env.exec("__r73Slot:OnEnter()").unwrap();
        } else {
            env.exec(
                r#"
                __r73Slot:OnClick()
                local list = PlayerSpellsFrame.TalentsFrame.PvPTalentList
                assert(list:IsShown(), "real slot click opens the list")
                local slotInfo = C_SpecializationInfo.GetPvpTalentSlotInfo(1)
                assert(slotInfo.availableTalentIDs[1] == 5573,
                    "supplied candidate is available in the clicked slot")
                -- This harness does not realize the virtualized ScrollBox rows.
                -- Use its original template and initializer, not a copied handler.
                local button = CreateFrame("Button", nil, list, "PvPTalentListButtonTemplate")
                button:Init({talentID=5573, selectedHere=false, selectedOther=false, owner=list})
                button:OnEnter()
            "#,
            )
            .unwrap();
        }
        env.exec(&format!(
            r#"
            assert(#__r73Calls > 0, "original hover reaches pass-through getter spy")
            local call = __r73Calls[#__r73Calls]
            assert(call[1] == 5573 and call[2] == false and call[3] == 1)
            assert(GameTooltip:IsShown(), "original hover shows the tooltip")
            local info = GameTooltip:GetPrimaryTooltipInfo()
            assert(info and info.getterName == "GetPvpTalent")
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(data and data.id == 204018)
            local expected = {expected}
            local ordinary = C_TooltipInfo.GetSpellByID(204018)
            local nonblank = {{}}
            for i, line in ipairs(data.lines) do
                if i > #ordinary.lines and line.type ~= 1 then
                    table.insert(nonblank, line.leftText)
                end
                local visible = _G["GameTooltipTextLeft" .. i]
                assert(visible and visible:GetText() == line.leftText,
                    "visible tooltip text equals published data")
            end
            assert(#nonblank == (expected and 1 or 0),
                "exactly one eligibility outcome (or selected suppression)")
            if expected then assert(nonblank[1] == expected,
                "expected R73 annotation: " .. expected .. "; got " .. tostring(nonblank[1])) end
        "#
        ))
        .unwrap();
    }

    #[test]
    fn tooltip_pvp_talent_supplied_slot_fields_and_shared_group_selection() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.pvp_talent_tooltip
                .groups
                .insert(0, [Some(5573), None, None, None]);
            sim.pvp_talent_tooltip
                .groups
                .insert(1, [Some(94), None, None, None]);
            sim.pvp_talent_tooltip.slots.insert(
                1,
                PvpTalentSlotInput {
                    enabled: false,
                    level: 60,
                    available_talent_ids: vec![94, 5573],
                },
            );
        }
        env.exec(
            r#"
            local slot = C_SpecializationInfo.GetPvpTalentSlotInfo(1)
            assert(slot.enabled == false and slot.level == 60)
            assert(slot.selectedTalentID == 5573 and #slot.availableTalentIDs == 2)
            assert(slot.availableTalentIDs[1] == 94 and slot.availableTalentIDs[2] == 5573)
            assert(slot.locked == nil and slot.slotIndex == nil)
        "#,
        )
        .unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.pvp_talent_tooltip.active_group_index = 1;
            let slot = sim.pvp_talent_tooltip.slots.get_mut(&1).unwrap();
            slot.enabled = true;
            slot.level = 20;
            slot.available_talent_ids = vec![94];
        }
        env.exec(
            r#"
            local slot = C_SpecializationInfo.GetPvpTalentSlotInfo(1)
            assert(slot.enabled and slot.level == 20 and slot.selectedTalentID == 94)
            assert(#slot.availableTalentIDs == 1 and slot.availableTalentIDs[1] == 94)
            for _, absent in ipairs({-1, 4, 99}) do
                assert(select('#', C_SpecializationInfo.GetPvpTalentSlotInfo(absent)) == 1)
                assert(C_SpecializationInfo.GetPvpTalentSlotInfo(absent) == nil)
            end
            assert(not pcall(C_SpecializationInfo.GetPvpTalentSlotInfo))
        "#,
        )
        .unwrap();
    }

    /// Without a record of the host, the slots follow the level and the specialization of the player.
    #[test]
    fn pvp_talent_slots_follow_the_level_and_the_specialization() {
        let env = panel(false, 35);
        {
            let mut sim = env.state().borrow_mut();
            sim.pvp_talent_tooltip.slots.clear();
            let player = &mut sim.player;
            player.level = 35;
            player.class_index = 1;
            player.active_spec_index = 1;
        }
        env.exec(
            r#"
            for slot, level in pairs({ [0] = 10, 20, 30, 40 }) do
                local info = C_SpecializationInfo.GetPvpTalentSlotInfo(slot)
                assert(info.level == level and info.enabled == (level <= 35), slot)
                assert(info.selectedTalentID == nil)
                assert(C_SpecializationInfo.GetPvpTalentSlotUnlockLevel(slot) == level)
            end
            arms = C_SpecializationInfo.GetPvpTalentSlotInfo(3).availableTalentIDs
            assert(#arms > 3)
        "#,
        )
        .unwrap();
        env.state().borrow_mut().player.active_spec_index = 2;
        env.exec(
            r#"
            local fury = C_SpecializationInfo.GetPvpTalentSlotInfo(3).availableTalentIDs
            assert(#fury > 3 and fury[1] ~= arms[1])
        "#,
        )
        .unwrap();
    }

    #[test]
    fn tooltip_pvp_talent_slot_level_lock_excludes_other_outcomes() {
        let env = panel(true, 20);
        {
            let mut sim = env.state().borrow_mut();
            sim.player.in_combat = true;
            sim.pvp_talent_tooltip.rest_permission = Some(false);
            let record = sim.pvp_talent_tooltip.catalog.get_mut(&5573).unwrap();
            record.grant_rejected_by_item = true;
            record.granted_item_id = Some(6948);
            record.granted_by_essence = true;
            record.eligibility_by_position.insert(1, false);
        }
        hover(&env, true, "UNLOCKED_AT_LEVEL:format(25)");
    }

    #[test]
    fn tooltip_pvp_talent_slot_already_selected_has_no_annotation() {
        let env = panel(true, 80);
        env.state().borrow_mut().player.in_combat = true;
        hover(&env, true, "nil");
    }

    fn candidate() -> WowLuaEnv {
        let env = panel(false, 80);
        env.state().borrow_mut().pvp_talent_tooltip.rest_permission = Some(true);
        env
    }

    #[test]
    fn tooltip_pvp_talent_list_later_unlock_precedes_grant_and_combat() {
        let env = candidate();
        {
            let mut sim = env.state().borrow_mut();
            sim.player.in_combat = true;
            let record = sim.pvp_talent_tooltip.catalog.get_mut(&5573).unwrap();
            record.eligibility_by_position.insert(0, false);
            record.eligibility_by_position.insert(1, false);
            record.grant_rejected_by_item = true;
            record.granted_item_id = Some(6948);
            record.eligibility_level_failed = true;
        }
        hover(&env, false, "UNLOCKED_AT_LEVEL:format(25)");
    }

    #[test]
    fn tooltip_pvp_talent_list_rest_error() {
        let env = candidate();
        env.state().borrow_mut().pvp_talent_tooltip.rest_permission = Some(false);
        hover(&env, false, "TALENT_TOOLTIP_ADD_REST_ERROR_PVP");
    }

    #[test]
    fn tooltip_pvp_talent_list_preview() {
        let env = candidate();
        hover(&env, false, "TALENT_TOOLTIP_ADDPREVIEWPOINT");
    }

    fn grant(essence: bool) -> WowLuaEnv {
        let env = candidate();
        {
            let mut sim = env.state().borrow_mut();
            let record = sim.pvp_talent_tooltip.catalog.get_mut(&5573).unwrap();
            record.grant_rejected_by_item = true;
            record.granted_item_id = Some(6948);
            record.granted_by_essence = essence;
        }
        env
    }

    #[test]
    fn tooltip_pvp_talent_list_item_grant() {
        let env = grant(false);
        hover(
            &env,
            false,
            r#"TALENT_GRANTED_BY_ITEM:format("Hearthstone")"#,
        );
    }

    #[test]
    fn tooltip_pvp_talent_list_essence_grant() {
        let env = grant(true);
        hover(&env, false, "PVP_TALENT_GRANTED_BY_AZERITE_ESSENCE");
    }
}
