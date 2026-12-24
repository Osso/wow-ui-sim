//! Integration tests for Load-on-Demand panel loading via ShowUIPanel.
//!
//! Tests that LoD addons load correctly and populate their UI state when
//! triggered through the panel system or explicit LoadAddOn calls.
//!
//! Player-Spells-specific keybind/debug tests live in
//! `test_showuipanel_lod_player_spells.rs`; the harness/fixture coverage
//! tests (ActionButtonUtil overrides, UIParentLoadAddOn seam, opt-in
//! CooldownBroadcaster) live in `test_showuipanel_lod_fixtures.rs`. All
//! three binaries share `tests/common/panel_fixtures.rs`.

use crate::common;

use common::panel_fixtures::{blizzard_ui_dir, setup_env};
use wow_ui_sim::c_api::c_damage_meter::*;
use wow_ui_sim::loader::load_addon;
#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn show_macro_frame_loads_and_populates_selector() {
    test_timeout! { assert_show_macro_frame_loads_and_populates_selector(); }
}

fn assert_show_macro_frame_loads_and_populates_selector() {
    let env = setup_env();
    if load_wrath_macro_fixture(&env) {
        return;
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    seed_macro_consumer_rows(&env);
    let (expected_name, expected_body) = expected_macro_selection();
    assert_macro_panel_selection(&env, expected_name, expected_body);
    assert_macro_panel_counts(&env);
}

fn load_wrath_macro_fixture(env: &wow_ui_sim::lua_api::WowLuaEnv) -> bool {
    if !cfg!(feature = "client-wrath") {
        return false;
    }
    env.exec(
        r#"
        assert(CreateMacro("Raid Beacon", 1, "/rw Stack on star") == 1)
        assert(CreateMacro("Ready", 2, "/readycheck") == 2)
        assert(CreateMacro("Crusader", 3, "/cast Crusader Aura", true) == 37)
        "#,
    )
    .expect("supplied account and character macros");
    env.exec(include_str!("fixtures/wrath_f03/macros.lua"))
        .expect("native macro lazy loader, selection and populated rows");
    true
}

fn expected_macro_selection() -> (&'static str, &'static str) {
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        ("MacroAlpha", "/say alpha")
    } else {
        ("Raid Beacon", "/rw Stack on star")
    }
}

fn assert_macro_panel_selection(
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    expected_name: &str,
    expected_body: &str,
) {
    let result: String = env
        .eval(&format!(
            r#"
        if not ShowMacroFrame then return "missing_show_macro_frame" end
        ShowMacroFrame()
        if not MacroFrame or not MacroFrame:IsShown() then return "macro_frame_not_shown" end
        if PanelTemplates_GetSelectedTab(MacroFrame) ~= 1 then
            return "selected_tab=" .. tostring(PanelTemplates_GetSelectedTab(MacroFrame))
        end
        if MacroFrame.MacroSelector.numMacros ~= 2 then
            return "selector_count=" .. tostring(MacroFrame.MacroSelector.numMacros)
        end
        if MacroFrameSelectedMacroName:GetText() ~= "{expected_name}" then
            return "selected_name=" .. tostring(MacroFrameSelectedMacroName:GetText())
        end
        if MacroFrameText:GetText() ~= "{expected_body}" then
            return "selected_body=" .. tostring(MacroFrameText:GetText())
        end
        return "ok"
        "#
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "ShowMacroFrame should load and populate the macro selector: {result}"
    );
}

fn assert_macro_panel_counts(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let result: String = env
        .eval(
            r#"
        if MacroFrame.SelectedMacroButton.Icon:GetTexture() ~= 134400 then
            return "selected_icon=" .. tostring(MacroFrame.SelectedMacroButton.Icon:GetTexture())
        end
        local accountCount, characterCount = GetNumMacros()
        if accountCount ~= 2 or characterCount ~= 1 then
            return "counts=" .. tostring(accountCount) .. "," .. tostring(characterCount)
        end
        return "ok"
    "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "ShowMacroFrame should load and populate the macro selector: {result}"
    );
}

fn seed_macro_consumer_rows(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.exec(
        r#"
        assert(CreateMacro("MacroAlpha", "134400", "/say alpha") == 1)
        assert(CreateMacro("MacroBeta", "132212", "/readycheck") == 2)
        assert(CreateMacro("CharacterGamma", "135890", "/cast Crusader Aura", true) == 121)
    "#,
    )
    .expect("supplied account and character macros");
}

#[test]
fn show_mail_frame_loads_and_populates_inbox_rows() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") || common::is_classic_ui_profile() {
            // Proves native MAIL_SHOW consumption, not the admin producer's event bridge.
            env.exec(r#"
                A_Admin.ClearInbox()
                A_Admin.AddMail("Thrall", "Unread Orders", "Meet me in Orgrimmar.")
                A_Admin.AddMail("Jaina", "Arcane Invoice", "The Kirin Tor still expects payment.")
            "#).expect("supplied inbox fixture");
            common::panel_fixtures::clear_recorded_lua_errors(&env);
            if cfg!(feature = "client-wrath") {
                env.fire_event("MAIL_SHOW").expect("dispatch native mail interaction event");
            } else {
                env.exec("A_Admin.OpenMailbox()").expect("open the mail interaction");
            }
            let errors = common::panel_fixtures::recorded_lua_errors(&env);
            assert!(errors.is_empty(), "native MAIL_SHOW errors: {errors:?}");
            env.exec(include_str!("fixtures/wrath_f03/mail.lua"))
                .expect("native mail event consumer populates inbox rows");
            return;
        }
        let result: String = env.eval(r#"
            A_Admin.ClearInbox()
            A_Admin.AddMail("Thrall", "Unread Orders", "Meet me in Orgrimmar.")
            A_Admin.AddMail("Jaina", "Arcane Invoice", "The Kirin Tor still expects payment.")

            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_MailFrame")
            if not loaded then
                return "load_failed:" .. tostring(reason)
            end
            if not MailFrame or not MailFrame_Show then
                return "mail_frame_missing"
            end

            MailFrame_Show()

            if not MailFrame:IsShown() then
                return "mail_frame_not_shown"
            end
            if not InboxFrame or not InboxFrame:IsShown() then
                return "inbox_frame_not_shown"
            end
            if C_Mail.GetNumItems() ~= 2 then
                return "c_mail_count=" .. tostring(C_Mail.GetNumItems())
            end

            local firstButton = MailItem1Button
            if not firstButton or not firstButton:IsShown() then
                return "mail_item_1_not_shown"
            end
            if firstButton.index ~= 1 then
                return "mail_item_1_index=" .. tostring(firstButton.index)
            end
            if MailItem1Sender:GetText() ~= "Thrall" then
                return "mail_item_1_sender=" .. tostring(MailItem1Sender:GetText())
            end
            if MailItem1Subject:GetText() ~= "Unread Orders" then
                return "mail_item_1_subject=" .. tostring(MailItem1Subject:GetText())
            end
            if not MailItem2Button or not MailItem2Button:IsShown() then
                return "mail_item_2_not_shown"
            end
            if MailItem2Sender:GetText() ~= "Jaina" then
                return "mail_item_2_sender=" .. tostring(MailItem2Sender:GetText())
            end

            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "ShowMailFrame should load the inbox panel and populate seeded inbox rows: {result}");
    }
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
#[test]
fn item_socketing_on_enter_preserves_existing_and_comparison_tooltips() {
    let env = setup_env();
    env.exec(LOAD_SOCKET_TOOLTIP_UI)
        .expect("existing socket fixture should install");

    let loaded: bool = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_ItemSocketingUI')")
        .expect("selected Retail socketing addon should load");
    assert!(
        loaded,
        "Retail loads the original on-demand socketing consumer"
    );

    env.exec(SEED_SOCKET_TOOLTIPS)
        .expect("original selected socket handler should show an existing gem");

    env.apply_post_load_workarounds();

    env.exec(ENTER_SOCKET_PRESERVES_TOOLTIPS)
        .expect("post-load workaround must preserve the original socket consumer behavior");
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
const LOAD_SOCKET_TOOLTIP_UI: &str = r#"
        debug.getregistry().__wow_C_ItemSocketInfo_state.numSockets = 1
        debug.getregistry().__wow_C_ItemSocketInfo_state.existingSockets = {
            [1] = { name = "Existing Hearthstone", itemID = 6948 },
        }
        debug.getregistry().__wow_C_ItemSocketInfo_state.newSockets = {}
        "#;

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
const SEED_SOCKET_TOOLTIPS: &str = r#"
        local socket = ItemSocketingFrame.SocketingContainer.Socket1
        assert(socket:GetID() == 1, "XML socket button carries its socket index")

        local function assert_existing_gem_tooltip()
            socket:GetScript("OnEnter")(socket)
            assert(GameTooltip:GetOwner() == socket, "main tooltip owner is the socket")
            assert(GameTooltip:IsOwned(socket), "main tooltip reports the socket owner")
            local line = GameTooltip:GetLeftLine(1)
            local text = line and line:GetText()
            assert(text == "Hearthstone", "expected existing gem tooltip, got " .. tostring(text))
            GameTooltip:Hide()
        end

        assert_existing_gem_tooltip()
        "#;

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
const ENTER_SOCKET_PRESERVES_TOOLTIPS: &str = r#"
        local socket = ItemSocketingFrame.SocketingContainer.Socket1
        local function assert_existing_gem_tooltip()
            socket:GetScript("OnEnter")(socket)
            assert(GameTooltip:GetOwner() == socket, "main tooltip owner is the socket")
            assert(GameTooltip:IsOwned(socket), "main tooltip reports the socket owner")
            local line = GameTooltip:GetLeftLine(1)
            local text = line and line:GetText()
            assert(text == "Hearthstone", "expected existing gem tooltip, got " .. tostring(text))
            GameTooltip:Hide()
        end

        assert_existing_gem_tooltip()

        debug.getregistry().__wow_C_ItemSocketInfo_state.newSockets = {
            [1] = { name = "Proposed Copper Bar", itemID = 2840 },
        }
        socket:GetScript("OnEnter")(socket)
        assert(GameTooltip:GetOwner() == socket, "main tooltip owner is the socket")
        assert(GameTooltip:IsOwned(socket), "main tooltip reports the socket owner")
        assert(GameTooltip:GetLeftLine(1):GetText() == "Copper Bar",
            "proposed gem uses the main tooltip")
        assert(ShoppingTooltip1:IsShown(), "existing gem comparison tooltip is shown")
        assert(ShoppingTooltip1:GetOwner() == GameTooltip,
            "comparison tooltip owner is the main tooltip")
        assert(ShoppingTooltip1:IsOwned(GameTooltip),
            "comparison tooltip reports the main tooltip owner")
        assert(ShoppingTooltip1:GetLeftLine(1):GetText() == "Hearthstone",
            "comparison tooltip shows the existing gem")
        "#;

// No file that Era and Anniversary load defines ItemSocketingFrame_LoadUI (Vanilla/UIParent.lua:810
// only calls it), and none of the 24442 rows of the Era ItemSparse table has a SocketType.
vanilla_absent_panel_fixture! {
#[test]
fn item_socketing_frame_loads_and_populates_socket_buttons() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(include_str!("fixtures/wrath_f03/socketing.lua"))
                .expect("native socket event consumer and seeded socket state");
            return;
        }
        let result: String = env.eval(ITEM_SOCKETING_PANEL_SEED).unwrap();
        assert_eq!(
            result, "ok",
            "ItemSocketingFrame should load and populate from seeded C_ItemSocketInfo state: {result}"
        );
    }
}
}

const ITEM_SOCKETING_PANEL_SEED: &str = r#"
            debug.getregistry().__wow_C_ItemSocketInfo_state.uiType = Enum.ItemSocketInfoUIType.ItemSocketingUI or 0
            debug.getregistry().__wow_C_ItemSocketInfo_state.isOpen = true
            debug.getregistry().__wow_C_ItemSocketInfo_state.numSockets = 2
            debug.getregistry().__wow_C_ItemSocketInfo_state.itemInfo = {
                name = "Socketed Helm",
                icon = 901,
                itemID = 6948,
                link = "item:6948",
                quality = 4,
                isRefundable = false,
                isBoundTradeable = true,
            }
            debug.getregistry().__wow_C_ItemSocketInfo_state.socketTypes = {
                [1] = "Red",
                [2] = "Blue",
            }
            debug.getregistry().__wow_C_ItemSocketInfo_state.existingSockets = {
                [1] = {
                    name = "Ruby",
                    icon = 111,
                    itemID = 6948,
                    gemMatchesSocket = true,
                    link = "item:6948",
                },
            }
            debug.getregistry().__wow_C_ItemSocketInfo_state.newSockets = {
                [2] = {
                    name = "Bound Sapphire",
                    icon = 222,
                    itemID = 6948,
                    gemMatchesSocket = false,
                    link = "item:6948",
                    isBound = true,
                },
            }
            debug.getregistry().__wow_C_ItemSocketInfo_state.hasBoundGemProposed = true

            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_ItemSocketingUI")
            if not loaded then
                return "load_failed:" .. tostring(reason)
            end

            if ItemSocketingFrame:GetScript("OnEvent") == nil then
                return "missing_on_event"
            end

            ItemSocketingFrame:GetScript("OnEvent")(ItemSocketingFrame, "SOCKET_INFO_UPDATE")

            if not ItemSocketingFrame:IsShown() then
                return "frame_not_shown"
            end
            if not ItemSocketingFrame.SocketingContainer.Socket1:IsShown() then
                return "socket1_hidden"
            end
            if not ItemSocketingFrame.SocketingContainer.Socket2:IsShown() then
                return "socket2_hidden"
            end
            if ItemSocketingFrame.SocketingContainer.Socket1.Icon:GetTexture() ~= 111 then
                return "socket1_icon=" .. tostring(ItemSocketingFrame.SocketingContainer.Socket1.Icon:GetTexture())
            end
            if ItemSocketingFrame.SocketingContainer.Socket2.Icon:GetTexture() ~= 222 then
                return "socket2_icon=" .. tostring(ItemSocketingFrame.SocketingContainer.Socket2.Icon:GetTexture())
            end
            if not ItemSocketingFrame.SocketingContainer.Socket1.Shine:IsShown() then
                return "socket1_shine_hidden"
            end
            if not ItemSocketingFrame.SocketingContainer.itemIsBoundTradeable then
                return "bound_tradeable_flag_missing"
            end
            if ItemSocketingFrame.SocketingContainer.ApplySocketsButton:IsEnabled() ~= true then
                return "apply_disabled"
            end

            local socket1 = ItemSocketingFrame.SocketingContainer.Socket1
            socket1:GetScript("OnEnter")(socket1)
            if not GameTooltip:IsShown() then
                return "tooltip_not_shown"
            end
            if not GameTooltip:IsOwned(socket1) then
                return "tooltip_not_owned"
            end
            if GameTooltip:NumLines() == 0 then
                return "tooltip_empty"
            end

            return "ok"
        "#;

#[cfg(feature = "optional-tests")]
#[test]
fn encounter_timeline_loads_and_populates_track_view_event_frames() {
    test_timeout! {
        let env = setup_env();
        let result: String = env.eval(r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_EncounterTimeline")
            if not loaded then
                return "load_failed:" .. tostring(reason)
            end
            if not EncounterTimeline or not EncounterTimeline.TrackView then
                return "encounter_timeline_missing"
            end

            -- VERIFIED locally: the event store starts empty
            -- (tests/p1207_remaining_timeline_color_event.rs); seed this test's event.
            C_EncounterTimeline.AddScriptEvent({
                spellID = 19750, iconFileID = 135907, duration = 10,
            })
            EncounterTimeline:UpdateSystemSettingViewType()
            EncounterTimeline:SetExplicitlyShown(true)
            EncounterTimeline.TrackView:ActivateView()
            EncounterTimeline:UpdateVisibility()

            if not EncounterTimeline:IsShown() then
                return "timeline_not_shown"
            end
            if not EncounterTimeline.TrackView:IsShown() then
                return "track_view_not_shown"
            end
            if EncounterTimeline.TrackView:GetTrackCount() < 3 then
                return "track_count=" .. tostring(EncounterTimeline.TrackView:GetTrackCount())
            end
            if EncounterTimeline.TrackView:GetActiveEventFrameCount() ~= 1 then
                return "active_frame_count=" .. tostring(EncounterTimeline.TrackView:GetActiveEventFrameCount())
            end

            local eventFrame = EncounterTimeline.TrackView:GetEventFrame(1)
            if not eventFrame then
                return "missing_event_frame"
            end
            if not eventFrame:IsShown() then
                return "event_frame_not_shown"
            end
            if not eventFrame.IconContainer or not eventFrame.IconContainer.IconTexture then
                return "missing_icon_container"
            end
            if not eventFrame.IconContainer.IconTexture:GetTexture() then
                return "missing_icon_texture"
            end

            local eventInfo = eventFrame:GetEventInfo()
            if not eventInfo or eventInfo.spellID ~= 19750 then
                return "event_info_spell_id=" .. tostring(eventInfo and eventInfo.spellID)
            end

            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "EncounterTimeline should load and populate a visible track event frame: {result}");
    }
}

// The Classic clients ship Blizzard_DamageMeter with AllowLoadGameType: standard.
retail_ptr_forever_toc_fixture! {
#[test]
fn damage_meter_loads_and_populates_primary_session_window() {
    test_timeout! {
        let env = setup_env();
        // Runtime defaults intentionally contain no synthetic combat records.
        env.state().borrow_mut().damage_meter = build_panel_damage_meter_input();
        let result: String = env.eval(r#"
            SetCVar("damageMeterEnabled", "1")

            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_DamageMeter")
            if not loaded then
                return "load_failed:" .. tostring(reason)
            end
            if not DamageMeter then
                return "damage_meter_missing"
            end

            DamageMeter:OnVariablesLoaded()
            DamageMeter:SetShown(true)

            local sessionWindow = DamageMeter:GetPrimarySessionWindow()
            if not sessionWindow then
                return "primary_window_missing"
            end

            sessionWindow:Refresh(ScrollBoxConstants.DiscardScrollPosition)
            sessionWindow:GetScrollBox():FullUpdate(ScrollBoxConstants.UpdateImmediately)

            if not DamageMeter:IsShown() then
                return "damage_meter_hidden"
            end
            if not sessionWindow:IsShown() then
                return "session_window_hidden"
            end
            if sessionWindow:GetEntryFrameCount() == 0 then
                return "entry_frame_count=0"
            end

            local entryData = sessionWindow:GetScrollBox():GetDataProvider():Find(1)
            if not entryData then
                return "missing_entry_data"
            end
            if entryData.name ~= "Player" then
                return "entry_name=" .. tostring(entryData.name)
            end
            if entryData.totalAmount ~= 52000 then
                return "entry_total=" .. tostring(entryData.totalAmount)
            end
            if entryData.amountPerSecond ~= 1300 then
                return "entry_per_second=" .. tostring(entryData.amountPerSecond)
            end
            if not entryData.isLocalPlayer then
                return "entry_not_local_player"
            end

            sessionWindow:ShowSourceWindow(entryData)
            local sourceWindow = sessionWindow:GetSourceWindow()
            if not sourceWindow:IsShown() then
                return "source_window_hidden"
            end
            if sourceWindow:GetEntryFrameCount() == 0 then
                return "source_entry_frame_count=0"
            end

            local spellData = sourceWindow:GetScrollBox():GetDataProvider():Find(1)
            if not spellData then
                return "missing_spell_data"
            end
            if spellData.spellID ~= 19750 then
                return "spell_id=" .. tostring(spellData.spellID)
            end
            if spellData.totalAmount ~= 52000 then
                return "spell_total=" .. tostring(spellData.totalAmount)
            end

            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "DamageMeter should load and populate the primary session and source windows: {result}");
    }
}
}

fn build_panel_damage_meter_input() -> DamageMeterInput {
    const SESSION_ID: i64 = 1;
    const DAMAGE_DONE: i32 = 0;
    const OVERALL: i32 = 0;
    const CURRENT: i32 = 1;
    let source = build_panel_damage_meter_source();
    let source_key = DamageMeterSourceKey {
        source_guid: source.source_guid.clone(),
        source_creature_id: source.source_creature_id,
    };
    DamageMeterInput {
        available: true,
        failure_reason: String::new(),
        available_sessions: vec![DamageMeterAvailableCombatSession {
            session_id: SESSION_ID,
            name: "Current".into(),
            duration_seconds: Some(40.0),
        }],
        session_ids_by_type: [(OVERALL, SESSION_ID), (CURRENT, SESSION_ID)].into(),
        sessions: [(
            (SESSION_ID, DAMAGE_DONE),
            build_panel_damage_meter_session(source),
        )]
        .into(),
        source_details: [(
            (SESSION_ID, DAMAGE_DONE, source_key),
            build_panel_damage_meter_details(),
        )]
        .into(),
    }
}

fn build_panel_damage_meter_source() -> DamageMeterCombatSource {
    DamageMeterCombatSource {
        source_guid: Some("Player-1-00000001".into()),
        source_creature_id: None,
        name: "Player".into(),
        class_filename: "PALADIN".into(),
        spec_icon_id: 0,
        total_amount: 52000.0,
        amount_per_second: 1300.0,
        is_local_player: true,
        death_recap_id: 0,
        death_time_seconds: 0.0,
        classification: "normal".into(),
        source_display_type: 0,
        faction_group: Some("Alliance".into()),
    }
}

fn build_panel_damage_meter_session(source: DamageMeterCombatSource) -> DamageMeterCombatSession {
    DamageMeterCombatSession {
        combat_sources: vec![source],
        max_amount: 52000.0,
        total_amount: 52000.0,
        duration_seconds: Some(40.0),
    }
}

fn build_panel_damage_meter_details() -> DamageMeterCombatSessionSource {
    DamageMeterCombatSessionSource {
        combat_spells: vec![DamageMeterCombatSpell {
            spell_id: 19750,
            total_amount: 52000.0,
            amount_per_second: 1300.0,
            creature_name: "Player".into(),
            overkill_amount: 0.0,
            is_avoidable: false,
            is_deadly: false,
            combat_spell_details: DamageMeterCombatSpellUnitDetails {
                unit_name: "Player".into(),
                unit_class_filename: "PALADIN".into(),
                classification: "normal".into(),
                is_pet: false,
                is_mob: false,
                amount: 52000.0,
                spec_icon_id: 0,
            },
        }],
        max_amount: 52000.0,
        total_amount: 52000.0,
    }
}

#[test]
fn audio_settings_register_seeded_output_device_dropdown_options() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ToggleDropDownMenu(1, nil, AudioOptionsSoundPanelHardwareDropDown)
                assert(DropDownList1.numButtons == 1, "one seeded output device")
                assert(DropDownList1Button1.value == 0, "zero-based output driver")
                assert(DropDownList1Button1:GetText() == "Silent Output Device")
            "#).expect("native audio dropdown enumerates the seeded output driver");
            return;
        }
        let result: String = env.eval(r#"
            if not Settings or not Settings.AUDIO_CATEGORY_ID then
                return "audio_category_missing"
            end

            local category = Settings.GetCategory(Settings.AUDIO_CATEGORY_ID)
            if not category then
                return "audio_category_lookup_failed"
            end

            local layout = SettingsPanel:GetLayout(category)
            if not layout then
                return "audio_layout_missing"
            end

            local outputInitializer = nil
            for _, initializer in ipairs(layout:GetInitializers()) do
                local setting = initializer.GetSetting and initializer:GetSetting()
                if setting and setting:GetVariable() == "Sound_OutputDriverIndex" then
                    outputInitializer = initializer
                    break
                end
            end

            if not outputInitializer then
                return "output_initializer_missing"
            end

            local optionsFunc = outputInitializer:GetOptions()
            if type(optionsFunc) ~= "function" then
                return "options_func_type=" .. tostring(type(optionsFunc))
            end

            local options = optionsFunc()
            if #options ~= 1 then
                return "option_count=" .. tostring(#options)
            end
            if options[1].value ~= 0 then
                return "option_value=" .. tostring(options[1].value)
            end
            if options[1].label ~= "Silent Output Device" then
                return "option_label=" .. tostring(options[1].label)
            end

            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "Audio settings should register a seeded output-device dropdown option: {result}");
    }
}

#[test]
fn settings_open_to_interface_category_opens_settings_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                InterfaceOptionsFrame_OpenToCategory(InterfaceOptionsControlsPanel)
                assert(InterfaceOptionsFrame:IsShown())
                assert(InterfaceOptionsControlsPanel:IsShown(), "selected native controls category")
            "#).expect("native interface options category opener");
            return;
        }
        let result: String = env.eval(r#"
            if not Settings or not Settings.OpenToCategory then
                return "missing_settings_open_to_category"
            end
            local categoryID = Settings.INTERFACE_CATEGORY_ID
            if not categoryID then
                return "missing_interface_category_id"
            end
            Settings.OpenToCategory(categoryID)
            if not SettingsPanel or not SettingsPanel:IsShown() then
                return "settings_panel_not_shown"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "Settings.OpenToCategory(Settings.INTERFACE_CATEGORY_ID) should open SettingsPanel on the interface category: {result}"
        );
    }
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
const PROFESSIONS_SPECIALIZATION_TREE_LUA: &str = r#"
    if not ProfessionsFrame or not ProfessionsFrame.SpecPage or not Professions then
        return "professions_spec_page_missing"
    end

    local professionInfo = Professions.GetProfessionInfo()
    if not professionInfo or professionInfo.professionID ~= 164 then
        return "profession_info=" .. tostring(professionInfo and professionInfo.professionID)
    end

    ProfessionsFrame.SpecPage:Refresh(professionInfo)

    local selectedTab = ProfessionsFrame.SpecPage.selectedTab
    if not selectedTab then
        return "selected_spec_tab_missing"
    end
    if not selectedTab.tabInfo or not selectedTab.tabInfo.rootNodeID then
        return "selected_tab_root_missing"
    end

    local rootNodeID = selectedTab.tabInfo.rootNodeID
    if ProfessionsFrame.SpecPage:GetTalentTreeID() ~= selectedTab.traitTreeID then
        return "talent_tree_id=" .. tostring(ProfessionsFrame.SpecPage:GetTalentTreeID())
    end
    if not ProfessionsFrame.SpecPage:IsTreeDirty() then
        return "tree_not_marked_dirty"
    end

    ProfessionsFrame.SpecPage:LoadTalentTreeInternal()
    local buttonsParent = ProfessionsFrame.SpecPage.ButtonsParent
    if not buttonsParent then
        return "talent_buttons_parent_missing"
    end
    local nodes = {}
    for _, button in ipairs({ buttonsParent:GetChildren() }) do
        local nodeID = button:GetNodeID()
        if nodeID then
            nodes[nodeID] = true
        end
    end
    for _, nodeID in ipairs({ rootNodeID, 2001, 2002, 3001 }) do
        if not nodes[nodeID] then
            return "missing_talent_node=" .. tostring(nodeID)
        end
    end

    return "ok"
"#;

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn seed_professions_specialization_paths(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::profession_spec_inputs::{
        ProfessionSpecSkillLine, ProfessionSpecTabInfo,
    };
    let mut sim = env.state().borrow_mut();
    // The original fixture's config and tree are now supplied model inputs.
    sim.profession_spec_inputs
        .skill_lines
        .push(ProfessionSpecSkillLine {
            skill_line_id: 164,
            config_id: 1,
            spec_tab_ids: vec![101],
            ..Default::default()
        });
    sim.profession_spec_inputs.tab_infos.insert(
        101,
        ProfessionSpecTabInfo {
            root_node_id: 1001,
            name: "Armorsmithing".into(),
            ..Default::default()
        },
    );
    sim.profession_spec_inputs.trait_config_ids.insert(1);
    sim.profession_spec_inputs
        .path_group_ids
        .extend([(1001, 10), (2001, 20)]);
    sim.profession_spec_inputs
        .group_node_ids
        .extend([(10, vec![2001, 2002]), (20, vec![3001])]);
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn load_professions_specialization_addons(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    for (name, toc) in [
        ("Blizzard_FrameXMLUtil", "Blizzard_FrameXMLUtil.toc"),
        (
            "Blizzard_ProfessionsTemplates",
            "Blizzard_ProfessionsTemplates.toc",
        ),
        ("Blizzard_SpellSearch", "Blizzard_SpellSearch.toc"),
        ("Blizzard_SharedTalentUI", "Blizzard_SharedTalentUI.toc"),
        ("Blizzard_Professions", "Blizzard_Professions.toc"),
    ] {
        let toc_path = ui.join(name).join(toc);
        if let Err(error) = load_addon(&env.loader_env(), &toc_path) {
            panic!("failed to load {name}: {error}");
        }
    }
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn assert_professions_specialization_tree_populated(env: &WowLuaEnv) {
    let result: String = env.eval(PROFESSIONS_SPECIALIZATION_TREE_LUA).unwrap();
    assert_eq!(
        result, "ok",
        "ProfessionsFrame should show a populated specialization tab: {result}"
    );
}

#[cfg(all(
    feature = "optional-tests",
    feature = "client-retail",
    feature = "retail-12-1-5"
))]
#[test]
fn professions_frame_loads_and_populates_specialization_tab() {
    test_timeout! {
        let env = setup_env();
        seed_professions_specialization_paths(&env);
        load_professions_specialization_addons(&env);
        assert_professions_specialization_tree_populated(&env);
    }
}

// No Classic cache has Blizzard_Professions or Blizzard_ProfessionsTemplates.
retail_ptr_forever_toc_fixture! {
#[cfg(not(feature = "client-wowforever"))]
const PROFESSIONS_FRAME_PAGES_LUA: &str = r#"
    if not ProfessionsFrame then return "professions_frame_missing" end
    if not ProfessionsFrame.CraftingPage then return "crafting_page_missing" end
    if not ProfessionsFrame.SpecPage then return "spec_page_missing" end
    if not ProfessionsFrame.OrdersPage then return "orders_page_missing" end
    if not ProfessionsFrame.CraftingPage.LinkButton then return "link_button_missing" end
    if not ProfessionsFrame.Pages or #ProfessionsFrame.Pages ~= 3 then
        return "pages=" .. tostring(ProfessionsFrame.Pages and #ProfessionsFrame.Pages or nil)
    end
    return "ok"
"#;

/// Forever's Camelot frame declares only CraftingPage and BookPage in `Pages`
/// (Blizzard_Professions/Camelot/Blizzard_ProfessionsFrame.xml:68,79); the TOC
/// excludes the Mainline frame XML that adds SpecPage and OrdersPage.
#[cfg(feature = "client-wowforever")]
const PROFESSIONS_FRAME_PAGES_LUA: &str = r#"
    if not ProfessionsFrame then return "professions_frame_missing" end
    if not ProfessionsFrame.CraftingPage then return "crafting_page_missing" end
    if not ProfessionsFrame.BookPage then return "book_page_missing" end
    if ProfessionsFrame.SpecPage or ProfessionsFrame.OrdersPage then return "mainline_page_present" end
    if not ProfessionsFrame.CraftingPage.LinkButton then return "link_button_missing" end
    if not ProfessionsFrame.Pages or #ProfessionsFrame.Pages ~= 2
        or ProfessionsFrame.Pages[1] ~= ProfessionsFrame.CraftingPage
        or ProfessionsFrame.Pages[2] ~= ProfessionsFrame.BookPage then
        return "pages=" .. tostring(ProfessionsFrame.Pages and #ProfessionsFrame.Pages or nil)
    end
    return "ok"
"#;

#[test]
fn professions_frame_xml_pages_are_parent_keyed() {
    test_timeout! {
        let env = setup_env();
        let ui = blizzard_ui_dir();
        for (name, toc) in [
            ("Blizzard_FrameXMLUtil", "Blizzard_FrameXMLUtil.toc"),
            ("Blizzard_ProfessionsTemplates", "Blizzard_ProfessionsTemplates.toc"),
            ("Blizzard_SharedTalentUI", "Blizzard_SharedTalentUI.toc"),
            ("Blizzard_Professions", "Blizzard_Professions.toc"),
        ] {
            let toc_path = ui.join(name).join(toc);
            if let Err(error) = load_addon(&env.loader_env(), &toc_path) {
                panic!("failed to load {name}: {error}");
            }
        }

        let result: String = env.eval(PROFESSIONS_FRAME_PAGES_LUA).unwrap();

        assert_eq!(
            result,
            "ok",
            "ProfessionsFrame XML page children should be available through parentKey: {result}"
        );
    }
}
}

post_wrath_ui_fixture! {
vanilla_absent_panel_fixture! {
#[test]
fn loss_of_control_frame_shows_seeded_overlay_on_added_event() {
    test_timeout! {
        let env = setup_env();
        env.exec(include_str!("fixtures/loss_of_control.lua")).unwrap();
        let loss_of_control_enabled: bool = env
            .eval(
                "assert(Constants.LossOfControlConsts.LOSS_OF_CONTROL_ACTIVE_INDEX == 1); \
                 RegisterCVar('lossOfControl', '0'); return SetCVar('lossOfControl', '1')",
            )
            .expect("failed to register and enable loss-of-control events");
        assert!(
            loss_of_control_enabled,
            "lossOfControl CVar should accept the enabled value"
        );
        let _ = env.fire_event_with_args(
            "LOSS_OF_CONTROL_ADDED",
            &[
                env.lua_string("player"),
                rilua::Val::Num(1.0),
            ],
        );

        let result: String = env.eval(r#"
            if not LossOfControlFrame then
                return "missing_frame"
            end
            if not LossOfControlFrame:IsShown() then
                return "frame_hidden"
            end
            if LossOfControlFrame.AbilityName:GetText() ~= "Kidney Shot" then
                return "text=" .. tostring(LossOfControlFrame.AbilityName:GetText())
            end
            if LossOfControlFrame.Icon:GetTexture() ~= 132298 then
                return "icon=" .. tostring(LossOfControlFrame.Icon:GetTexture())
            end
            if not LossOfControlFrame.TimeLeft:IsShown() then
                return "time_hidden"
            end
            return "ok"
        "#).unwrap();

        assert_eq!(
            result, "ok",
            "LossOfControlFrame should show the seeded loss-of-control overlay: {result}"
        );
    }
}
}
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn inbox_expiry_displays_singular_and_plural_days() {
    let env = setup_env();
    env.exec(
        r#"
        A_Admin.ClearInbox()
        A_Admin.AddMail("Thrall", "Due tomorrow", "", 0, nil, 1)
        A_Admin.AddMail("Jaina", "Due later", "", 0, nil, 30)
        assert(C_AddOns.LoadAddOn("Blizzard_MailFrame"))
        A_Admin.OpenMailbox()
    "#,
    )
    .unwrap();
    env.exec("assert(MailItem1ExpireTime:IsVisible() and MailItem2ExpireTime:IsVisible())")
        .unwrap();
    let sim = env.state().borrow();
    for (index, expected) in [(1, "1 Day"), (2, "30 Days")] {
        let id = sim
            .widgets
            .get_id_by_name(&format!("MailItem{index}ExpireTimeText"))
            .unwrap();
        let text = sim
            .widgets
            .get(id)
            .unwrap()
            .text_stripped
            .as_deref()
            .unwrap();
        assert_eq!(text.trim(), expected);
    }
}
