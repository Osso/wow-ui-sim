#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn load_source(env: &WowLuaEnv, relative: &str) {
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join(relative);
    env.exec(&std::fs::read_to_string(path).unwrap()).unwrap();
}

/// Clean room answer 393, b. INFERRED: the simulated server refuses a bow for slot 16.
#[test]
fn a_bow_goes_only_in_the_ranged_slot() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local SWORD, BOW = 25, 2504
        local function worn(slot) return GetInventoryItemID("player", slot) end
        A_Admin.ClearBags()
        for slot = 1, 19 do A_Admin.UnequipItem(slot) end
        A_Admin.EquipItem(16, SWORD)
        A_Admin.AddBagItem(0, 1, BOW)

        C_Container.PickupContainerItem(0, 1)
        assert(C_PaperDollInfo.CursorCanGoInSlot(18), "ranged slot")
        assert(not C_PaperDollInfo.CursorCanGoInSlot(16), "main hand")
        assert(not C_PaperDollInfo.CursorCanGoInSlot(17), "off hand")
        ClearCursor()

        for _, slot in ipairs({ 0, 20 }) do
            local ok, message = pcall(C_Item.EquipItemByName, BOW, slot)
            assert(not ok and message:find("Invalid inventory dstSlot", 1, true), tostring(message))
        end
        C_Item.EquipItemByName(BOW, 16)
        assert(worn(16) == SWORD and worn(18) == nil, "slot 16 refuses the bow")
        assert(C_Container.GetContainerItemID(0, 1) == BOW, "the bow stays in the bag")

        C_Item.EquipItemByName(BOW)
        assert(worn(18) == BOW and worn(16) == SWORD, "the bow leaves the main hand as it is")
        assert(C_Container.GetContainerItemID(0, 1) == nil, "the bow left the bag")
        "#,
    )
    .unwrap();
}

#[test]
fn forever_paper_doll_initializes_real_equipment_buttons() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
    load_source(&env, "Blizzard_FrameXML/Camelot/EquipmentFlyout.lua");
    load_source(&env, "Blizzard_ItemButton/Shared/ItemButtonTemplate.lua");
    load_source(&env, "Blizzard_ItemButton/Mainline/ItemButtonTemplate.lua");
    load_source(&env, "Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua");
    env.exec(
        r#"
        CharacterFrame = CreateFrame("Frame")
        CharacterFrame.LeftPaneHost = CreateFrame("Frame", nil, CharacterFrame)
        for _, case in ipairs({
            {"HeadSlot", 1, 136516},
            {"MainHandSlot", 16, 136518},
            {"AmmoSlot", 0, 136510},
        }) do
            local button = CreateFrame("Button", "Character" .. case[1])
            button.icon = button:CreateTexture()
            PaperDollItemSlotButton_OnLoad(button)
            assert(button:GetID() == case[2], case[1] .. " ID")
            assert(button.icon:GetTexture() == case[3], case[1] .. " icon")
            assert(button.backgroundTextureName == case[3])
            assert(button.checkRelic == false)
            assert(type(button.GetItemLocationCallback) == "function")
        end
        "#,
    )
    .unwrap();
}

#[test]
fn forever_ammo_slot_setup_follows_rule_177() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
    env.exec("A_Admin.SetGameRule('EnableAmmoSystem', nil)")
        .unwrap();
    load_source(&env, "Blizzard_FrameXML/Camelot/EquipmentFlyout.lua");
    load_source(&env, "Blizzard_ItemButton/Shared/ItemButtonTemplate.lua");
    load_source(&env, "Blizzard_ItemButton/Mainline/ItemButtonTemplate.lua");
    load_source(&env, "Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua");
    env.exec(
        r#"
        CharacterFrame = CreateFrame("Frame")
        CharacterFrame.LeftPaneHost = CreateFrame("Frame", nil, CharacterFrame)
        local button = CreateFrame("Button", "CharacterAmmoSlot")
        button.icon = button:CreateTexture()
        PaperDollItemSlotButton_OnLoad(button)
        assert(not button:IsShown(), "without rule 177 the slot is hidden")
        "#,
    )
    .unwrap();
    env.exec("A_Admin.SetGameRule('EnableAmmoSystem', true)")
        .unwrap();
    env.exec(
        r#"
        CharacterAmmoSlot:Show()
        PaperDollItemSlotButton_OnLoad(CharacterAmmoSlot)
        assert(CharacterAmmoSlot:IsShown(), "rule 177 keeps the slot")
        assert(CharacterAmmoSlot:GetID() == 0)
        assert(CharacterAmmoSlot.icon:GetTexture() == 136510)
        assert(select('#', C_PaperDollInfo.AmmoNeeded()) == 1)
        assert(type(C_PaperDollInfo.AmmoNeeded()) == "boolean")
        "#,
    )
    .unwrap();
}

const SLOT_ZERO: &str = r#"
    local function results(...) return select('#', ...), ... end
    local function slot0(count, id, texture)
        local n, value = results(GetInventoryItemCount('player', 0))
        assert(n == 1 and value == count, 'count ' .. tostring(value))
        n, value = results(GetInventoryItemID('player', 0))
        assert(n == 1 and value == id, 'id ' .. tostring(value))
        n, value = results(GetInventoryItemTexture('player', 0))
        assert(n == 1 and value == texture, 'texture ' .. tostring(value))
        assert((C_TooltipInfo.GetInventoryItem('player', 0) ~= nil) == (texture ~= nil), 'tooltip')
    end
    local ARROW = 2512
    local icon = C_Item.GetItemIconByID(ARROW)
    assert(icon, 'the arrow has an icon')

    assert(C_PaperDollInfo.AmmoNeeded() == true)
    A_Admin.ClearBags()
    slot0(1, 0, nil)
    A_Admin.AddBagItem(0, 1, ARROW, 200)
    A_Admin.AddBagItem(0, 2, ARROW, 57)
    slot0(1, 0, nil)
    A_Admin.EquipItem(0, ARROW)
    slot0(257, ARROW, icon)
    assert(C_Item.GetItemCount(ARROW) == 257, 'ammo is not a worn item')
    assert(GetInventoryItemTexture('target', 0) == nil)
    assert(C_TooltipInfo.GetInventoryItem('player', 0).lines[1].leftText == C_Item.GetItemInfo(ARROW))
    A_Admin.ClearBags()
    slot0(0, ARROW, nil)
    A_Admin.UnequipItem(0)
    slot0(1, 0, nil)

    A_Admin.EquipItem(0, ARROW)
    A_Admin.AddBagItem(0, 1, ARROW, 200)
    A_Admin.SetGameRule('EnableAmmoSystem', nil)
    assert(C_PaperDollInfo.AmmoNeeded() == false)
    for _, query in ipairs({GetInventoryItemID, GetInventoryItemCount, GetInventoryItemTexture}) do
        assert(results(query('player', 0)) == 0, 'without the rule slot 0 gives no values')
    end
    assert(C_TooltipInfo.GetInventoryItem('player', 0) == nil)
"#;

#[test]
fn forever_slot_zero_reads_the_ammo_of_the_player_with_rule_177() {
    WowLuaEnv::new().unwrap().exec(SLOT_ZERO).unwrap();
}

const AMMO_CLICKS: &str = r#"
    local ARROW, SWORD = 2512, 19019
    local function results(...) return select('#', ...), ... end
    local function ammo(id) assert(GetInventoryItemID('player', 0) == id, 'ammo ' .. tostring(GetInventoryItemID('player', 0))) end
    local function stack()
        local info = C_Container.GetContainerItemInfo(0, 1)
        return info.stackCount == 200 and not info.isLocked
    end
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, ARROW, 200)
    A_Admin.AddBagItem(0, 2, SWORD, 1)

    assert(results(GetInventoryItemLink('player', 0)) == 0)
    local count, quality = results(GetInventoryItemQuality('player', 0))
    assert(count == 1 and quality == nil, 'no ammo has no quality')
    C_Container.UseContainerItem(0, 1)
    ammo(ARROW)
    assert(stack(), 'the stack stays in its bag')
    assert(GetInventoryItemQuality('player', 0) == C_Item.GetItemQualityByID(ARROW))
    assert(results(GetInventoryItemLink('player', 0)) == 0)
    local number, start, duration, enable, last = results(GetInventoryItemCooldown('player', 0))
    assert(number == 4 and start == 0 and duration == 0 and enable == 0 and last == false)
    assert(results(UseInventoryItem(0)) == 0)
    ammo(ARROW)

    PickupInventoryItem(0)
    ammo(0)
    assert(stack() and not CursorHasItem(), 'the cursor holds no stack')
    assert(C_PaperDollInfo.CursorCanGoInSlot(0), 'the picked up ammo fits')
    PickupInventoryItem(0)
    ammo(ARROW)
    assert(not C_PaperDollInfo.CursorCanGoInSlot(0), 'the cursor is empty')

    A_Admin.UnequipItem(0)
    PickupInventoryItem(0)
    assert(not C_PaperDollInfo.CursorCanGoInSlot(0), 'an empty slot gives nothing')
    for _, drop in ipairs({PickupInventoryItem, EquipCursorItem}) do
        C_Container.PickupContainerItem(0, 1)
        assert(C_PaperDollInfo.CursorCanGoInSlot(0))
        drop(0)
        ammo(ARROW)
        assert(stack() and not CursorHasItem(), 'the cursor gives the stack back')
        A_Admin.UnequipItem(0)
    end
    C_Container.PickupContainerItem(0, 2)
    assert(not C_PaperDollInfo.CursorCanGoInSlot(0), 'a sword is no ammo')
    PickupInventoryItem(0)
    ammo(0)
    ClearCursor()

    A_Admin.SetGameRule('EnableAmmoSystem', nil)
    for _, query in ipairs({GetInventoryItemLink, GetInventoryItemQuality, GetInventoryItemCooldown}) do
        assert(results(query('player', 0)) == 0, 'without the rule slot 0 gives no values')
    end
    C_Container.UseContainerItem(0, 1)
    A_Admin.SetGameRule('EnableAmmoSystem', true)
    ammo(0)
"#;

#[test]
fn forever_clicks_select_and_pick_up_the_ammo_without_its_stack() {
    WowLuaEnv::new().unwrap().exec(AMMO_CLICKS).unwrap();
}

#[test]
fn the_character_window_shows_the_ammo_slot_only_to_classes_that_use_ammo() {
    use crate::common::panel_fixtures::recorded_lua_errors;

    // Warrior, Paladin, Hunter, Rogue.
    for (class, ammo_shown) in [(1, true), (2, false), (3, true), (4, true)] {
        let env = crate::common::forever_game_env();
        env.exec(&format!(
            r#"
            A_Admin.SetPlayerClass({class})
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, 2512, 200)
            ToggleCharacter('PaperDollFrame')
            assert(PaperDollFrame:IsVisible())
            assert(CharacterAmmoSlot:IsVisible() == {ammo_shown}, 'ammo slot')
            if {ammo_shown} then
                assert(CharacterAmmoSlot.icon:GetTexture() == CharacterAmmoSlot.backgroundTextureName)
                A_Admin.EquipItem(0, 2512)
                assert(CharacterAmmoSlot.icon:GetTexture() == C_Item.GetItemIconByID(2512))
                assert(CharacterAmmoSlot.Count:GetText() == '200')
            end
            "#
        ))
        .unwrap_or_else(|error| panic!("class {class}: {error}"));
        assert_eq!(
            recorded_lua_errors(&env),
            Vec::<String>::new(),
            "class {class}"
        );
    }
}

#[test]
fn forever_inventory_namespace_reuses_existing_slot_contract() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local named = C_PaperDollInfo.GetInventorySlotInfo
        local numeric = C_PaperDollInfo.GetInventorySlotInfoForInvSlot
        for _, name in ipairs({"HeadSlot", "MainHandSlot", "AmmoSlot"}) do
            local expectedId, expectedTexture, expectedRelic = GetInventorySlotInfo(name)
            local id, texture, relic = named(name)
            assert(id == expectedId and texture == expectedTexture and relic == expectedRelic)
            assert(select("#", named(name)) == 3)
            local invSlot, icon, checkRelic, slotName = numeric(id)
            assert(invSlot == id and icon == texture and checkRelic == relic)
            assert(slotName:lower() == name:lower())
            assert(select("#", numeric(id)) == 4)
        end
        assert(named("UnknownSlot") == nil)
        assert(numeric(99999) == nil)
        "##,
    )
    .unwrap();
}

#[test]
fn original_empty_equipment_hover_displays_distinct_slot_names() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(EMPTY_EQUIPMENT_HOVER).unwrap();
}

const EMPTY_EQUIPMENT_HOVER: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.AdvanceTime(.3)
    A_Admin.UnequipItem(1)
    A_Admin.UnequipItem(2)
    A_Admin.EquipItem(16, 19168)
    ToggleCharacter('PaperDollFrame')
    A_Admin.AdvanceTime(.3)
    for _, case in ipairs({{CharacterHeadSlot, HEADSLOT, 1}, {CharacterNeckSlot, NECKSLOT, 2}}) do
        local button, label, id = unpack(case)
        assert(button:IsVisible() and button:GetID() == id, 'slot not visible: '..label)
        assert(GetInventoryItemID('player', id) == nil, 'equipment slot is not empty: '..label)
        GameTooltip:Hide()
        GameTooltip:ClearLines()
        button:GetScript('OnEnter')(button)
        A_Admin.AdvanceTime(.3)
        assert(GameTooltip:IsVisible(), 'tooltip not visible: '..label)
        assert(GameTooltip:NumLines() == 1, 'wrong empty slot line count: '..label)
        assert(GameTooltip:GetLeftLine(1):GetText() == label, 'wrong empty slot tooltip: '..label)
        assert(GameTooltipTextLeft1:GetText() == label)
        assert(C_TooltipInfo.GetInventoryItem('player', id) == nil, 'empty slot has item data')
    end
    GameTooltip:Hide()
    CharacterMainHandSlot:GetScript('OnEnter')(CharacterMainHandSlot)
    A_Admin.AdvanceTime(.3)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines() > 1)
    assert(GameTooltip:GetLeftLine(1):GetText() == C_Item.GetItemInfo(19168))
"#;

fn start_forever_raid_name_error_capture(env: &WowLuaEnv) {
    crate::common::load_game_startup_inventory(env);
    crate::common::install_error_collector(env, "__raid_name_errors");
    wow_ui_sim::startup::fire_startup_events(env);
    crate::common::drain_string_table(env, "__raid_name_errors");
}

#[test]
fn forever_character_panel_uses_supplied_title_and_equipment_textures() {
    let env = WowLuaEnv::new().unwrap();
    start_forever_raid_name_error_capture(&env);
    env.exec(
        r#"
        A_Admin.EquipItem(1, 12640)
        A_Admin.EquipItem(16, 19019)
        ToggleCharacter("PaperDollFrame", true)
        assert(CharacterFrame:IsShown() and PaperDollFrame:IsShown())
        A_Admin.SetPlayerName("R88gc Lane Character")
        assert(CharacterFrame.TitleContainer.TitleText:GetText() == UnitPVPName("player"))
        assert(UnitPVPName("player") == "R88gc Lane Character")
        A_Admin.SetPlayerName("Second Lane Character")
        assert(CharacterFrame.TitleContainer.TitleText:GetText() == UnitPVPName("player"))
        assert(UnitPVPName("player") == "Second Lane Character")
        local head = GetInventoryItemTexture("player", CharacterHeadSlot:GetID())
        local mainHand = GetInventoryItemTexture("player", CharacterMainHandSlot:GetID())
        assert(head ~= nil and mainHand ~= nil and head ~= mainHand)
        assert(CharacterHeadSlot.icon:GetTexture() == head)
        assert(CharacterMainHandSlot.icon:GetTexture() == mainHand)
        "#,
    )
    .unwrap();
    assert!(
        crate::common::drain_string_table(&env, "__raid_name_errors").is_empty(),
        "name updates must not add Lua errors after roster startup"
    );
}

#[test]
fn forever_original_bag_buttons_keep_distinct_inventory_identities() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(BAG_BUTTON_HOVERS).unwrap();
}

const BAG_BUTTON_HOVERS: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    for _, case in ipairs({{1,CharacterBag0Slot,804},{2,CharacterBag1Slot,4500}}) do
        local bag,button,item = unpack(case)
        local id = C_Container.ContainerIDToInventoryID(bag)
        assert(button:GetID()==id, 'bag button and bag model disagree')
        assert(id~=20 and id~=21 and id~=22, 'bag aliases profession equipment')
        A_Admin.EquipItem(id,item)
        GameTooltip:Hide(); A_Admin.SetMouseOverFrame(button); button:GetScript('OnEnter')(button)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText():find(C_Item.GetItemInfo(item),1,true))
        assert(GetInventoryItemID('player',id)==item)
    end
"#;
