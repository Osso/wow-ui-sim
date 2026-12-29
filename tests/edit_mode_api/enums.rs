use super::*;

#[test]
fn compact_raid_group_type_enum_matches_edit_mode_unit_frame_indices() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    // On the Classic clients only the stock Lua defines this global.
    #[cfg(classic_client_api)]
    {
        let path = wow_ui_sim::paths::default_blizzard_ui_addons_path()
            .expect("Blizzard UI cache")
            .join("Blizzard_SharedXMLGame/CompactUnitFramesConstants.lua");
        env.exec(&std::fs::read_to_string(&path).expect("read the stock constants"))
            .expect("run the stock constants");
    }

    let (party, raid, arena, edit_party, edit_raid, edit_arena): (i32, i32, i32, i32, i32, i32) =
        env.eval(
            r#"
            return CompactRaidGroupTypeEnum.Party,
                CompactRaidGroupTypeEnum.Raid,
                CompactRaidGroupTypeEnum.Arena,
                Enum.EditModeUnitFrameSystemIndices.Party,
                Enum.EditModeUnitFrameSystemIndices.Raid,
                Enum.EditModeUnitFrameSystemIndices.Arena
            "#,
        )
        .expect("read compact raid group type enum");

    assert_eq!(party, edit_party);
    assert_eq!(raid, edit_raid);
    assert_eq!(arena, edit_arena);
}

/// `EditModeManagerConstantsDocumentation.lua` is the same file on Mists, Era
/// and Anniversary: both enums end before the values that Retail added.
#[cfg(classic_client_api)]
#[test]
fn classic_edit_mode_setting_enums_end_before_the_retail_additions() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        local function check(name, last, count, absent)
            local enum, meta = Enum[name], Enum[name .. "Meta"]
            assert(enum[last] == count - 1, name .. "." .. last .. " is " .. tostring(enum[last]))
            assert(meta.MinValue == 0 and meta.MaxValue == count - 1 and meta.NumValues == count,
                name .. "Meta")
            for _, field in ipairs(absent) do
                assert(enum[field] == nil, name .. "." .. field .. " is not a Classic value")
            end
        end
        check("EditModeAccountSetting", "ShowTotemActionBar", 34, { "ShowRaidWarning", "ShowLossOfControl" })
        check("EditModeUnitFrameSetting", "BigDefensiveIconSize", 22, { "BuffIconSize", "DebuffIconSize" })
        "#,
    )
    .expect("Classic edit mode enums should match the Classic document");
}

retail_ptr_forever_toc_fixture! {
#[test]
fn unit_frame_edit_mode_setting_meta_includes_big_defensive_icon_size() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    // Current Retail publication includes BuffIconSize after BigDefensiveIconSize.
    let (big_defensive_icon_size, buff_icon_size, min_value, max_value, num_values): (
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local setting = Enum.EditModeUnitFrameSetting
            local meta = Enum.EditModeUnitFrameSettingMeta
            return setting.BigDefensiveIconSize,
                setting.BuffIconSize,
                meta.MinValue,
                meta.MaxValue,
                meta.NumValues
            "#,
        )
        .expect("read unit frame edit mode setting enum");

    assert_eq!(big_defensive_icon_size, 21);
    assert_eq!(buff_icon_size, 22);
    assert_eq!(min_value, 0);
    // PTR 70493 EditModeManagerConstantsDocumentation.lua:797–828 adds
    // UseHorizontalLayout=23 and GrowDirection=24 after BuffIconSize=22.
    let ptr = wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Ptr;
    assert_eq!(max_value, if ptr { 24 } else { 22 });
    assert_eq!(num_values, if ptr { 25 } else { 23 });
}
}

#[test]
fn cooldown_viewer_edit_mode_setting_ids_match_blizzard_order() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let (
        orientation,
        icon_limit,
        icon_direction,
        icon_size,
        icon_padding,
        bar_width_scale,
        opacity,
        visible_setting,
        bar_content,
        hide_when_inactive,
        show_timer,
        show_tooltips,
    ): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = env
        .eval(
            r#"
            local setting = Enum.EditModeCooldownViewerSetting
            return setting.Orientation,
                setting.IconLimit,
                setting.IconDirection,
                setting.IconSize,
                setting.IconPadding,
                setting.BarWidthScale,
                setting.Opacity,
                setting.VisibleSetting,
                setting.BarContent,
                setting.HideWhenInactive,
                setting.ShowTimer,
                setting.ShowTooltips
            "#,
        )
        .expect("read cooldown viewer edit mode setting enum");

    assert_eq!(orientation, 0);
    assert_eq!(icon_limit, 1);
    assert_eq!(icon_direction, 2);
    assert_eq!(icon_size, 3);
    assert_eq!(icon_padding, 4);
    assert_eq!(opacity, 5);
    assert_eq!(visible_setting, 6);
    assert_eq!(bar_content, 7);
    assert_eq!(hide_when_inactive, 8);
    assert_eq!(show_timer, 9);
    assert_eq!(show_tooltips, 10);
    assert_eq!(bar_width_scale, 11);
}

#[test]
fn status_tracking_bar_edit_mode_setting_ids_match_live_docs() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let (height, width, text_size, size, min_value, max_value, num_values): (
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local setting = Enum.EditModeStatusTrackingBarSetting
            local meta = Enum.EditModeStatusTrackingBarSettingMeta
            return setting.Height,
                setting.Width,
                setting.TextSize,
                setting.Size,
                meta.MinValue,
                meta.MaxValue,
                meta.NumValues
            "#,
        )
        .expect("read status tracking bar edit mode setting enum");

    assert_eq!(height, 0);
    assert_eq!(width, 1);
    assert_eq!(text_size, 2);
    assert_eq!(size, 3);
    assert_eq!(min_value, 0);
    assert_eq!(max_value, 3);
    assert_eq!(num_values, 4);
}

retail_ptr_forever_toc_fixture! {
#[test]
fn edit_mode_account_setting_ids_include_raid_warning_and_loss_of_control() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let (raid_warning, totem_action_bar, loss_of_control, min_value, max_value, num_values): (
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local setting = Enum.EditModeAccountSetting
            local meta = Enum.EditModeAccountSettingMeta
            return setting.ShowRaidWarning,
                setting.ShowTotemActionBar,
                setting.ShowLossOfControl,
                meta.MinValue,
                meta.MaxValue,
                meta.NumValues
            "#,
        )
        .expect("read edit mode account setting enum");

    assert_eq!(raid_warning, 33);
    assert_eq!(totem_action_bar, 34);
    // Pinned EditModeManagerConstantsDocumentation.lua: Forever 242–246,
    // PTR 70493 215–260: GroupFinder precedes LossOfControl; SwingTimer follows.
    let expanded_account_settings = matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Ptr
            | wow_ui_sim::client_profile::ClientProfile::WowForever
    );
    assert_eq!(loss_of_control, if expanded_account_settings { 36 } else { 35 });
    assert_eq!(min_value, 0);
    assert_eq!(max_value, if expanded_account_settings { 37 } else { 35 });
    assert_eq!(num_values, if expanded_account_settings { 38 } else { 36 });
}
}

#[test]
fn encounter_events_icon_direction_matches_blizzard_docs() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let (left, right, top, bottom, min_value, max_value, num_values): (
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local direction = Enum.EncounterEventsIconDirection
            local meta = Enum.EncounterEventsIconDirectionMeta
            return direction.Left,
                direction.Right,
                direction.Top,
                direction.Bottom,
                meta.MinValue,
                meta.MaxValue,
                meta.NumValues
            "#,
        )
        .expect("read encounter events icon direction enum");

    assert_eq!(left, 0);
    assert_eq!(right, 1);
    assert_eq!(top, 0);
    assert_eq!(bottom, 1);
    assert_eq!(min_value, 0);
    assert_eq!(max_value, 1);
    assert_eq!(num_values, 4);
}

post_wrath_ui_fixture! {
#[test]
fn edit_mode_profile_option_enums_match_blizzard_docs() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    if cfg!(feature = "client-wowforever") {
        env.exec("foreverEditModeTest = true").unwrap();
    }
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Ptr {
        env.exec("ptrEditModeTest = true").unwrap();
    }
    if cfg!(classic_client_api) {
        env.exec("classicEditModeTest = true").unwrap();
    }

    env.exec(
        r#"
        local expected = {
            ActionBarOrientation = { Horizontal = 0, Vertical = 1 },
            ActionBarVisibleSetting = { Always = 0, InCombat = 1, OutOfCombat = 2, Hidden = 3 },
            AuraFrameIconDirection = { Down = 0, Up = 1, Left = 0, Right = 1 },
            AuraFrameIconWrap = { Down = 0, Up = 1, Left = 0, Right = 1 },
            AuraFrameOrientation = { Horizontal = 0, Vertical = 1 },
            AuraFrameVisibleSetting = { Always = 0, InCombat = 1, Hidden = 2 },
            BagsDirection = { Left = 0, Right = 1, Up = 0, Down = 1 },
            BagsOrientation = { Horizontal = 0, Vertical = 1 },
            CooldownViewerBarContent = { IconAndName = 0, IconOnly = 1, NameOnly = 2 },
            CooldownViewerIconDirection = { Left = 0, Right = 1 },
            CooldownViewerOrientation = { Horizontal = 0, Vertical = 1 },
            CooldownViewerVisibleSetting = { Always = 0, InCombat = 1, Hidden = 2 },
            DamageMeterNumbers = { Minimal = 0, Compact = 1, Complete = 2 },
            DamageMeterSourceDisplayType = { None = 0, Ally = 1, Enemy = 2 },
            DamageMeterStyle = { Default = 0, Thin = 1, Bordered = 2, FullBackground = 3 },
            DamageMeterVisibility = { Always = 0, InCombat = 1, Hidden = 2 },
            EditModeActionBarSystemIndices = {
                MainBar = 1, Bar2 = 2, Bar3 = 3, RightBar1 = 4, RightBar2 = 5,
                ExtraBar1 = 6, ExtraBar2 = 7, ExtraBar3 = 8,
                StanceBar = 11, PetActionBar = 12, PossessActionBar = 13,
            },
            EditModeAuraFrameSystemIndices = { BuffFrame = 1, DebuffFrame = 2, ExternalDefensivesFrame = 3 },
            EditModeCooldownViewerSystemIndices = { Essential = 1, Utility = 2, BuffIcon = 3, BuffBar = 4 },
            EditModeEncounterEventsSystemIndices = { Timeline = 1, CriticalWarnings = 2, MediumWarnings = 3, NormalWarnings = 4 },
            EditModeStatusTrackingBarSystemIndices = { StatusTrackingBar1 = 1, StatusTrackingBar2 = 2 },
            EditModeUnitFrameSystemIndices = { Player = 1, Target = 2, Focus = 3, Party = 4, Raid = 5, Boss = 6, Arena = 7, Pet = 8 },
            EncounterEventsIconDirection = { Left = 0, Right = 1, Top = 0, Bottom = 1 },
            EncounterEventsOrientation = { Horizontal = 0, Vertical = 1 },
            EncounterEventsTooltipAnchor = { Hidden = 0, Default = 1, Cursor = 2 },
            EncounterEventsViewType = { Timeline = 0, Bars = 1 },
            EncounterEventsVisibility = { Always = 0, InEncounter = 1, DeprecatedHidden = 2 },
            MicroMenuOrder = { Default = 0, Reverse = 1 },
            MicroMenuOrientation = { Horizontal = 0, Vertical = 1 },
            PersonalResourceDisplayVisibleSetting = { Always = 0, InCombat = 1, Hidden = 2 },
            RaidAuraOrganizationType = { Legacy = 0, BuffsTopDebuffsBottom = 1, BuffsRightDebuffsLeft = 2 },
            ViewArenaSize = { Two = 0, Three = 1 },
            ViewRaidSize = { Ten = 0, TwentyFive = 1, Forty = 2 },
            WidgetOpacityType = {
                OneHundred = 0, Ninety = 1, Eighty = 2, Seventy = 3, Sixty = 4,
                Fifty = 5, Forty = 6, Thirty = 7, Twenty = 8, Ten = 9, Zero = 10,
            },
        }

        local settingEnums = {
            EditModeAccountSetting = {
                "ShowGrid", "GridSpacing", "SettingsExpanded", "ShowTargetAndFocus",
                "ShowStanceBar", "ShowPetActionBar", "ShowPossessActionBar", "ShowCastBar",
                "ShowEncounterBar", "ShowExtraAbilities", "ShowBuffsAndDebuffs",
                "DeprecatedShowDebuffFrame", "ShowPartyFrames", "ShowRaidFrames",
                "ShowTalkingHeadFrame", "ShowVehicleLeaveButton", "ShowBossFrames",
                "ShowArenaFrames", "ShowLootFrame", "ShowHudTooltip", "ShowStatusTrackingBar2",
                "ShowDurabilityFrame", "EnableSnap", "EnableAdvancedOptions", "ShowPetFrame",
                "ShowTimerBars", "ShowVehicleSeatIndicator", "ShowArchaeologyBar",
                "ShowCooldownViewer", "ShowPersonalResourceDisplay", "ShowEncounterEvents",
                "ShowDamageMeter", "ShowExternalDefensives", "ShowRaidWarning",
                "ShowTotemActionBar", "ShowLossOfControl",
            },
            EditModeActionBarSetting = {
                "Orientation", "NumRows", "NumIcons", "IconSize", "IconPadding",
                "VisibleSetting", "HideBarArt", "DeprecatedSnapToSide",
                "HideBarScrolling", "AlwaysShowButtons",
            },
            EditModeArchaeologyBarSetting = { "Size" },
            EditModeAuraFrameSetting = {
                "Orientation", "IconWrap", "IconDirection", "IconLimitBuffFrame",
                "IconLimitDebuffFrame", "IconSize", "IconPadding", "DeprecatedShowFull",
                "VisibleSetting", "Opacity", "ShowDispelType",
            },
            EditModeBagsSetting = { "Orientation", "Direction", "Size", "BagSlotPadding" },
            EditModeCastBarSetting = { "BarSize", "LockToPlayerFrame", "ShowCastTime" },
            EditModeChatFrameSetting = { "WidthHundreds", "WidthTensAndOnes", "HeightHundreds", "HeightTensAndOnes" },
            EditModeCooldownViewerSetting = {
                "Orientation", "IconLimit", "IconDirection", "IconSize", "IconPadding",
                "Opacity", "VisibleSetting", "BarContent", "HideWhenInactive",
                "ShowTimer", "ShowTooltips", "BarWidthScale",
            },
            EditModeDamageMeterSetting = {
                "Visibility", "Style", "Numbers", "FrameWidth", "FrameHeight",
                "Padding", "Transparency", "ObsoleteReuse1", "ShowSpecIcon",
                "ShowClassColor", "BarHeight", "TextSize", "BackgroundTransparency",
            },
            EditModeDurabilityFrameSetting = { "Size" },
            EditModeEncounterEventsSetting = {
                "Orientation", "IconDirection", "ShowSpellName", "IconSize", "OverallSize",
                "BackgroundTransparency", "Transparency", "Visibility", "TooltipAnchor",
                "ShowTimer", "ViewType", "FlipHorizontally", "BarWidth", "Padding",
            },
            EditModeMicroMenuSetting = { "Orientation", "Order", "Size", "EyeSize" },
            EditModeMinimapSetting = { "HeaderUnderneath", "RotateMinimap", "Size" },
            EditModeObjectiveTrackerSetting = { "Height", "Opacity", "TextSize" },
            EditModePersonalResourceDisplaySetting = {
                "HideHealth", "DeprecatedOnlyShowInCombat", "HidePower", "HideClassInfo",
                "HealthBarHeight", "PowerBarHeight", "Padding", "Opacity", "VisibleSetting",
                "Size", "HideClassInfoOnPlayerFrame", "ShowClassColor", "BarWidth",
                "ShowBarText", "HideAltPower",
            },
            EditModeStatusTrackingBarSetting = { "Height", "Width", "TextSize", "Size" },
            EditModeTimerBarsSetting = { "Size" },
            EditModeUnitFrameSetting = {
                "HidePortrait", "CastBarUnderneath", "BuffsOnTop", "UseLargerFrame",
                "UseRaidStylePartyFrames", "ShowPartyFrameBackground", "UseHorizontalGroups",
                "CastBarOnSide", "ShowCastTime", "ViewRaidSize", "FrameWidth",
                "FrameHeight", "DisplayBorder", "RaidGroupDisplayType", "SortPlayersBy",
                "RowSize", "FrameSize", "ViewArenaSize", "AuraOrganizationType",
                "DebuffIconSize", "Opacity", "BigDefensiveIconSize", "BuffIconSize",
            },
            EditModeVehicleSeatIndicatorSetting = { "Size" },
        }

        if foreverEditModeTest or ptrEditModeTest then
            -- EditModeManagerConstantsDocumentation.lua: Forever 242–246; PTR 70493 215–260.
            table.insert(settingEnums.EditModeAccountSetting, 36, "ShowGroupFinder")
            table.insert(settingEnums.EditModeAccountSetting, "ShowSwingTimer")
        end
        if classicEditModeTest then
            -- EditModeManagerConstantsDocumentation.lua of Mists, Era and Anniversary.
            local account = settingEnums.EditModeAccountSetting
            table.remove(account) -- ShowLossOfControl
            table.remove(account, 34) -- ShowRaidWarning
            local unitFrame = settingEnums.EditModeUnitFrameSetting
            table.remove(unitFrame) -- BuffIconSize
            unitFrame[20] = "IconSize"
        end
        if foreverEditModeTest or ptrEditModeTest then
            -- EditModeManagerConstantsDocumentation.lua of Forever and PTR.
            settingEnums.EditModeMicroMenuSetting[4] = "DeprecatedEyeSize"
        end

        for enumName, values in pairs(settingEnums) do
            expected[enumName] = expected[enumName] or {}
            for index, fieldName in ipairs(values) do
                expected[enumName][fieldName] = index - 1
            end
        end

        for enumName, fields in pairs(expected) do
            local actual = Enum[enumName]
            if type(actual) ~= "table" then
                error(enumName .. " is not registered")
            end
            for fieldName, expectedValue in pairs(fields) do
                if actual[fieldName] ~= expectedValue then
                    error(string.format("%s.%s expected %s got %s", enumName, fieldName, tostring(expectedValue), tostring(actual[fieldName])))
                end
            end
        end
        "#,
    )
    .expect("profile option enums should match Blizzard generated docs");
}
}
