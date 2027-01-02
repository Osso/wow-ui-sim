#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn shipped_forever_character_shows_westfall_quests_and_classic_equipment() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    crate::common::load_game_startup_inventory(&env);
    wow_ui_sim::startup::fire_startup_events(&env);
    env.exec(SCENARIO_PANELS).unwrap();
}

#[test]
fn shipped_forever_character_has_a_capped_defense_skill() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    let skill: (i32, i32) = env.eval("return UnitDefenseSkill('player')").unwrap();
    assert_eq!(skill, (100, 0), "level 20");
}

#[test]
fn shipped_forever_character_has_factions_and_bank_tabs() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local names = {}
        for index = 1, C_Reputation.GetNumFactions() do
            names[index] = C_Reputation.GetFactionDataByIndex(index).name
        end
        assert(names[1] == 'Alliance' and names[5] == 'Stormwind', table.concat(names, ','))
        assert(C_Reputation.GetFactionDataByID(72).currentStanding == 5450)
        local bank = Enum.BankType.Character
        assert(C_Bank.CanUseBank(bank))
        assert(#C_Bank.FetchPurchasedBankTabData(bank) == 2)
        assert(C_Container.GetContainerItemID(6, 2) == 2589)
        "#,
    )
    .unwrap();
}

const SCENARIO_PANELS: &str = r#"
    ToggleWorldMap()
    assert(WorldMapFrame:IsVisible())
    assert(not WorldMapFrame.BorderFrame.Tutorial:IsShown(), 'rule 70: no map help button')
    assert(WorldMapFrame:GetMapID() == 1436, 'shipped map must be Westfall')
    assert(C_Map.GetBestMapForUnit('player') == 1436)
    for _, map in ipairs({1415,1436}) do
        WorldMapFrame:SetMapID(map)
        assert(WorldMapFrame:GetMapID() == map and C_Map.MapHasArt(map), 'map/parent art projection')
    end
    assert(GetRealZoneText() == 'Westfall')
    assert(UnitLevel('player') == 20)
    local displayed = {}
    for title in QuestScrollFrame.titleFramePool:EnumerateActive() do
        if title:IsShown() then displayed[title.questID] = title.Text:GetText() end
    end
    assert(displayed[12] and displayed[12]:find("The People's Militia", 1, true))
    assert(displayed[9] and displayed[9]:find('The Killing Fields', 1, true))
    assert(not displayed[80000] and not displayed[80001])
    HideUIPanel(WorldMapFrame)
    ToggleCharacter('PaperDollFrame', true)
    assert(CharacterFrame:IsVisible())
    assert(GetInventoryItemID('player', CharacterChestSlot:GetID()) == 2866)
    assert(GetInventoryItemID('player', CharacterLegsSlot:GetID()) == 2865)
    assert(CharacterChestSlot.icon:GetTexture() and CharacterLegsSlot.icon:GetTexture())
"#;

#[test]
fn original_map_area_label_displays_two_explored_areas() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    wow_ui_sim::startup::fire_startup_events(&env);
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_SharedMapDataProviders'))
        assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXMLUtil'))
        local label = CreateFrame('Frame', nil, UIParent, 'AreaLabelFrameTemplate')
        local x, y
        local pointer = {
            IsCanvasMouseFocus = function() return true end,
            GetMapID = function() return 1436 end,
            GetNormalizedCursorPosition = function() return x, y end,
        }
        label.dataProvider = { GetMap = function() return pointer end }
        x, y = 382.5/1002, 350/668
        label:OnUpdate()
        assert(label.Name:GetText() == 'Alexston Farmstead', tostring(label.Name:GetText()))
        x, y = 635/1002, 485/668
        label:OnUpdate()
        assert(label.Name:GetText() == 'The Dust Plains', tostring(label.Name:GetText()))
    "#,
    )
    .unwrap();
}

fn original_transmog_env() -> WowLuaEnv {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_Transmog"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_Transmog"));
    env
}

#[test]
fn original_outfit_card_reads_distinct_applied_and_viewed_outfits() {
    let env = original_transmog_env();
    env.exec(ORIGINAL_OUTFIT_CARD_READS_DISTINCT_APPLIED_AND_VIEWED_OUTFITS)
        .unwrap();
}

const ORIGINAL_OUTFIT_CARD_READS_DISTINCT_APPLIED_AND_VIEWED_OUTFITS: &str = r#"
        local api = C_TransmogOutfitInfo
        api.AddNewOutfit('First look', 135771)
        api.AddNewOutfit('Second look', 132489)
        local first = api.GetOutfitInfoByName('First look')
        local second = api.GetOutfitInfoByName('Second look')
        local card = CreateFrame('Frame', nil, UIParent, 'TransmogOutfitEntryTemplate')
        local function check(applied, viewed)
            api.ChangeDisplayedOutfit(applied.outfitID, Enum.TransmogSituationTrigger.Manual, false, false)
            api.ChangeViewedOutfit(viewed.outfitID)
            card:Init(applied)
            assert(card.OutfitIcon.OverlayActive:IsShown(), 'applied icon must show')
            assert(not card.OutfitButton.Selected:IsShown(), 'applied is not viewed')
            card:Init(viewed)
            assert(not card.OutfitIcon.OverlayActive:IsShown(), 'viewed is not applied')
            assert(card.OutfitButton.Selected:IsShown(), 'viewed selection must show')
        end
        check(first, second)
        check(second, first)
        api.ChangeToOutfit(first.playerFacingOutfitIndex, false)
        card:Init(first)
        assert(card.OutfitIcon.OverlayActive:IsShown() and card.OutfitButton.Selected:IsShown())
        api.ClearOutfit()
        card:Init(first)
        assert(not card.OutfitIcon.OverlayActive:IsShown() and card.OutfitButton.Selected:IsShown())
    "#;

#[test]
fn original_sheathe_dropdown_reads_distinct_appearance_choices() {
    let env = original_transmog_env();
    env.exec(ORIGINAL_SHEATHE_DROPDOWN_READS_DISTINCT_APPEARANCE_CHOICES)
        .unwrap();
}

const ORIGINAL_SHEATHE_DROPDOWN_READS_DISTINCT_APPEARANCE_CHOICES: &str = r#"
        local api = C_TransmogOutfitInfo
        local category = Enum.TransmogOutfitSlotOptionSheatheCategory
        local location = CreateFromMixins(TransmogLocationMixin)
        location:Set({slot = Enum.TransmogOutfitSlot.WeaponMainHand, slotID = GetInventorySlotInfo('MAINHANDSLOT'), transmogType = Enum.TransmogType.Appearance, isSecondary = false})
        local option = Enum.TransmogOutfitSlotOption.TwoHandedWeapon
        local items = CreateFromMixins(TransmogWardrobeItemsMixin)
        items.wardrobeCollection = {GetSelectedSlotCallback = function()
            return {transmogLocation = location, currentOptionInfo = {type = option}}
        end}
        items.WeaponSheatheDropdown = CreateFrame('Frame', nil, UIParent)
        local choices = {}
        items.WeaponSheatheDropdown.SetupMenu = function(_, setup)
            choices = {}
            setup(nil, {SetTag = function() end, CreateRadio = function(_, name, selected, select, id)
                choices[id] = {name = name, selected = selected, select = select}
            end})
        end
        local function stage(id)
            api.SetPendingTransmog(location:GetSlot(), location:GetType(), option, id, Enum.TransmogOutfitDisplayType.Assigned)
            items:RefreshWeaponSheatheDropdown()
        end
        stage(190001)
        assert(not items.WeaponSheatheDropdown:IsShown(), 'unsupplied catalog must hide dropdown')
        for _, entry in ipairs({{190001, category.Back, 'Back'}, {190002, category.Side, 'Side'}}) do
            A_Admin.SetTransmogSheatheCategories(entry[1], ('[{"sheatheCategory":0,"categoryName":"Default"},{"sheatheCategory":%d,"categoryName":"%s"}]'):format(entry[2], entry[3]))
            stage(entry[1])
            assert(items.WeaponSheatheDropdown:IsShown())
            assert(choices[entry[2]].name == entry[3])
            choices[entry[2]].select(entry[2])
            items:RefreshWeaponSheatheDropdown()
            assert(choices[entry[2]].selected(entry[2]), 'selection must survive refresh')
            assert(api.GetViewedOutfitSlotInfo(location:GetSlot(), location:GetType(), option).sheatheCategory == entry[2])
        end
    "#;

#[test]
fn original_custom_set_card_matches_primary_and_secondary_shoulders() {
    let env = original_transmog_env();
    env.exec(ORIGINAL_CUSTOM_SET_CARD_MATCHES_PRIMARY_AND_SECONDARY_SHOULDERS)
        .unwrap();
}

const ORIGINAL_CUSTOM_SET_CARD_MATCHES_PRIMARY_AND_SECONDARY_SHOULDERS: &str = r#"
        local api = C_TransmogOutfitInfo
        local slots = Enum.TransmogOutfitSlot
        local collection = CreateFromMixins(TransmogWardrobeCustomSetsMixin)
        local function item(primary, secondary)
            return {appearanceID = primary, secondaryAppearanceID = secondary, illusionID = 0}
        end
        local first = C_TransmogCollection.NewCustomSet('First shoulders', 135771, {item(0,0), item(0,0), item(190001,190002)})
        local second = C_TransmogCollection.NewCustomSet('Second shoulders', 135771, {item(0,0), item(0,0), item(190003,190004)})
        local card = CreateFrame('DressUpModel', nil, UIParent, 'TransmogCustomSetModelTemplate')
        card.elementData = {customSetID = first, collectionFrame = collection, isCollected = true}
        -- DressUpModel has no 3D rendering in the simulator. Capture its input
        -- separately, leaving the original UpdateSet and actual FX regions intact.
        local modelInputs = {}
        card.SetItemTransmogInfo = function(_, info, slotID) modelInputs[slotID] = info end
        local function stage(slot, id)
            api.SetPendingTransmog(slot, Enum.TransmogType.Appearance, Enum.TransmogOutfitSlotOption.None, id, Enum.TransmogOutfitDisplayType.Assigned)
        end
        local function check(primary, secondary, expected)
            stage(slots.ShoulderRight, primary)
            stage(slots.ShoulderLeft, secondary)
            assert(collection:GetFirstMatchingCustomSetID() == expected, 'original custom-set match')
            card:UpdateSet()
            assert(modelInputs[3].appearanceID == 190001 and modelInputs[3].secondaryAppearanceID == 190002)
            assert(card.TransmogStateTexture:IsShown() == (expected == first))
            assert(card.PendingFrame:IsShown() == (expected == first))
        end
        check(190001, 190002, first)
        check(190003, 190004, second)
        check(190001, 190004, nil)
    "#;

#[test]
fn original_illusion_selection_uses_hidden_visual_state() {
    let env = original_transmog_env();
    env.state()
        .borrow_mut()
        .hidden_spell_item_enchantments
        .insert(91);
    env.exec(r#"
        local location = CreateFromMixins(TransmogLocationMixin)
        location:Set({slot=Enum.TransmogOutfitSlot.WeaponMainHand, slotID=GetInventorySlotInfo('MAINHANDSLOT'), transmogType=Enum.TransmogType.Illusion, isSecondary=false})
        local option = Enum.TransmogOutfitSlotOption.TwoHandedWeapon
        local items = CreateFromMixins(TransmogWardrobeItemsMixin)
        items.transmogLocation = location
        items.itemCollectionEntries = {{visualID=101, sourceID=91}, {visualID=102, sourceID=92}}
        items.wardrobeCollection = {GetSelectedSlotCallback=function()
            return {transmogLocation=location,currentOptionInfo={type=option}}
        end}
        for _, row in ipairs({{101,91,Enum.TransmogOutfitDisplayType.Hidden},{102,92,Enum.TransmogOutfitDisplayType.Assigned}}) do
            items:SelectVisual(row[1])
            local info=C_TransmogOutfitInfo.GetViewedOutfitSlotInfo(location:GetSlot(),location:GetType(),option)
            assert(info.transmogID==row[2] and info.displayType==row[3])
        end
    "#).unwrap();
}
