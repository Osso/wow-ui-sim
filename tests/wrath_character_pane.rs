//! The original Wrath character pane shows the values of the player.
#![cfg(feature = "client-wrath")]

use crate::common;

#[test]
fn defense_and_rating_columns_show_values() {
    let env = common::panel_fixtures::setup_env();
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
    scenario_env()
        .exec(
            r#"
            local function row(name)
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
            assert(IsFactionInactive(row("Booty Bay")) == true)
            assert(IsFactionInactive(1) == false and IsFactionInactive(999) == false)
            local header = {GetFactionInfo(row("Inactive"))}
            assert(select("#", GetFactionInfo(row("Inactive"))) == 13)
            assert(header[2] == "" and header[3] == 1 and header[9] == true and header[10] == false)
            assert(header[4] == 0 and header[5] == 0 and header[6] == 0)
            for _, i in ipairs({7, 8, 11, 12, 13}) do assert(header[i] == nil, i) end
            SetFactionActive(row("Booty Bay"))
            assert(not row("Inactive"))

            SetWatchedFactionIndex(row("Stormwind"))
            assert(GetWatchedFactionInfo() == "Stormwind")
            SetWatchedFactionIndex(0)
            assert(GetWatchedFactionInfo() == nil)
            "#,
        )
        .expect("reputation list");
}

#[test]
fn skill_currency_and_companion_lists_have_rows() {
    scenario_env()
        .exec(
            r#"
            ShowUIPanel(CharacterFrame)
            ToggleCharacter("SkillFrame")
            local count = GetNumSkillLines()
            assert(GetSkillLineInfo(1) == "Weapon Skills" and count > 5)
            CollapseSkillHeader(1)
            assert(GetNumSkillLines() == count - 5)
            ExpandSkillHeader(1)
            assert(GetNumSkillLines() == count)

            assert(GetCurrencyListInfo(2) == "Badge of Justice")

            ToggleCharacter("PetPaperDollFrame")
            PetPaperDollFrame_SetTab(3)
            assert(CompanionButton1:IsEnabled() and CompanionButton1.creatureID)
            CallCompanion("MOUNT", 1)
            assert(select(5, GetCompanionInfo("MOUNT", 1)) and IsMounted())
            DismissCompanion("MOUNT")
            assert(not select(5, GetCompanionInfo("MOUNT", 1)) and not IsMounted())
            CallCompanion("CRITTER", 2)
            assert(select(5, GetCompanionInfo("CRITTER", 2)))
            assert(not select(5, GetCompanionInfo("CRITTER", 1)))
            "#,
        )
        .expect("skills, currency and companions");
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
