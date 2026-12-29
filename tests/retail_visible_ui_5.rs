#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BarberShopCharacterData;

prefork_full_ui_case! {
fn barber_panel_remains_visible_with_game_ui_hidden(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.FireEvent('BARBER_SHOP_OPEN')
        assert(not UIParent:IsShown(), 'gameplay UI must be hidden')
        assert(BarberShopFrame:IsVisible(), 'barber controls must remain visible')
        assert(BarberShopFrame.CancelButton:IsVisible() and BarberShopFrame.AcceptButton:IsVisible())
        assert(GetAppropriateTopLevelParent() == BarberShopFrame)
        A_Admin.FireEvent('BARBER_SHOP_CLOSE')
        assert(UIParent:IsVisible() and not BarberShopFrame:IsShown())
        assert(GetAppropriateTopLevelParent() == UIParent)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn barber_shows_the_body_types_and_categories_of_the_player(env: &WowLuaEnv) {
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.exec(r#"
        A_Admin.FireEvent('BARBER_SHOP_OPEN')
        assert(BarberShopFrame.BodyTypes:IsVisible())
        assert(BarberShopFrame.sexButtonPool:GetNumActive() == 2, 'two body types')
        assert(#CharCustomizeFrame:GetCategories() > 0, 'categories')
        A_Admin.FireEvent('BARBER_SHOP_CLOSE')
    "#).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty(), "{:?}", env.state().borrow().lua_errors);
}
}

prefork_full_ui_case! {
fn barber_offers_the_choices_of_the_player(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.player.race_index = 0;
        sim.player.class_index = 1;
        sim.barber_shop.current_character = Some(BarberShopCharacterData {
            name: "Human".into(),
            file_name: "human".into(),
            alternate_form_race: None,
            create_screen_icon_atlas: "raceicon-human-male".into(),
            sex: 0,
        });
    }
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.exec(r#"
        A_Admin.FireEvent('BARBER_SHOP_OPEN')
        local function face()
            for _, category in ipairs(CharCustomizeFrame:GetCategories()) do
                for _, option in ipairs(category.options) do
                    if option.id == 10 then return option.choices[option.currentChoiceIndex].id end
                    assert(option.id ~= 463 or #option.choices == 19, 'no Death Knight eyes')
                end
            end
        end
        local worn = face()
        local other = worn == 20 and 21 or 20
        assert(not BarberShopFrame.AcceptButton:IsEnabled())
        BarberShopFrame:SetCustomizationChoice(10, other)
        assert(face() == other and BarberShopFrame.AcceptButton:IsEnabled())
        C_BarberShop.ResetCustomizationChoices()
        BarberShopFrame:UpdateCharCustomizationFrame()
        assert(face() == worn)
        A_Admin.FireEvent('BARBER_SHOP_CLOSE')
    "#).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty(), "{:?}", env.state().borrow().lua_errors);
}
}

prefork_full_ui_case! {
fn anima_window_opens_on_the_map_of_a_covenant(env: &WowLuaEnv) {
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.exec(r#"
        C_AnimaDiversion.OpenAnimaDiversionUI()
        assert(AnimaDiversionFrame:IsVisible())
        assert(AnimaDiversionFrame:GetMapID() == 1813)
        assert(AnimaDiversionFrame.covenantData.ID == 1)
        local layer = C_Map.GetMapArtLayers(1813)[1]
        local width, height = AnimaDiversionFrame:GetCanvas():GetSize()
        assert(width == layer.layerWidth and height == layer.layerHeight, width .. 'x' .. height)
        HideUIPanel(AnimaDiversionFrame)
    "#).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty(), "{:?}", env.state().borrow().lua_errors);
}
}

prefork_full_ui_case! {
fn transmog_custom_set_button_reads_scene_290_preview(env: &WowLuaEnv) {
    env.exec("A_Admin.AddTransmogAppearance(99123, 1, 221125)").unwrap();
    env.state().borrow_mut().transmog_collectable_sources.insert(99123, true);
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.exec(TRANSMOG_PREVIEW).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty(), "{:?}", env.state().borrow().lua_errors);
}
}

const TRANSMOG_PREVIEW: &str = r#"
    A_Admin.SetTransmogAvailability(true)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Transmogrifier)
    assert(TransmogFrame:IsVisible())
    local actor = assert(TransmogFrame.CharacterPreview.ModelScene:GetPlayerActor(), 'scene 290 player actor')
    local wardrobe = TransmogFrame.WardrobeCollection
    wardrobe:SetTab(assert(wardrobe.custmSetsTabID))
    local pane = wardrobe.TabContent.CustomSetsFrame
    assert(pane:IsVisible(), "selected custom sets pane")
    actor:UndressSlot(INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(not pane.NewCustomSetButton:IsEnabled(), "empty appearance list disables creation")
    actor:SetItemTransmogInfo(ItemUtil.CreateItemTransmogInfo(99123,0,0), INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(pane.NewCustomSetButton:IsEnabled(), "collectable appearance enables creation")
"#;

prefork_full_ui_case! {
fn dress_up_details_show_default_looks_without_errors(env: &WowLuaEnv) {
    env.exec(DRESS_UP_DETAILS).unwrap();
}
}

const DRESS_UP_DETAILS: &str = r#"
    local function state_of(source)
        local result
        local slot = {
            item = {GetItemName = function() return 'look' end},
            SetDetails = function(_, _, _, _, _, state) result = state or 'collected' end,
        }
        local info = C_TransmogCollection.GetAppearanceInfoBySource(source)
        DressUpCustomSetDetailsSlotMixin.SetItemInfo(slot, source, info, false)
        return result
    end
    local unknown = state_of(999999)
    local by_collected = {}
    for source = 1, 5 do
        local collected = C_TransmogCollection.GetSourceInfo(source).isCollected
        by_collected[collected] = state_of(source)
        assert(by_collected[collected] ~= unknown, 'default look in error state: ' .. source)
    end
    assert(by_collected[true] and by_collected[false])
    assert(by_collected[true] ~= by_collected[false])
"#;

const LOADOUT_MENU: &str = r#"
    function AuditNewLoadoutMenu()
        local dropdown = PlayerSpellsFrame.TalentsFrame.LoadSystem:GetDropdown()
        dropdown:OpenMenu()
        local root = dropdown:GetMenuDescription()
        for _, row in root:EnumerateElementDescriptions() do
            if MenuUtil.GetElementText(row) == TALENT_FRAME_DROP_DOWN_NEW_LOADOUT then
                local enabled = row:IsEnabled()
                dropdown:CloseMenu()
                return enabled
            end
        end
        error('new loadout menu entry missing')
    end
"#;

prefork_full_ui_case! {
fn talent_loadout_menu_respects_config_capacity(env: &WowLuaEnv) {
    env.exec("PlayerSpellsUtil.ToggleClassTalentFrame()").unwrap();
    env.exec(LOADOUT_MENU).unwrap();
    assert!(env.eval::<bool>("return AuditNewLoadoutMenu()").unwrap());
    let capacity: i32 = env.eval("return Constants.TraitConsts.MAX_COMBAT_TRAIT_CONFIGS").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let states = &mut sim.talents.config_states;
        while states.len() < capacity as usize {
            states.insert(1000 + states.len() as i32, Default::default());
        }
    }
    assert!(!env.eval::<bool>("return AuditNewLoadoutMenu()").unwrap());
}
}

prefork_full_ui_case! {
fn compact_raid_container_lays_out_converted_roster(env: &WowLuaEnv) {
    env.exec(r#"
        for _, members in ipairs({2, 4}) do
            A_Admin.SetPartySize(members)
            C_PartyInfo.ConvertToRaid()
            A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
            assert(GetNumGroupMembers() == members + 1)
            assert(CompactRaidFrameContainer:GetWidth() > 1)
            for i=1, GetNumGroupMembers() do
                local unit = 'raid'..i
                assert(UnitInRaid(unit) == i and UnitName(unit) == GetRaidRosterInfo(i))
            end
        end
    "#).unwrap();
}
}

const CLASS_SPELLBOOK: &str = r#"
    function AuditClassSpellbook(classID, expected, excluded)
        A_Admin.SetPlayerClass(classID)
        if not PlayerSpellsFrame or not PlayerSpellsFrame.SpellBookFrame:IsVisible() then
            PlayerSpellsUtil.ToggleSpellBookFrame()
        end
        local frame = PlayerSpellsFrame.SpellBookFrame.PagedSpellsFrame
        while frame.PagingControls.PrevPageButton:IsEnabled() do
            frame.PagingControls.PrevPageButton:Click()
        end
        local seen = {}
        repeat
            for _, item in frame:EnumerateFrames() do
                if item.spellBookItemInfo then seen[item.spellBookItemInfo.spellID] = true end
            end
            local nextPage = frame.PagingControls.NextPageButton
            if not nextPage:IsEnabled() then break end
            nextPage:Click()
        until false
        assert(seen[expected], 'missing selected-class spell '..expected)
        assert(not seen[excluded], 'other-class spell leaked '..excluded)
    end
"#;

prefork_full_ui_case! {
fn original_spellbook_uses_selected_class_catalogue(env: &WowLuaEnv) {
    env.exec(CLASS_SPELLBOOK).unwrap();
    env.exec("AuditClassSpellbook(2, 35395, 1953)").unwrap();
    env.exec("AuditClassSpellbook(8, 1953, 35395)").unwrap();
    env.exec(r#"
        assert(C_SpellBook.IsSpellKnown(1953) and not C_SpellBook.IsSpellKnown(35395))
        A_Admin.SetSpellLearnLevel(1953, UnitLevel('player') + 1)
        assert(not C_SpellBook.IsSpellKnown(1953))
        A_Admin.SetSpellLearnLevel(1953, nil)
        assert(C_SpellBook.IsSpellKnown(1953))
    "#).unwrap();
}
}
