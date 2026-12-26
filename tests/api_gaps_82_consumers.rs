#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_binding(env: &WowLuaEnv, binding: &str) {
    let state = env.state();
    let before = state.borrow().lua_error_records.len();
    env.exec(&format!("RunBinding('{binding}', 'down')"))
        .unwrap();
    let sim = state.borrow();
    assert_eq!(
        sim.lua_error_records.len(),
        before,
        "{:?}",
        &sim.lua_error_records[before..]
    );
}

prefork_full_ui_case! {
fn self_highlight_binding_announces_both_states(env: &WowLuaEnv) {
    for expected in ["SELF_HIGHLIGHT_ON", "SELF_HIGHLIGHT_OFF"] {
        env.exec("UIErrorsFrame:Clear()").unwrap();
        run_binding(env, "TOGGLESELFHIGHLIGHT");
        let text: String = env.eval(&format!("return {expected}")).unwrap();
        assert_eq!(crate::common::message_texts(env, "UIErrorsFrame"), [text]);
    }
}
}

prefork_full_ui_case! {
fn window_binding_switches_both_display_modes(env: &WowLuaEnv) {
    let state = env.state();
    let mut first_request = None;
    for start in ["0", "1"] {
        assert!(state.borrow().cvars.set("gxMaximize", start));
        state.borrow_mut().pending_window_mode = None;
        run_binding(env, "TOGGLEWINDOWED");
        let sim = state.borrow();
        let request = sim.pending_window_mode.expect("binding requests a window mode");
        assert_ne!(first_request, Some(request));
        first_request = Some(request);
        assert_eq!(sim.cvars.get_bool("gxMaximize"), start == "0");
    }
}
}

prefork_full_ui_case! {
fn taxi_benchmark_slash_sets_and_clears_mode(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
        local benchmark = assert(SlashCmdList.BENCHMARK)
        benchmark('1')
        assert(GetTaxiBenchmarkMode())
        benchmark('0')
        assert(not GetTaxiBenchmarkMode())
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn url_confirmation_routes_two_map_contexts(env: &WowLuaEnv) {
    let urls = [(12, "https://example.invalid/one"), (13, "https://example.invalid/two")];
    for (map, url) in urls {
        let state = env.state();
        state.borrow_mut().indexed_urls.insert((41, Some(map)), url.to_owned());
        env.exec(&format!("StaticPopupDialogs.CONFIRM_LAUNCH_URL.OnAccept(nil, {{index=41, mapID={map}}})")).unwrap();
        assert_eq!(state.borrow().last_launched_url.as_deref(), Some(url));
    }
}
}

prefork_full_ui_case! {
fn ghost_button_routes_two_supplied_destinations(env: &WowLuaEnv) {
    let state = env.state();
    state.borrow_mut().player.can_port_graveyard = true;
    state.borrow_mut().death_release.is_ghost = true;
    for destination in [(0.23, 0.45), (0.78, 0.32)] {
        state.borrow_mut().death_release.port_map_destination = Some(destination);
        env.exec("SetGhostFrameShown(true); GhostFrame:GetScript('OnClick')(GhostFrame)").unwrap();
        assert_eq!(state.borrow().player_map_position, destination);
    }
}
}

prefork_full_ui_case! {
fn pvp_report_form_submits_two_selected_names(env: &WowLuaEnv) {
    env.exec(r#"
        if not C_AddOns.IsAddOnLoaded('Blizzard_ReportFrame') then
            assert(C_AddOns.LoadAddOn('Blizzard_ReportFrame'))
        end
        for _, name in ipairs({'Liora-TestRealm', 'Maren-TestRealm'}) do
            ReportFrame.reportInfo = ReportInfo:CreateReportInfoFromType(Enum.ReportType.PvP)
            ReportFrame.playerName = name
            ReportFrame:SendReport()
        end
    "#).unwrap();
    assert_eq!(env.state().borrow().afk_report_requests, ["Liora-TestRealm", "Maren-TestRealm"]);
}
}

const SOFT_TARGET: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_NamePlates'))
    local f = CreateFrame('Frame')
    Gap82Icon = f:CreateTexture()
    Gap82ExpectedIcon = f:CreateTexture()
    Gap82Plate = { GetUnit = function() return 'target' end,
        UnitFrame = { SoftTargetFrame = { Icon = Gap82Icon } } }
    assert(UnitIsUnit('target', 'softinteract'), 'soft interaction selected the target')
"#;

prefork_full_ui_case! {
fn soft_interact_nameplate_projects_two_cursor_textures(env: &WowLuaEnv) {
    env.exec("A_Admin.SetTarget('Gatherer', 60, 1, false)").unwrap();
    let state = env.state();
    let guid = state.borrow().current_target.as_ref().unwrap().guid.clone();
    state.borrow_mut().unit_guid_overrides.insert("softinteract".into(), guid.clone());
    env.exec(SOFT_TARGET).unwrap();
    for art in [r"Interface\Cursor\Interact", r"Interface\Cursor\UnableLootAll"] {
        state.borrow_mut().unit_cursor_art.insert(guid.clone(), art.to_owned());
        env.exec(&format!(r#"
            Gap82ExpectedIcon:SetTexture([[{art}]])
            assert(Gap82ExpectedIcon:GetTexture())
            NamePlateDriverMixin:UpdateSoftTargetIconInternal(Gap82Plate, 20, false, false, true)
            assert(Gap82Icon:IsShown() and Gap82Icon:GetTexture() == Gap82ExpectedIcon:GetTexture())
        "#)).unwrap();
    }
}
}

prefork_full_ui_case! {
fn remote_party_observation_controls_request_invite_menu(env: &WowLuaEnv) {
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitPopup')); A_Admin.SetTarget('Liora', 60, 1, false)").unwrap();
    let category: i32 = env.eval("return LE_PARTY_CATEGORY_HOME").unwrap();
    let guid: String = env.eval("return UnitGUID('target')").unwrap();
    let state = env.state();
    state.borrow_mut().party_group_active = false;
    env.exec("assert(not IsInGroup() and UnitIsHumanPlayer('target') and UnitCanCooperate('player', 'target'))").unwrap();
    for in_group in [false, true] {
        let members = in_group.then(|| guid.clone()).into_iter().collect();
        state.borrow_mut().party_category_guids.insert(category, members);
        let visible: bool = env.eval("return not not UnitPopupRequestInviteButtonMixin:CanShow({unit='target'})").unwrap();
        assert_eq!(visible, in_group);
    }
}
}

prefork_full_ui_case! {
fn group_query_keeps_categories_flags_and_identity_distinct(env: &WowLuaEnv) {
    env.exec("A_Admin.SetTarget('Liora', 60, 1, false)").unwrap();
    let instance: i32 = env.eval("return LE_PARTY_CATEGORY_INSTANCE").unwrap();
    let guid: String = env.eval("return UnitGUID('target')").unwrap();
    let state = env.state();
    seed_group_identity_without_object(&mut state.borrow_mut(), instance, &guid);
    env.exec("assert(not UnitExists('focus')); assert(UnitInAnyGroup('focus') and UnitInAnyGroup('focus', LE_PARTY_CATEGORY_INSTANCE)); assert(not UnitInAnyGroup('focus', LE_PARTY_CATEGORY_HOME))").unwrap();
    let mut sim = state.borrow_mut();
    sim.party_category_guids.clear();
    sim.party_category_unit_flags.insert(instance, [guid].into_iter().collect());
    drop(sim);
    env.exec("assert(UnitInAnyGroup('target') and UnitInAnyGroup('target', LE_PARTY_CATEGORY_INSTANCE)); assert(not UnitInAnyGroup('focus', LE_PARTY_CATEGORY_INSTANCE)); assert(not UnitInAnyGroup('target', LE_PARTY_CATEGORY_HOME))").unwrap();
}
}

fn seed_group_identity_without_object(
    sim: &mut wow_ui_sim::lua_api::SimState,
    instance: i32,
    guid: &str,
) {
    sim.party_group_active = false;
    sim.current_focus = None;
    sim.unit_guid_overrides.insert("focus".into(), guid.into());
    sim.party_category_guids
        .insert(instance, [guid.into()].into_iter().collect());
}

const CRAFTER_ORDER: &str = r#"
    if not C_AddOns.IsAddOnLoaded('Blizzard_Professions') then
        assert(C_AddOns.LoadAddOn('Blizzard_Professions'))
    end
    local page = Mixin(CreateFrame('Frame'), ProfessionsCraftingOrderPageMixin)
    page.orderType = Enum.CraftingOrderType.Public
    local browse = CreateFrame('Frame', nil, page)
    page.BrowseFrame = browse
    browse.BackButton = CreateFrame('Button', nil, browse)
    browse.OrderList = {LoadingSpinner = CreateFrame('Frame', nil, browse),
        ResultsText = browse:CreateFontString(nil, 'ARTWORK', 'GameFontNormal'),
        ScrollBox = CreateFrame('Frame', nil, browse)}
    local view = Mixin(CreateFrame('Frame', nil, page), ProfessionsCrafterOrderViewMixin)
    page.OrderView = view
    for _, row in ipairs({{'Player-1-00000092', false}, {'Player-1-00000091', true}}) do
        view:Show()
        browse:Hide()
        view.order = {customerGuid = row[1], orderState = Enum.CraftingOrderState.Created}
        view:OnEvent('IGNORELIST_UPDATE')
        assert(view:IsShown() ~= row[2] and browse:IsShown() == row[2])
    end
"#;

prefork_full_ui_case! {
fn crafter_order_closes_only_for_ignored_customer_guid(env: &WowLuaEnv) {
    env.state().borrow_mut().social_ignored_guids.insert("Player-1-00000091".into());
    env.exec(CRAFTER_ORDER).unwrap();
}
}

const GRAPHICS_DROPDOWN: &str = r#"
    local function findCategory(list)
        for _, row in ipairs(list) do
            if row:GetName() == GRAPHICS_LABEL then return row end
            local found = row.subcategories and findCategory(row.subcategories)
            if found then return found end
        end
    end
    local function findControls(frame)
        if frame.BaseQualityControls then return frame.BaseQualityControls end
        for _, child in ipairs({frame:GetChildren()}) do
            local found = findControls(child)
            if found then return found end
        end
    end
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(assert(findCategory(SettingsPanel:GetAllCategories())), true)
    local controls = assert(findControls(SettingsPanel), 'original base quality controls')
    local dropdown = controls.ShadowQuality.Control.Dropdown
    function Gap82ShadowOptions()
        dropdown:GenerateMenu()
        local supported = {}
        for _, row in dropdown:GetMenuDescription():EnumerateElementDescriptions() do
            local option = row:GetData()
            if option then supported[option.value] = not option.disabled end
        end
        assert(supported[0] ~= nil and supported[1] ~= nil, 'Low and Fair shadow choices')
        return supported[0], supported[1]
    end
"#;

prefork_full_ui_case! {
fn shadow_quality_menu_marks_the_unsupplied_level(env: &WowLuaEnv) {
    env.exec(GRAPHICS_DROPDOWN).unwrap();
    let state = env.state();
    for supported in [0, 1] {
        let mut sim = state.borrow_mut();
        let codes = &mut sim.video_capability_bytes.graphics.quality_option_codes;
        // Fixture codes. The Retail Graphics.lua reason table maps 2 to VRN_UNSUPPORTED;
        // 0 has no text.
        codes.insert(("graphicsshadowquality".into(), supported), 0);
        codes.insert(("graphicsshadowquality".into(), 1 - supported), 2);
        drop(sim);
        let enabled: (bool, bool) = env.eval("return Gap82ShadowOptions()").unwrap();
        assert_eq!(enabled, (supported == 0, supported == 1));
        env.exec("assert(select('#', IsGraphicsSettingValueSupported('graphicsShadowQuality', 0, false)) == 1); assert(type(IsGraphicsSettingValueSupported('graphicsShadowQuality', 0, false)) == 'number')").unwrap();
    }
}
}
