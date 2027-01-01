use crate::common;

use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn run_standard_startup(env: &WowLuaEnv, mut after_step: impl FnMut()) {
    common::fire_addon_loaded(env, "WoWUISim");
    for event in ["VARIABLES_LOADED", "PLAYER_LOGIN"] {
        env.fire_event(event).ok();
        after_step();
    }
    env.fire_edit_mode_layouts_updated().ok();
    after_step();
    common::call_global_if_present(env, "RequestTimePlayed");
    common::fire_player_entering_world(env, true, false);
    after_step();

    for event in [
        "UNIT_AURA",
        "BAG_UPDATE_DELAYED",
        "QUEST_LOG_UPDATE",
        "GROUP_ROSTER_UPDATE",
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
        "UPDATE_CHAT_WINDOWS",
    ] {
        env.fire_event(event).ok();
        after_step();
    }

    env.fire_on_update(0.016).ok();
    after_step();
}

fn load_and_startup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons(&ui);

    for (_name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path).expect("Failed to load Blizzard addon");
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    run_standard_startup(&env, || {});
    env
}

prefork_full_ui_case! {
fn startup_collection_secondary_transmog_reads_equipped_item(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.EquipItem(1, 12640)
        local location = ItemLocation:CreateFromEquipmentSlot(1)
        assert(C_Item.DoesItemExist(location))
        assert(TransmogUtil.IsSecondaryTransmoggedForItemLocation(location) == false)
        local info = C_Item.GetAppliedItemTransmogInfo(location)
        assert(info and info.appearanceID == 0 and info.secondaryAppearanceID == 0 and info.illusionID == 0)
    "#).unwrap();
    {
        use wow_ui_sim::lua_api::state::{AppliedTransmog, BagItem};
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.player.equipped_items.get_mut(&1).unwrap().applied_transmog = Some(AppliedTransmog {
            appearance_id: 111, secondary_appearance_id: 222, illusion_id: 333,
        });
        sim.bag_items.insert((0, 1), BagItem {
            item_id: 12633, stack_count: 1, hyperlink: None, durability: None,
            applied_transmog: Some(AppliedTransmog { appearance_id: 444, secondary_appearance_id: 0, illusion_id: 555 }),
            owned_identity: None,
        });
    }
    env.exec(r#"
        local equipped = ItemLocation:CreateFromEquipmentSlot(1)
        local bag = ItemLocation:CreateFromBagAndSlot(0, 1)
        local function check(location, appearance, secondary, illusion)
            local info = C_Item.GetAppliedItemTransmogInfo(location)
            assert(info.appearanceID == appearance and info.secondaryAppearanceID == secondary and info.illusionID == illusion)
            assert(type(info.IsEqual) == 'function')
            assert(TransmogUtil.IsSecondaryTransmoggedForItemLocation(location) == (secondary ~= 0))
        end
        check(equipped, 111, 222, 333)
        check(bag, 444, 0, 555)
        PickupInventoryItem(1)
        C_Container.PickupContainerItem(0, 1)
        check(bag, 111, 222, 333)
        check(equipped, 444, 0, 555)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn the_dressing_room_reads_the_look_of_a_worn_item(env: &WowLuaEnv) {
    let (item_id, own_look) = {
        let state = env.state();
        let sim = state.borrow();
        let look = sim.world.transmog_appearances.iter().find(|look| look.item_mod_id == 0);
        let look = look.expect("a supplied look");
        (look.item_id, look.source_id)
    };
    env.exec(&format!(r#"
        A_Admin.EquipItem(1, {item_id})
        Location = ItemLocation:CreateFromEquipmentSlot(1)
        OwnLook = {own_look}
        assert(C_Item.GetBaseItemTransmogInfo(Location).appearanceID == OwnLook)
        assert(C_Item.GetCurrentItemTransmogInfo(Location).appearanceID == OwnLook)
        DressUpItemLocation(Location)
        assert(DressUpFrame:IsShown())
        HideUIPanel(DressUpFrame)
        assert(not pcall(C_Item.GetCurrentItemTransmogInfo, nil))
    "#)).unwrap();
    env.state().borrow_mut().player.equipped_items.get_mut(&1).unwrap().applied_transmog =
        Some(wow_ui_sim::lua_api::state::AppliedTransmog {
            appearance_id: 111, secondary_appearance_id: 0, illusion_id: 333,
        });
    env.exec(r#"
        local current = C_Item.GetCurrentItemTransmogInfo(Location)
        assert(current.appearanceID == 111 and current.illusionID == 333)
        assert(C_Item.GetBaseItemTransmogInfo(Location).appearanceID == OwnLook)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn startup_wardrobe_tab_has_transmog_locations(env: &WowLuaEnv) {
        let result: String = env
            .eval(
                r#"
                local appearanceSlotInfo, illusionSlotInfo = C_TransmogOutfitInfo.GetAllSlotLocationInfo()
                if type(appearanceSlotInfo) ~= "table" or #appearanceSlotInfo == 0 then
                    return "missing_appearance_slot_info"
                end
                if type(illusionSlotInfo) ~= "table" then
                    return "missing_illusion_slot_info"
                end

                local transmogLocation = TransmogUtil.GetTransmogLocation("HEADSLOT", Enum.TransmogType.Appearance, false)
                if not transmogLocation then
                    return "missing_head_transmog_location"
                end
                if transmogLocation:GetSlotName() ~= "HEADSLOT" then
                    return "wrong_slot_name:" .. tostring(transmogLocation:GetSlotName())
                end

                return "ok"
                "#,
            )
            .expect("wardrobe transmog location probe should run");

        assert_eq!(result, "ok");
}
}

prefork_full_ui_case! {
fn startup_wardrobe_can_switch_from_armor_to_weapon_slot(env: &WowLuaEnv) {
        let result: String = env
            .eval(
                r#"
                ToggleCollectionsJournal(5)
                if CollectionsJournal and CollectionsJournal_SetTab then
                    CollectionsJournal_SetTab(CollectionsJournal, 5)
                end

                local itemsFrame = WardrobeCollectionFrame and WardrobeCollectionFrame.ItemsCollectionFrame
                if not itemsFrame then
                    return "missing_items_frame"
                end

                local headLocation = TransmogUtil.GetTransmogLocation("HEADSLOT", Enum.TransmogType.Appearance, false)
                local mainHandLocation = TransmogUtil.GetTransmogLocation("MAINHANDSLOT", Enum.TransmogType.Appearance, false)
                if not headLocation or not mainHandLocation then
                    return "missing_location"
                end
                if mainHandLocation:GetArmorCategoryID() ~= nil then
                    return "weapon_has_armor_category"
                end

                local headOk, headErr = pcall(function()
                    itemsFrame:SetActiveSlot(headLocation)
                end)
                if not headOk then
                    return "head_error:" .. tostring(headErr)
                end

                local weaponOk, weaponErr = pcall(function()
                    itemsFrame:SetActiveSlot(mainHandLocation)
                end)
                if not weaponOk then
                    return "weapon_error:" .. tostring(weaponErr)
                end

                return "ok"
                "#,
            )
            .expect("wardrobe armor-to-weapon slot switch probe should run");

        assert_eq!(result, "ok");
}
}

prefork_full_ui_case! {
fn startup_wardrobe_weapon_slots_open_with_looks(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/wardrobe_weapon_slots.lua")).unwrap();
}
}

// Forever has no illusion table.
#[cfg(feature = "retail-12-0-5")]
prefork_full_ui_case! {
fn startup_wardrobe_lists_the_weapon_illusions_of_the_client(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(include_str!("fixtures/wardrobe_illusions.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn startup_wardrobe_new_badge_tracks_supplied_source(env: &WowLuaEnv) {
    let visual_id: i32 = env.eval(r#"
        ToggleCollectionsJournal(5)
        CollectionsJournal_SetTab(CollectionsJournal, 5)
        local items = WardrobeCollectionFrame.ItemsCollectionFrame
        local location = TransmogUtil.GetTransmogLocation("MAINHANDSLOT", Enum.TransmogType.Appearance, false)
        items:SetActiveSlot(location)
        assert(items.filteredVisualsList[1], "weapon fixture must contain a visual")
        return items.filteredVisualsList[1].visualID
    "#).expect("original wardrobe must display a weapon visual");
    let source_id = {
        let sim = env.state().borrow();
        sim.world.transmog_appearances.iter()
            .find(|row| row.visual_id == visual_id)
            .expect("displayed visual must have a source").source_id
    };
    for is_new in [true, false] {
        {
            let mut sim = env.state().borrow_mut();
            if is_new {
                sim.transmog_new_sources.insert(i64::from(source_id));
            } else {
                sim.transmog_new_sources.remove(&i64::from(source_id));
            }
        }
        let shown: bool = env.eval(r#"
            local items = WardrobeCollectionFrame.ItemsCollectionFrame
            items:UpdateItems()
            return items.Models[1].NewString:IsShown()
        "#).expect("original wardrobe update must render the badge");
        assert_eq!(shown, is_new);
    }
}
}

prefork_full_ui_case! {
fn startup_wardrobe_head_appearances_are_displayable(env: &WowLuaEnv) {
        let result: String = env
            .eval(
                r#"
                ToggleCollectionsJournal(5)
                if CollectionsJournal and CollectionsJournal_SetTab then
                    CollectionsJournal_SetTab(CollectionsJournal, 5)
                end

                local itemsFrame = WardrobeCollectionFrame and WardrobeCollectionFrame.ItemsCollectionFrame
                if not itemsFrame then
                    return "missing_items_frame"
                end

                local headLocation = TransmogUtil.GetTransmogLocation("HEADSLOT", Enum.TransmogType.Appearance, false)
                if not headLocation then
                    return "missing_head_location"
                end

                itemsFrame:SetActiveSlot(headLocation)
                local model = itemsFrame.Models and itemsFrame.Models[1]
                if not model or not model.visualInfo then
                    return "missing_visual_info"
                end
                if not model.visualInfo.canDisplayOnPlayer then
                    return "not_displayable"
                end
                if model.SlotInvalidTexture:IsShown() then
                    return "invalid_overlay_shown"
                end

                return "ok"
                "#,
            )
            .expect("wardrobe displayability probe should run");

        assert_eq!(result, "ok");
}
}

prefork_full_ui_case! {
fn startup_wardrobe_filter_dropdown_click_toggles_not_collected(env: &WowLuaEnv) {
        let setup_result: String = env
            .eval(
                r#"
                ToggleCollectionsJournal(5)
                if CollectionsJournal and CollectionsJournal_SetTab then
                    CollectionsJournal_SetTab(CollectionsJournal, 5)
                end

                local wardrobeFrame = WardrobeCollectionFrame
                local itemsFrame = wardrobeFrame and wardrobeFrame.ItemsCollectionFrame
                local filterButton = wardrobeFrame and wardrobeFrame.FilterButton
                if not itemsFrame or not filterButton then
                    return "missing_wardrobe_filter"
                end

                local headLocation = TransmogUtil.GetTransmogLocation("HEADSLOT", Enum.TransmogType.Appearance, false)
                if not headLocation then
                    return "missing_head_location"
                end
                itemsFrame:SetActiveSlot(headLocation)

                if not filterButton:IsEnabled() then
                    return "filter_disabled"
                end
                return "ready"
                "#,
            )
            .expect("wardrobe filter dropdown probe should run");

        assert_eq!(setup_result, "ready");

        let state = env.state();
        let filter_button_id = {
            let sim = state.borrow();
            let wardrobe_id = sim
                .widgets
                .get_id_by_name("WardrobeCollectionFrame")
                .expect("WardrobeCollectionFrame should exist");
            sim.widgets
                .get(wardrobe_id)
                .and_then(|frame| frame.children_keys.get("FilterButton"))
                .copied()
                .expect("WardrobeCollectionFrame FilterButton should exist")
        };
        let left_button = env.lua_string("LeftButton");
        env.fire_script_handler(filter_button_id, "OnMouseDown", vec![left_button])
            .expect("wardrobe filter OnMouseDown should dispatch");

        let result: String = env
            .eval(
                r#"
                local filterButton = WardrobeCollectionFrame.FilterButton
                if not filterButton:IsMenuOpen() then
                    return "menu_not_open"
                end

                local notCollectedButton
                local function inspectButton(button)
                    local text = button:GetText()
                    if (text == nil or text == "") and button.fontString then
                        text = button.fontString:GetText()
                    end
                    if text == NOT_COLLECTED then
                        notCollectedButton = button
                    end
                end

                for _, button in ipairs(filterButton.__wow_menu_buttons or {}) do
                    inspectButton(button)
                end
                if not notCollectedButton and filterButton.menu then
                    for _, child in ipairs({ filterButton.menu:GetChildren() }) do
                        if child.GetText then
                            inspectButton(child)
                        end
                    end
                end
                if not notCollectedButton then
                    return "missing_not_collected_button"
                end

                C_TransmogCollection.SetUncollectedShown(true)
                notCollectedButton:Click()
                if C_TransmogCollection.GetUncollectedShown() then
                    return "not_collected_still_enabled"
                end

                return "ok"
                "#,
            )
            .expect("wardrobe filter dropdown probe should run");

        assert_eq!(result, "ok");
}
}

prefork_full_ui_case! {
fn startup_wardrobe_class_dropdown_uses_localized_radio_rows(env: &WowLuaEnv) {
        let result: String = env
            .eval(
                r#"
                ToggleCollectionsJournal(5)
                if CollectionsJournal and CollectionsJournal_SetTab then
                    CollectionsJournal_SetTab(CollectionsJournal, 5)
                end

                local dropdown = WardrobeCollectionFrame and WardrobeCollectionFrame.ClassDropdown
                if not dropdown then
                    return "missing_class_dropdown"
                end

                dropdown:Show()
                dropdown:Refresh()
                dropdown:OpenMenu()

                local selectedText = dropdown.Text and dropdown.Text:GetText() or dropdown:GetText()
                if type(selectedText) ~= "string" or not selectedText:find("|c") then
                    return "selected_not_colored:" .. tostring(selectedText)
                end
                if selectedText:find("PALADIN", 1, true) then
                    return "selected_uppercase:" .. selectedText
                end
                local paladinColor = GetClassColorObj("PALADIN")
                if selectedText ~= paladinColor:WrapTextInColorCode("Paladin") then
                    return "selected_color:" .. selectedText
                end

                local firstButton
                local function inspectButton(button)
                    local text = button:GetText()
                    if (text == nil or text == "") and button.fontString then
                        text = button.fontString:GetText()
                    end
                    if text == "Warrior" then
                        firstButton = button
                    end
                end

                for _, button in ipairs(dropdown.__wow_menu_buttons or {}) do
                    inspectButton(button)
                end
                if not firstButton and dropdown.menu then
                    for _, child in ipairs({ dropdown.menu:GetChildren() }) do
                        if child.GetText then
                            inspectButton(child)
                        end
                    end
                end
                if not firstButton then
                    return "missing_warrior_button"
                end
                if not firstButton.leftTexture1 then
                    return "missing_radio_texture"
                end

                return "ok"
                "#,
            )
            .expect("wardrobe class dropdown probe should run");

        assert_eq!(result, "ok");
}
}

prefork_full_ui_case! {
fn startup_collections_journal_closes_on_escape(env: &WowLuaEnv) {

        env.exec("ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)")
            .expect("collections journal should open");
        let opened: bool = env
            .eval("return CollectionsJournal and CollectionsJournal:IsShown()")
            .expect("collections journal open state should be readable");
        assert!(opened, "CollectionsJournal should be shown before Escape");

        env.send_key_press("ESCAPE", None)
            .expect("Escape dispatch should succeed");
        let closed_without_menu: bool = env
            .eval(
                "return (not CollectionsJournal:IsShown()) \
                    and (GameMenuFrame == nil or not GameMenuFrame:IsShown())",
            )
            .expect("collections journal closed state should be readable");
        assert!(
            closed_without_menu,
            "Escape should close CollectionsJournal through the UIPanel close path"
        );
}
}

prefork_full_ui_case! {
fn startup_adventure_guide_closes_on_escape(env: &WowLuaEnv) {

        env.exec("ToggleEncounterJournal()")
            .expect("adventure guide should open");
        let opened: bool = env
            .eval("return EncounterJournal and EncounterJournal:IsShown()")
            .expect("adventure guide open state should be readable");
        assert!(opened, "EncounterJournal should be shown before Escape");

        env.send_key_press("ESCAPE", None)
            .expect("Escape dispatch should succeed");
        let closed_without_menu: bool = env
            .eval(
                "return (not EncounterJournal:IsShown()) \
                    and (GameMenuFrame == nil or not GameMenuFrame:IsShown())",
            )
            .expect("adventure guide closed state should be readable");
        assert!(
            closed_without_menu,
            "Escape should close EncounterJournal through the UIPanel close path"
        );
}
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LATEST_SET_FIXTURE: &str = r#"
A_Admin.SetTransmogSetCatalog({{
    setID = 9101, name = "Copper regalia", collected = false, validForCharacter = true,
    slotSources = {{ slot = 1, sourceIDs = {8101, 8102} }},
}})
SetCollectionsJournalShown(true, COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)
assert(WardrobeCollectionFrame:IsVisible())
assert(not WardrobeCollectionFrame.SetsTab.FlashFrame:IsShown())
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
prefork_full_ui_case! {
fn wardrobe_set_flash_tracks_latest_collected_source(env: &WowLuaEnv) {
    env.exec(LATEST_SET_FIXTURE).unwrap();
    for source in [8101, 8102] {
        env.exec(&format!(r#"
            SetCollectionsJournalShown(false)
            A_Admin.AddTransmogAppearance({source}, 1, 12640)
            SetCollectionsJournalShown(true, COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)
            assert(WardrobeCollectionFrame.SetsTab.FlashFrame:IsShown())
            assert(C_TransmogSets.GetLatestSource() == {source})
            C_TransmogSets.ClearLatestSource()
            SetCollectionsJournalShown(false)
            SetCollectionsJournalShown(true, COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)
            assert(not WardrobeCollectionFrame.SetsTab.FlashFrame:IsShown())
        "#)).unwrap();
    }
    env.fire_event_with_args("TRANSMOG_COLLECTION_SOURCE_ADDED", &[rilua::Val::Num(8101.0)]).unwrap();
    env.exec(r#"
        SetCollectionsJournalShown(false)
        SetCollectionsJournalShown(true, COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)
        assert(WardrobeCollectionFrame.SetsTab.FlashFrame:IsShown())
        assert(C_TransmogSets.GetLatestSource() == 8101)
    "#).unwrap();
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_wardrobe_set_flash_tracks_latest_collected_source() {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(&env);
    wardrobe_set_flash_tracks_latest_collected_source::run(&env);
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn mount_journal_login_shows_rows_and_search_filters_them(env: &WowLuaEnv) {
    env.exec(r#"
        SetCollectionsJournalShown(true, COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
        assert(MountJournal:IsVisible())
        assert(MountJournal.ScrollBox:GetDataProvider():GetSize() == 9)
    "#).unwrap();
    for (search, count) in [("Brown Horse", 1), ("not-a-real-mount-name", 0), ("", 9)] {
        env.exec(&format!("C_MountJournal.SetSearch({search:?})")).unwrap();
        env.fire_event("MOUNT_JOURNAL_SEARCH_UPDATED").unwrap();
        let actual: i32 = env.eval("return MountJournal.ScrollBox:GetDataProvider():GetSize()").unwrap();
        assert_eq!(actual, count, "visible rows for {search:?}");
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_mount_journal_picks_up_two_displayed_mounts(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Collections"), "collections load")
        ToggleCollectionsJournal(1)
        assert(MountJournal:IsShown(), "mount journal visible")
        MountJournal_UpdateMountList()
        A_Admin.SetManualClock(100)
        local dest = ActionButton3
        assert(dest:IsVisible() and dest.action)
        for _, name in ipairs({'Brown Horse', 'Swift Palomino'}) do
            A_Admin.ClearActionBars()
            MountJournalSearchBox:SetText(name); A_Admin.AdvanceTime(.3)
            assert(C_MountJournal.GetNumDisplayedMounts() == 1)
            local mountID = C_MountJournal.GetDisplayedMountID(1)
            local row = assert(MountJournal.ScrollBox:FindFrameByPredicate(function(frame)
                return frame.index == 1
            end))
            row.DragButton:Click('LeftButton')
            local kind, id, listIndex = GetCursorInfo()
            assert(kind == 'mount' and id == mountID)
            assert(listIndex == 1, 'the index in the list that the search left')
            assert(select('#', GetCursorInfo()) == 3)
            dest:GetScript('OnReceiveDrag')(dest); A_Admin.AdvanceTime(.3)
            assert(GetCursorInfo() == nil and HasAction(dest.action))
            local actionKind, actionID = GetActionInfo(dest.action)
            assert(actionKind == 'summonmount' and actionID == mountID)
            assert(C_ActionBar.GetActionTexture(dest.action) and dest.icon:GetTexture())
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_dragonriding_tutorial_selects_eligible_collected_mount(env: &WowLuaEnv) {
    env.exec(DRAGONRIDING_TUTORIAL_MOUNTS).unwrap();
}
}

#[cfg(feature = "client-retail")]
const DRAGONRIDING_TUTORIAL_MOUNTS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_Tutorials'))
    A_Admin.ClearActionBars()
    C_MountJournal.SetSearch('')
    local ids, buttons = {}, {ActionButton1, ActionButton2}
    for i = 1, C_MountJournal.GetNumDisplayedMounts() do
        local id = C_MountJournal.GetDisplayedMountID(i)
        local _, _, _, _, _, _, _, _, _, _, collected = C_MountJournal.GetMountInfoByID(id)
        if collected then
            ids[#ids+1] = id
            C_MountJournal.Pickup(i)
            PlaceAction(buttons[#ids].action)
            if #ids == 2 then break end
        end
    end
    assert(#ids == 2 and ids[1] ~= ids[2])
    for i = 1, 2 do
        A_Admin.SetDragonridingMount(ids[1], i == 1)
        A_Admin.SetDragonridingMount(ids[2], i == 2)
        assert(Class_Dragonriding_RPE_Watcher:GetMountActionButton() == buttons[i])
    end
"#;

#[cfg(feature = "client-retail")]
const APPLY_BAG_MOUNT_EQUIPMENT: &str = r#"
    A_Admin.AddBagItem(0, 1, %ITEM%, 2)
    local location = ItemLocation:CreateFromBagAndSlot(0, 1)
    MountJournal_ApplyEquipmentFromContainerClick(MountJournal, location)
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_mount_equipment_slot_tracks_supplied_apply_outcomes(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPlayerLevel(60); ToggleCollectionsJournal(1); assert(MountJournal.SlotButton:IsVisible())").unwrap();
    for (item, succeeds) in [(168416, false), (168417, true)] {
        env.exec(&APPLY_BAG_MOUNT_EQUIPMENT.replace("%ITEM%", &item.to_string())).unwrap();
        env.exec("assert(not MountJournal.SlotButton:IsEnabled(), 'original slot must wait for the server reply'); assert(C_Container.GetContainerItemInfo(0, 1).stackCount == 2)").unwrap();
        env.exec(&format!("A_Admin.CompleteMountEquipment({succeeds})")).unwrap();
        let expected = if succeeds { item.to_string() } else { "nil".into() };
        let count = if succeeds { 1 } else { 2 };
        env.exec(&format!(r#"
            assert(MountJournal.SlotButton:IsEnabled())
            local displayed = MountJournal.currentItem
            assert((displayed and displayed:GetItemID()) == {expected})
            assert(C_Container.GetContainerItemInfo(0, 1).stackCount == {count})
        "#)).unwrap();
    }
}
}

#[cfg(feature = "client-wowforever")]
fn forever_original_consumer(case: &str, script: &str) {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(&env);
    crate::common::collection_rows::supply_toys(&env);
    env.exec(&format!("FOREVER_CASE = {case:?}")).unwrap();
    env.exec(script).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_mount_search() {
    forever_original_consumer(
        "mount_search",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_toy_search() {
    forever_original_consumer(
        "toy_search",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_mount_drag() {
    forever_original_consumer(
        "mount_drag",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_toy_drag() {
    forever_original_consumer(
        "toy_drag",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_pet_drag() {
    forever_original_consumer(
        "pet_drag",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_favorite() {
    forever_original_consumer(
        "favorite",
        include_str!("fixtures/forever/collection_actions.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_reputation_at_war() {
    forever_original_consumer(
        "reputation_at_war",
        include_str!("fixtures/forever/reputation_at_war.lua"),
    );
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_mount_button_tracks_summon_and_dismiss(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(1)
        A_Admin.AdvanceTime(.3)
        local j=MountJournal
        local row=assert(j.ScrollBox:FindFrameByPredicate(function(f,d)
            return d.mountID and select(5,C_MountJournal.GetMountInfoByID(d.mountID))
                and select(11,C_MountJournal.GetMountInfoByID(d.mountID))
        end))
        row:Click('LeftButton')
        function checkMountButton(active)
            A_Admin.AdvanceTime(.5)
            local id=j.selectedMountID
            assert(IsMounted()==active and select(4,C_MountJournal.GetMountInfoByID(id))==active)
            assert(j.MountButton:GetText()==(active and BINDING_NAME_DISMOUNT or MOUNT))
        end
        j.MountButton:Click()
        checkMountButton(false)
        assert(UnitCastingInfo('player')==C_MountJournal.GetMountInfoByID(j.selectedMountID))
        A_Admin.AdvanceTime(3)
    "#).unwrap();
    wow_ui_sim::lua_api::cast_completion::tick_casting(env);
    env.exec(r#"
        checkMountButton(true)
        MountJournal.MountButton:Click()
        checkMountButton(false)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_mount_favorite_star_tracks_two_values(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(1)
        A_Admin.AdvanceTime(.3)
        local j=MountJournal
        local row=assert(j.ScrollBox:FindFrameByPredicate(function(f,d)
            return d.mountID and select(11,C_MountJournal.GetMountInfoByID(d.mountID))
        end))
        local id=C_MountJournal.GetDisplayedMountID(row.index)
        for _,favorite in ipairs({true,false}) do
            row:Click('RightButton')
            A_Admin.AdvanceTime(.3)
            local menuText=favorite and BATTLE_PET_FAVORITE or BATTLE_PET_UNFAVORITE
            local f=EnumerateFrames()
            while f do
                if f:IsVisible() and f:IsObjectType('Button') then
                    local matches=f:GetText()==menuText
                    for _,region in ipairs({f:GetRegions()}) do
                        if region:IsObjectType('FontString') and region:GetText()==menuText then matches=true end
                    end
                    if matches then f:Click('LeftButton'); break end
                end
                f=EnumerateFrames(f)
            end
            assert(f, "favorite menu row found")
            A_Admin.AdvanceTime(.5)
            row=assert(j.ScrollBox:FindFrameByPredicate(function(f,d) return d.mountID==id end))
            assert(C_MountJournal.GetIsFavorite(row.index)==favorite)
            assert(select(7,C_MountJournal.GetDisplayedMountInfo(row.index))==favorite)
            assert(row.favorite:IsVisible()==favorite)
        end
    "#).unwrap();
}
}

/// The native lists of these clients have both names, though they have no journal window.
#[cfg(vanilla_client_api)]
#[test]
fn the_journal_calls_without_a_mount_or_a_pet_do_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_PetJournal.PetCanBeReleased("BattlePet-0-000000000000") == false)
        assert(select('#', C_MountJournal.Pickup(0)) == 0)
        assert(GetCursorInfo() == nil)
        "#,
    )
    .unwrap();
}
