//! The original Wrath character pane shows the values of the player.
#![cfg(feature = "client-wrath")]

use crate::common;

#[test]
fn defense_and_rating_columns_show_values() {
    let env = scenario_env();
    env.exec(
        r#"
        ShowUIPanel(CharacterFrame)
        UpdatePaperdollStats("PlayerStatFrameRight", "PLAYERSTAT_DEFENSES")
        for index = 1, 6 do
            local text = _G["PlayerStatFrameRight" .. index .. "StatText"]:GetText()
            assert(text and text ~= "", "defense row " .. index)
        end
        assert(PlayerStatFrameRight2StatText:GetText():find(tostring(UnitLevel("player") * 5)), "defense skill")

        UpdatePaperdollStats("PlayerStatFrameLeft", "PLAYERSTAT_MELEE_COMBAT")
        assert(GetCombatRating(CR_HIT_MELEE) == 0, "no hit rating in the model")
        assert(GetCombatRating(CR_HASTE_MELEE) > 0 and GetCombatRating(CR_HASTE_SPELL) > 0, "haste")
        assert(GetCombatRating(CR_CRIT_SPELL) == GetCombatRating(CR_CRIT_MELEE), "crit")
        "#,
    )
    .expect("character statistics");
}

#[test]
fn title_list_shows_complete_names() {
    let env = common::panel_fixtures::setup_env();
    env.state().borrow_mut().titles = vec!["the Patient".into(), "Jenkins".into()];
    env.exec(
        r#"
        assert(select('#', GetTitleName(1)) == 1 and IsTitleKnown(3) == 0)
        ShowUIPanel(CharacterFrame)
        PlayerTitleFrame_UpdateTitles()
        local names = {}
        for _, title in ipairs(PlayerTitleFrame.titles) do names[title.name] = true end
        assert(names["the Patient"] and names["Jenkins"], "no letter is lost")
        "#,
    )
    .expect("title list");
}

fn scenario_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env
}

#[test]
fn reputation_rows_open_close_and_move_to_inactive() {
    let env = scenario_env();
    env.exec(
            r#"
            function row(name)
                for index = 1, GetNumFactions() do
                    if GetFactionInfo(index) == name then return index end
                end
            end
            ShowUIPanel(CharacterFrame)
            ToggleCharacter("ReputationFrame")
            ReputationFrame_Update()
            assert(ReputationBar1FactionName:GetText() == "The Burning Crusade")

            local _, _, standing, low, high, value, _, _, isHeader, _, hasRep = GetFactionInfo(1)
            assert(standing == 4 and low == 0 and high == 3000 and value == 0)
            assert(isHeader == true and hasRep == false, "header with a faction record")

            local count = GetNumFactions()
            CollapseFactionHeader(row("Alliance"))
            assert(GetNumFactions() == count - 5 and row("Booty Bay"), "only the inner list closes")
            ExpandFactionHeader(row("Alliance"))
            assert(GetNumFactions() == count)

            SetSelectedFaction(row("Booty Bay"))
            CollapseFactionHeader(row("The Burning Crusade"))
            assert(GetSelectedFaction() == row("Booty Bay"), "the selection stays on its faction")

            FactionToggleAtWar(row("Booty Bay"))
            assert(select(7, GetFactionInfo(row("Booty Bay"))), "at war")
            SetFactionInactive(row("Booty Bay"))
            assert(row("Booty Bay") == GetNumFactions() and row("Inactive"), "inactive list")
            local _, _, standing, low, high, value = GetFactionInfo(row("Inactive"))
            assert(standing == 1 and low == 0 and high == 0 and value == 0, "inactive header")
            assert(IsFactionInactive(row("Booty Bay")) == true)
            assert(IsFactionInactive(1) == false and IsFactionInactive(999) == false)
            CollapseFactionHeader(row("Classic"))
            CollapseFactionHeader(1)
            local title = _G["ReputationBar" .. row("Inactive") .. "FactionName"]
            assert(title:IsVisible() and title:GetText() == "Inactive", "the panel draws the header")
            ExpandFactionHeader(1)
            ExpandFactionHeader(row("Classic"))
            SetFactionActive(row("Booty Bay"))
            assert(not row("Inactive"))
            "#,
        )
        .expect("reputation list");
    for (index, expected) in [("row('Stormwind')", "'Stormwind'"), ("0", "nil")] {
        env.exec(&format!("SetWatchedFactionIndex({index})"))
            .expect("watch request");
        env.process_timers().expect("the watch changes");
        env.exec(&format!("assert(GetWatchedFactionInfo() == {expected})"))
            .expect("watched faction");
    }
}

/// The original FrameXML/QuestInfo.lua:148 reads each reward faction with `GetFactionInfoByID`.
#[test]
fn quest_reward_reputations_show_the_faction_of_the_list() {
    let env = scenario_env();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .processed_reward_factions = vec![(72, 500)];
    env.exec(
        r#"
        local anchor = CreateFrame("Frame", nil, UIParent)
        assert(QuestInfo_DoReputations(anchor) == QuestInfoReputationsFrame)
        assert(QuestInfoReputation1Faction:GetText() == format(REWARD_REPUTATION, "Stormwind"))
        assert(QuestInfoReputation1Amount:GetText() == "5")
        assert(not QuestInfoReputation2:IsShown())
        "#,
    )
    .expect("quest reward reputations");
}

/// INFERRED from Mists (clean room answer 175).
#[test]
fn the_watch_and_its_event_change_after_the_setter_returned() {
    use wow_ui_sim::lua_api::state::FactionEntry;
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    let row = |faction_id, name: &str, is_header| FactionEntry {
        faction_id,
        name: name.into(),
        is_header,
        ..FactionEntry::default()
    };
    env.state().borrow_mut().factions = vec![
        row(469, "Alliance", true),
        row(72, "Stormwind", false),
        row(47, "Ironforge", false),
    ];
    common::watched_faction::assert_the_watch_changes_after_the_setter(&env);
    common::watched_faction::assert_the_setter_checks_its_argument(&env);
}

/// The original check box updates the bar directly after the setter; the event updates it again.
#[test]
fn the_original_check_box_shows_the_watch_bar_after_the_answer() {
    let env = scenario_env();
    env.exec(
        r#"
        ShowUIPanel(CharacterFrame)
        ToggleCharacter("ReputationFrame")
        for index = 1, GetNumFactions() do
            if GetFactionInfo(index) == "Stormwind" then SetSelectedFaction(index) end
        end
        ReputationDetailFrame:Show()
        ReputationFrame_Update()
        ReputationWatchBar_Update()
        assert(not ReputationWatchBar:IsShown())
        ReputationDetailMainScreenCheckBox:Click()
        "#,
    )
    .expect("click the check box");
    env.process_timers().expect("the watch changes");
    env.exec(
        r#"
        assert(GetWatchedFactionInfo() == "Stormwind")
        assert(ReputationWatchBar:IsShown(), "the event shows the bar")
        "#,
    )
    .expect("watch bar");
}

#[test]
fn faction_info_without_a_record_has_thirteen_values() {
    use wow_ui_sim::lua_api::state::FactionEntry;
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.state().borrow_mut().factions = vec![FactionEntry {
        faction_id: 72,
        name: "Stormwind".into(),
        ..FactionEntry::default()
    }];
    env.exec(
        r##"
        function check(index, expected)
            local values = {GetFactionInfo(index)}
            assert(select("#", GetFactionInfo(index)) == 13, index)
            for i = 1, 13 do
                assert(values[i] == expected[i], index .. ": value " .. i .. " is " .. tostring(values[i]))
            end
        end
        for _, index in ipairs({0, -1, 3, 999}) do check(index, {nil, nil, 1, 0, 0, 0}) end

        SetFactionInactive(1)
        check(1, {"Inactive", "", 1, 0, 0, 0, nil, nil, true, false, nil, nil, nil})
        CollapseFactionHeader(1)
        check(1, {"Inactive", "", 1, 0, 0, 0, nil, nil, true, true, nil, nil, nil})
        "##,
    )
    .expect("inactive header and missing rows");
    env.state().borrow_mut().factions.push(FactionEntry {
        name: "Other".into(),
        is_header: true,
        ..FactionEntry::default()
    });
    env.exec(
        r#"
        local other = {"Other", "", 1, 0, 0, 0, nil, nil, true, false, nil, nil, nil}
        for _, index in ipairs({0, -1, 999}) do check(index, other) end
        "#,
    )
    .expect("an index outside the list reads the Other header");
}

#[test]
fn skill_currency_and_companion_lists_have_rows() {
    let env = scenario_env();
    env.exec(
        r#"
            ShowUIPanel(CharacterFrame)
            ToggleCharacter("SkillFrame")
            local count = GetNumSkillLines()
            assert(GetSkillLineInfo(4) == "Weapon Skills" and count > 8)
            CollapseSkillHeader(4)
            assert(GetNumSkillLines() == count - 5)
            ExpandSkillHeader(4)
            assert(GetNumSkillLines() == count)

            assert(GetCurrencyListInfo(2) == "Badge of Justice")

            ToggleCharacter("PetPaperDollFrame")
            PetPaperDollFrame_SetTab(3)
            assert(CompanionButton1:IsEnabled() and CompanionButton1.creatureID)
            A_Admin.SetManualClock(1000)
            CallCompanion("MOUNT", 99)
            assert(UnitCastingInfo("player") == nil, "a bad index does nothing")
            CallCompanion("MOUNT", 1)
            assert(UnitCastingInfo("player") and not IsMounted())
            A_Admin.AdvanceTime(3)
            "#,
    )
    .expect("skills, currency and the cast of a mount");
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    env.exec(
        r#"
            assert(select(5, GetCompanionInfo("MOUNT", 1)) and IsMounted())
            DismissCompanion("MOUNT")
            assert(not select(5, GetCompanionInfo("MOUNT", 1)) and not IsMounted())
            CallCompanion("CRITTER", 2)
            assert(select(5, GetCompanionInfo("CRITTER", 2)))
            assert(not select(5, GetCompanionInfo("CRITTER", 1)))
            "#,
    )
    .expect("companions");
}

/// `PetPaperDollFrame.lua:588-594` multiplies the gains by the modifiers of the pet.
#[test]
fn the_pet_tab_shows_the_stamina_tooltip() {
    scenario_env()
        .exec(
            r#"
            A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
            PetPaperDollFrame_SetStats()
            assert(PetStatFrame3.tooltip2 == "Increases Health by 0", PetStatFrame3.tooltip2)
            assert(GetUnitPowerModifier("pet") == 1)
            A_Admin.SetUnitModifiers("pet", 0.5, 0.75)
            assert(GetUnitHealthModifier("pet") == 0.5 and GetUnitPowerModifier("pet") == 0.75)
            "#,
        )
        .expect("pet attribute tooltips");
}

#[test]
fn equipment_manager_saves_shows_uses_and_deletes_a_set() {
    scenario_env()
        .exec(
            r#"
            ShowUIPanel(CharacterFrame)
            GearManagerDialog:Show()
            GearManagerDialogPopup:Show()
            assert(GetNumMacroIcons() > 100)
            assert(GetMacroIconInfo(1) == "Interface\\Icons\\INV_Misc_QuestionMark")

            EquipmentManagerIgnoreSlotForSave(1)
            SaveEquipmentSet("Tank", -16)
            assert(GetNumEquipmentSets() == 1)
            local name, icon = GetEquipmentSetInfo(1)
            assert(name == "Tank" and icon == GetInventoryItemTexture("player", 16), "icon of the slot")
            assert(GearSetButton1Name:GetText() == "Tank", "set button")
            local items = GetEquipmentSetItemIDs("Tank")
            assert(#items == 19 and items[1] == 1, "ignored slot")
            assert(items[16] == GetInventoryItemID("player", 16), "saved item")

            GameTooltip:SetOwner(UIParent, "ANCHOR_CENTER")
            GameTooltip:SetEquipmentSet("Tank")
            assert(GameTooltipTextLeft1:GetText() == "Tank", "tooltip")

            EquipmentManager_EquipSet("Tank")
            assert(GearManagerDialog.selectedSetName == "Tank", "event gives the name")

            SaveEquipmentSet("Tank", 2)
            assert(GetNumEquipmentSets() == 1, "overwrite")
            assert(select(2, GetEquipmentSetInfo(1)) == GetMacroIconInfo(2))
            DeleteEquipmentSet("Tank")
            assert(GetNumEquipmentSets() == 0 and not GetEquipmentSetInfoByName("Tank"))
            "#,
        )
        .expect("equipment manager");
}

/// `PaperDollFrame.lua:2408` looks for the icon of the set with `==` in the list of
/// `GetEquipmentSetIconInfo`, and adds a row when no icon is equal. The second result is
/// negative for an equipped item.
#[test]
fn the_gear_set_popup_finds_the_icon_of_the_equipped_item() {
    scenario_env()
        .exec(
            r#"
            ShowUIPanel(CharacterFrame)
            GearManagerDialog:Show()
            SaveEquipmentSet("Tank", -16)
            GearSetButton1:Click()
            assert(GearManagerDialog.selectedSet == GearSetButton1, "selected set")
            GearManagerDialogPopup:Show()

            local selected = assert(GearManagerDialogPopup.selectedIcon, "selected icon")
            local texture, source = GetEquipmentSetIconInfo(selected)
            assert(texture == GetInventoryItemTexture("player", 16), tostring(texture))
            assert(source < 0, "row of an equipped item, not an added row: " .. source)
            "#,
        )
        .expect("gear set popup");
}

/// Stock files compare the result of a function with `Texture:GetTexture` and with the
/// result of other functions, so all functions give one spelling of the path.
#[test]
fn texture_functions_give_the_path_that_a_texture_returns() {
    scenario_env()
        .exec(
            r#"
            local shown = CharacterFrame:CreateTexture()
            local function check(name, texture)
                assert(type(texture) == "string", name .. ": " .. tostring(texture))
                assert(texture:find("^Interface\\"), name .. ": " .. texture)
                shown:SetTexture(texture)
                assert(shown:GetTexture() == texture, name .. ": " .. shown:GetTexture())
            end
            check("GetInventorySlotInfo", select(2, GetInventorySlotInfo("HeadSlot")))
            check("GetInventoryItemTexture", GetInventoryItemTexture("player", 16))
            check("GetContainerItemInfo", (GetContainerItemInfo(0, 1)))
            check("GetItemInfo", select(10, GetItemInfo(6948)))
            check("GetTalentTabInfo", select(2, GetTalentTabInfo(1)))
            check("GetTalentInfo", select(2, GetTalentInfo(1, 1)))
            check("GetAchievementInfo", select(10, GetAchievementInfo(6)))
            check("GetSpellInfo", select(3, GetSpellInfo(635)))
            check("GetMacroIconInfo", GetMacroIconInfo(2))

            assert(select(10, GetItemInfo(6948)) == [[Interface\Icons\INV_MISC_RUNE_01]])
            assert(select(2, GetInventorySlotInfo("HeadSlot"))
                == [[Interface\PaperDoll\UI-PaperDoll-Slot-Head]])
            assert(select(2, GetTalentTabInfo(1)) == select(3, GetSpellInfo(635)), "same icon")
            "#,
        )
        .expect("texture results");
}

/// Runs `body` with a set "Tank" that saves the main hand item and an empty head slot. The
/// bags are empty, and `errors` collects the texts of the original UIErrorsFrame.
fn use_saved_set(body: &str) {
    scenario_env()
        .exec(&format!(
            r#"
            local HEAD, MAIN, OTHER_HEAD, OTHER_MAIN, HEARTHSTONE = 1, 16, 7997, 25, 6948
            local function worn(slot) return GetInventoryItemID("player", slot) end
            local errors = {{}}
            hooksecurefunc(UIErrorsFrame, "AddMessage", function(_, text) errors[#errors + 1] = text end)
            A_Admin.ClearBags()
            A_Admin.UnequipItem(HEAD)
            local saved = worn(MAIN)
            assert(saved and saved ~= OTHER_MAIN)
            SaveEquipmentSet("Tank", 1)
            {body}
            "#
        ))
        .expect("use a saved set");
}

#[test]
fn using_a_set_puts_the_old_items_into_the_bags() {
    use_saved_set(
        r#"
        PickupInventoryItem(MAIN)
        PickupContainerItem(0, 3)
        assert(GetContainerItemID(0, 3) == saved and not worn(MAIN))
        A_Admin.EquipItem(MAIN, OTHER_MAIN)
        A_Admin.EquipItem(HEAD, OTHER_HEAD)

        EquipmentManager_EquipSet("Tank")
        assert(worn(MAIN) == saved, "the saved item is worn")
        assert(GetContainerItemID(0, 3) == OTHER_MAIN, "the old item takes its place")
        assert(not worn(HEAD) and GetContainerItemID(0, 1) == OTHER_HEAD, "the empty slot is empty")
        assert(#errors == 0, errors[1])
        "#,
    );
}

#[test]
fn full_bags_stop_the_whole_set_with_the_client_error() {
    use_saved_set(
        r#"
        A_Admin.EquipItem(HEAD, OTHER_HEAD)
        A_Admin.EquipItem(MAIN, OTHER_MAIN)
        for bag = 0, NUM_BAG_SLOTS do
            for slot = 1, GetContainerNumSlots(bag) do A_Admin.AddBagItem(bag, slot, HEARTHSTONE) end
        end
        A_Admin.AddBagItem(0, 3, saved)

        EquipmentManager_EquipSet("Tank")
        assert(worn(HEAD) == OTHER_HEAD and worn(MAIN) == OTHER_MAIN, "nothing moves")
        assert(GetContainerItemID(0, 3) == saved, "the saved item stays in the bag")
        assert(#errors == 1 and errors[1] == EQUIPMENT_MANAGER_BAGS_FULL, tostring(errors[1]))
        assert(not UseEquipmentSet("Tank"))
        "#,
    );
}

#[test]
fn a_missing_saved_item_keeps_the_worn_item() {
    use_saved_set(
        r#"
        A_Admin.EquipItem(MAIN, OTHER_MAIN)
        EquipmentManager_EquipSet("Tank")
        assert(worn(MAIN) == OTHER_MAIN, "no item comes from nothing")
        assert(errors[1] == EQUIPMENT_MANAGER_MISSING_ITEM:format("Tank"), tostring(errors[1]))
        "#,
    );
}

#[test]
fn unused_currency_moves_to_its_own_header_and_back() {
    scenario_env()
        .exec(
            r#"
            local function row(name)
                for index = 1, GetCurrencyListSize() do
                    local rowName, header, _, unused = GetCurrencyListInfo(index)
                    if rowName == name then return index, header, unused end
                end
            end
            local size, name = GetCurrencyListSize(), (GetCurrencyListInfo(2))
            SetCurrencyUnused(2, 1)
            local index, header, unused = row(name)
            assert(not header and unused and index > row("Unused"), "row below the new header")
            SetCurrencyUnused(index, 0)
            assert(GetCurrencyListSize() == size and not row("Unused"))
            assert(select(3, row(name)) == false)
            "#,
        )
        .expect("unused currency");
}
