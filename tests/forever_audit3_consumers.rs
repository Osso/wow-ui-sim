#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_reward_fill_uses_the_track_extent() {
    let env = full_panel_env();
    env.exec(LEGACY_FILL).unwrap();
}

#[test]
fn focus_frame_responds_to_admin_selection_and_clear() {
    with_blizzard_addon_startup_shape(&["Blizzard_UnitFrame"], &[], |env, _| {
        env.exec(FOCUS_SELECTION).unwrap();
    });
}

#[cfg(feature = "gui")]
#[test]
fn unanchored_professions_flyout_does_not_draw_its_sibling_anchored_regions() {
    let env = full_panel_env();
    env.exec("ToggleProfessionsBook(); assert(ProfessionsFrame:IsVisible())")
        .unwrap();
    let before_close = tooltip_quads_in_flyout_box(&env, 0.0, 0.0);
    env.exec("CloseProfessionsItemFlyout()").unwrap();
    assert_eq!(
        before_close,
        tooltip_quads_in_flyout_box(&env, 0.0, 0.0),
        "the unanchored original singleton must not draw a backdrop"
    );
    env.exec(
        "Rank14Flyout = CreateFrame('Frame', 'Rank14Flyout', nil, 'ProfessionsFlyoutTemplate')",
    )
    .unwrap();
    for x in [300.0, 620.0] {
        env.exec(&format!("Rank14Flyout:ClearAllPoints(); Rank14Flyout:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', {x}, -50)")).unwrap();
        assert!(
            tooltip_quads_in_flyout_box(&env, x, 50.0) > 0,
            "anchored flyout must draw"
        );
    }
}

#[cfg(feature = "gui")]
fn tooltip_quads_in_flyout_box(env: &wow_ui_sim::lua_api::WowLuaEnv, x: f32, y: f32) -> usize {
    use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let batch = build_quad_batch_for_registry(RegistryQuadBatchParams::new(
        &sim.widgets,
        (1600.0, 1200.0),
        &buckets,
    ));
    batch
        .texture_requests
        .iter()
        .filter(|request| {
            if !request.path.to_ascii_lowercase().contains("uiframetooltip") {
                return false;
            }
            let start = request.vertex_start as usize;
            let end = start + request.vertex_count as usize;
            batch.vertices[start..end].iter().all(|vertex| {
                let [vx, vy] = vertex.position;
                (x..=x + 200.0).contains(&vx) && (y..=y + 150.0).contains(&vy)
            })
        })
        .count()
}

fn full_panel_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

#[test]
fn bank_divider_uses_authored_atlas_scale_for_supplied_tab_counts() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.set_screen_size(1600.0, 1200.0);
        env.exec(BANK_DIVIDER).unwrap();
    });
}

const BANK_DIVIDER: &str = r#"
    local bank = Enum.BankType.Character
    A_Admin.SetBankViewableTypes({bank})
    A_Admin.SetPurchasedBankTabData(bank, {{ID=Enum.BagIndex.CharacterBankTab_1,
        name='Equipment',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(bank, '{"maximumTabs":3}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker)
    assert(BankFrame:IsVisible())
    local divider
    for _, region in ipairs({BankFrame:GetRegions()}) do
        if region:IsObjectType('Texture') and region:GetAtlas() == 'bank-divider' then divider = region end
    end
    assert(divider and divider:IsVisible(), 'the original bank divider is visible')
    local atlas = C_Texture.GetAtlasInfo('bank-divider')
    for _, maximumTabs in ipairs({3, 5}) do
        A_Admin.SetBankAccess(bank, ('{"maximumTabs":%d}'):format(maximumTabs))
        BankFrame:RefreshBagButtons()
        local controls = 0
        for button in BankFrame.itemButtonBagPool:EnumerateActive() do
            if button:IsVisible() then controls = controls + 1 end
        end
        assert(controls == maximumTabs - 1, 'original bank bag controls reflect the supplied tab count')
        local x, y, width, height = divider:GetScaledRect()
        local left, bottom, frameWidth, frameHeight = BankFrame:GetScaledRect()
        assert(math.abs(width - atlas.width * 0.48) < 1, ('divider width is %s'):format(width))
        assert(math.abs(height - atlas.height * 0.48) < 1)
        assert(x >= left and x + width <= left + frameWidth)
        assert(y >= bottom and y + height <= bottom + frameHeight)
    end
"#;

const FOCUS_SELECTION: &str = r#"
    local label = FocusFrame.TargetFrameContent.TargetFrameContentMain.Name
    assert(not UnitExists('focus') and not FocusFrame:IsShown())
    for _, input in ipairs({{'Jaina', 20, 8, false}, {'Hogger', 11, 1, true}}) do
        A_Admin.SetFocus(unpack(input))
        assert(UnitExists('focus') and UnitName('focus') == input[1])
        assert(FocusFrame:IsVisible(), 'positive focus selection must show the original frame')
        assert(label:IsVisible() and label:GetText() == input[1])
        A_Admin.ClearFocus()
        assert(not UnitExists('focus') and not FocusFrame:IsShown())
    end
"#;

#[test]
fn party_health_bars_follow_death_and_resurrection() {
    let env = full_panel_env();
    env.exec(
        r#"
        A_Admin.SetPartySize(4)
        for _, input in ipairs({{1, 300, 600}, {3, 100, 500}}) do
            local i, health, maximum = unpack(input)
            A_Admin.SetPartyMemberHealth(i, health, maximum)
            local member = PartyFrame:GetPartyMemberFrame(i)
            local bar = member.HealthBarContainer.HealthBar
            assert(member:IsVisible() and bar:GetValue() == health)
            A_Admin.KillPartyMember(i)
            assert(UnitIsDeadOrGhost('party'..i) and bar:GetValue() == 0)
            A_Admin.ResPartyMember(i)
            assert(not UnitIsDeadOrGhost('party'..i) and bar:GetValue() == maximum)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn party_power_atlas_tracks_changed_class() {
    let env = full_panel_env();
    env.exec(
        r#"
        A_Admin.SetPartySize(4)
        local member = PartyFrame:GetPartyMemberFrame(3)
        for _, input in ipairs({{8, 'Jaina', 'Mana'}, {3, 'Sylvanas', 'Focus'}}) do
            A_Admin.SetPartyMember(3, input[2], input[1], 20)
            assert(member:IsVisible())
            assert(member.ManaBar:GetStatusBarTexture():GetAtlas() ==
                'UI-HUD-UnitFrame-Party-PortraitOn-Bar-'..input[3])
        end
    "#,
    )
    .unwrap();
}

#[test]
fn original_macro_popup_creates_two_named_records() {
    let env = full_panel_env();
    env.exec(
        r#"
        ShowMacroFrame()
        for _, name in ipairs({'Audit Healing', 'Audit Travel'}) do
            MacroNewButton:Click()
            local popup = MacroPopupFrame
            assert(popup:IsVisible())
            popup.BorderBox.IconSelectorEditBox:SetText(name)
            popup.BorderBox.OkayButton:Click()
            assert(not popup:IsShown())
            local index = GetMacroIndexByName(name)
            assert(index > 0 and GetMacroInfo(index) == name)
            assert(MacroFrame:GetSelectedIndex() == index)
        end
    "#,
    )
    .unwrap();
}

const LEGACY_FILL: &str = r#"
    local faction = Constants.LegacyConsts.LEGACY_REWARD_TRACK_FACTION_ID
    for _, input in ipairs({{15, 12}, {25, 38}}) do
        A_Admin.SetMajorFactionRenown(faction, input[1], 90)
        ToggleLegacySystemUI()
        local bar = LegacySystemFrame.RewardTrackPage.LegacyRewardProgressBar
        assert(bar:IsVisible(), 'original reward bar must be visible')
        assert(bar:GetValue() == input[2], ('expected value %s, got %s'):format(input[2], bar:GetValue()))
        local minValue, maxValue = bar:GetMinMaxValues()
        assert(minValue == 0 and maxValue == 100, 'original 0-100 track range')
        local _, _, barWidth, barHeight = bar:GetRect()
        local _, _, textureWidth, textureHeight = bar:GetStatusBarTexture():GetRect()
        assert(barWidth == 850 and barHeight > 0, ('track geometry is %sx%s'):format(barWidth, barHeight))
        assert(textureWidth == barWidth and textureHeight == barHeight,
            ('fill source %sx%s is smaller than track %sx%s'):format(textureWidth, textureHeight, barWidth, barHeight))
        HideUIPanel(LegacySystemFrame)
    end
"#;
