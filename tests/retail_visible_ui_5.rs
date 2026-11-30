#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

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
fn transmog_custom_set_button_reads_scene_290_preview(env: &WowLuaEnv) {
    env.exec("A_Admin.AddTransmogAppearance(99123, 1, 221125)").unwrap();
    env.state().borrow_mut().transmog_collectable_sources.insert(99123, true);
    env.exec(TRANSMOG_PREVIEW).unwrap();
}
}

const TRANSMOG_PREVIEW: &str = r#"
    A_Admin.SetTransmogAvailability(true)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Transmogrifier)
    assert(TransmogFrame:IsVisible())
    local actor = assert(TransmogFrame.CharacterPreview.ModelScene:GetPlayerActor(), 'scene 290 player actor')
    local wardrobe = TransmogFrame.WardrobeCollection
    wardrobe:SetTab(wardrobe.customSetsTabID)
    local pane = wardrobe.TabContent.CustomSetsFrame
    assert(pane:IsVisible())
    actor:UndressSlot(INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(not pane.NewCustomSetButton:IsEnabled())
    actor:SetItemTransmogInfo(ItemUtil.CreateItemTransmogInfo(99123,0,0), INVSLOT_HEAD)
    pane:RefreshNewCustomSetButton()
    assert(pane.NewCustomSetButton:IsEnabled())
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
