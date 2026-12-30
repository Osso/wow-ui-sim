//! Bootstrap-time `C_*` namespace surfaces (presence + return shape checks).

use super::super::*;

retail_only_namespace_member_fixture! {
#[test]
fn test_bootstrap_fills_existing_namespace_defaults() {
    let env = WowLuaEnv::new().unwrap();
    let (trade_ty, trade_value, quest_ty, quest_value, campaign_ty, campaign_missing):
        (String, i64, String, bool, String, bool) = env
        .eval(
            r#"
            local campaign = C_CampaignInfo.GetCampaignInfo(290)
            return type(C_TradeSkillUI.GetProfessionSkillLineID),
                C_TradeSkillUI.GetProfessionSkillLineID(7),
                type(C_QuestLog.ReadyForTurnIn),
                C_QuestLog.ReadyForTurnIn(42),
                type(C_CampaignInfo.GetCampaignInfo),
                campaign == nil
            "#,
        )
        .unwrap();

    assert_eq!(trade_ty, "function");
    assert_eq!(trade_value, 7);
    assert_eq!(quest_ty, "function");
    assert!(!quest_value);
    assert_eq!(campaign_ty, "function");
    assert!(campaign_missing);
}

#[test]
fn test_bootstrap_registers_color_override_members() {
    let env = WowLuaEnv::new().unwrap();
    let (color_ty, default_color_ty, override_info_ty): (String, String, String) = env
        .eval(
            r#"
            return type(C_ColorOverrides.GetColorForQuality),
                type(C_ColorOverrides.GetDefaultColorForQuality),
                type(C_ColorOverrides.GetColorOverrideInfo)
            "#,
        )
        .unwrap();

    assert_eq!(color_ty, "function");
    assert_eq!(default_color_ty, "function");
    assert_eq!(override_info_ty, "function");
    env.exec("ColorMixin = {}").unwrap();

    let (poor_red, poor_green, poor_blue, epic_red, epic_green, epic_blue):
        (f64, f64, f64, f64, f64, f64) = env
            .eval(
                r#"
                local poor = C_ColorOverrides.GetDefaultColorForQuality(0)
                local epic = C_ColorOverrides.GetDefaultColorForQuality(4)
                return poor.r, poor.g, poor.b, epic.r, epic.g, epic.b
                "#,
            )
            .unwrap();

    assert_ne!(
        (poor_red, poor_green, poor_blue),
        (epic_red, epic_green, epic_blue)
    );
}
}
#[cfg(not(classic_client_api))]
#[test]
fn test_startup_bootstrap_namespaces_exist() {
    let env = WowLuaEnv::new().unwrap();
    let (
        chat_ty,
        replaced_message,
        chat_restricted,
        nav_ty,
        nav_distance,
        nav_frame_ty,
        token_ty,
        commerce_enabled,
        commerce_poll_seconds,
        commerce_balance_enabled,
    ): (
        String,
        String,
        bool,
        String,
        i64,
        String,
        String,
        bool,
        i64,
        bool,
    ) = env
        .eval(
            r#"
            local enabled, pollSeconds, balanceEnabled = C_WowTokenPublic.GetCommerceSystemStatus()
            return type(C_ChatInfo.PerformEmote),
                C_ChatInfo.ReplaceIconAndGroupExpressions("{rt1} hello"),
                C_ChatInfo.AreOutgoingAddonChatMessagesRestricted(),
                type(C_Navigation.GetDistance),
                C_Navigation.GetDistance(),
                type(C_Navigation.GetFrame()),
                type(C_WowTokenPublic.GetCommerceSystemStatus),
                enabled,
                pollSeconds,
                balanceEnabled
            "#,
        )
        .unwrap();

    assert_eq!(chat_ty, "function");
    let expected_message = if cfg!(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever"
    )) {
        "|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_1:0|t hello"
    } else {
        "{rt1} hello"
    };
    assert_eq!(replaced_message, expected_message);
    assert!(!chat_restricted);
    assert_eq!(nav_ty, "function");
    assert_eq!(nav_distance, 0);
    assert_eq!(nav_frame_ty, "nil");
    assert_eq!(token_ty, "function");
    assert!(commerce_enabled);
    assert_eq!(commerce_poll_seconds, 60);
    assert!(!commerce_balance_enabled);

    let (market_price_ty, market_price, guaranteed_price_ty, guaranteed_price): (
        String,
        i64,
        String,
        i64,
    ) = env
        .eval(
            r#"
            return type(C_WowTokenPublic.GetCurrentMarketPrice),
                C_WowTokenPublic.GetCurrentMarketPrice(),
                type(C_WowTokenPublic.GetGuaranteedPrice),
                C_WowTokenPublic.GetGuaranteedPrice()
            "#,
        )
        .unwrap();

    assert_eq!(market_price_ty, "function");
    assert_eq!(market_price, 0);
    assert_eq!(guaranteed_price_ty, "function");
    assert_eq!(guaranteed_price, 0);
}
modern_engine_namespace_fixture! {
#[test]
fn test_startup_service_namespaces_exist() {
    let env = WowLuaEnv::new().unwrap();
    assert_voice_and_calendar_namespaces(&env);
    assert_startup_shop(&env);
    assert_startup_secure_token_defaults(&env);
}

fn assert_voice_and_calendar_namespaces(env: &WowLuaEnv) {
    let (voices, count, transcription, allowed): (String, i64, String, bool) =
        env.eval(STARTUP_VOICE_READS).unwrap();
    assert_eq!(voices, "function");
    assert_eq!(count, 0);
    assert_eq!(transcription, "function");
    assert!(!allowed);
    let (calendar, day, tomorrow, reset, weekly_reset): (String, i64, i64, String, i64) =
        env.eval(STARTUP_CALENDAR_READS).unwrap();
    assert_eq!(calendar, "table");
    assert_eq!(reset, "function");
    assert!(day > 0);
    assert_eq!(tomorrow, day + 1);
    let expected = if cfg!(any(feature = "retail-12-1-5", feature = "client-wowforever")) {
        1_776_150_000
    } else {
        0
    };
    assert_eq!(weekly_reset, expected);
}

const STARTUP_VOICE_READS: &str = r#"
    return type(C_VoiceChat.GetTtsVoices), #C_VoiceChat.GetTtsVoices(),
        type(C_VoiceChat.IsTranscriptionAllowed), C_VoiceChat.IsTranscriptionAllowed()
"#;

const STARTUP_CALENDAR_READS: &str = r#"
    local now = C_DateAndTime.GetCurrentCalendarTime()
    local tomorrow = C_DateAndTime.AdjustTimeByDays(now, 1)
    return type(now), now.monthDay, tomorrow.monthDay,
        type(C_DateAndTime.GetWeeklyResetStartTime), C_DateAndTime.GetWeeklyResetStartTime()
"#;

fn assert_startup_shop(env: &WowLuaEnv) {
    let shop_available = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    if shop_available {
        env.set_server_mirrored_cvar("shop2Enabled", "1").unwrap();
    }
    let (shop, enabled, products, new_products): (String, bool, String, bool) = env
        .eval(r#"return type(C_CatalogShop.IsShop2Enabled), C_CatalogShop.IsShop2Enabled(),
            type(C_CatalogShop.HasNewProducts), C_CatalogShop.HasNewProducts()"#)
        .unwrap();
    assert_eq!(shop, "function");
    assert_eq!(products, "function");
    assert_eq!(enabled, shop_available);
    assert!(!new_products);
}

fn assert_startup_secure_token_defaults(env: &WowLuaEnv) {
    let (lock, lock_seconds, owned): (String, i64, i64) = env
        .eval(r#"return type(C_WowTokenSecure.GetPriceLockDuration),
            C_WowTokenSecure.GetPriceLockDuration(), C_WowTokenSecure.GetTokenCount()"#)
        .unwrap();
    let expected = if crate::client_profile::is_active_retail_12_1_5() {
        (0, 0)
    } else {
        (900, 2)
    };
    assert_eq!(lock, "function");
    assert_eq!((lock_seconds, owned), expected);
}

}
/// Mixin methods that the simulator adds to each Wrath frame.
#[cfg(feature = "client-wrath")]
const STARTUP_METHODS: &str = r#"
            local panel = CreateFrame("Frame")
            local firstGroup = panel:GetOrCreateGroup("advanced", 7)
            local secondGroup = panel:GetOrCreateGroup("advanced", 3)

            local itemButton = CreateFrame("Button")
            local count = itemButton:CreateFontString(nil, "OVERLAY")
            itemButton.Count = count
            itemButton:SetItemButtonScale(1.25)

            local actionButton = CreateFrame("Button")
            actionButton:SetID(3)

            local timerContainer = CreateFrame("Frame")
            local calls = 0
            timerContainer.activeTimers = {
                one = { OnUpdate = function() calls = calls + 1 end },
                two = { OnUpdate = function() calls = calls + 1 end },
            }
            timerContainer:ForceUpdateTimers()

            assert(firstGroup == secondGroup)
            assert(firstGroup.groupText == "advanced" and firstGroup.order == 7)
            assert(type(firstGroup.categories) == "table" and type(panel.groups) == "table")
            assert(type(itemButton.SetItemButtonScale) == "function" and count:GetScale() == 1.25)
            assert(type(actionButton.CalculateAction) == "function" and actionButton:CalculateAction() == 3)
            assert(calls == 2)
"#;

#[test]
fn test_startup_runtime_method_and_namespace_gaps_exist() {
    let env = WowLuaEnv::new().unwrap();
    #[cfg(feature = "client-wrath")]
    env.exec(STARTUP_METHODS).unwrap();
    env.exec(r#"assert(type(C_UnitAuras.SetPrivateWarningTextAnchor) == "function")"#)
        .unwrap();
    let names: String = env
        .eval("return table.concat({C_PetBattles.GetAllEffectNames()}, ',')")
        .unwrap();
    if cfg!(feature = "retail-12-1-5") {
        let labels: Vec<_> = names.split(',').collect();
        for name in ["accuracy", "duration", "points"] {
            assert!(labels.contains(&name), "missing pet effect {name}");
        }
    } else {
        assert!(names.is_empty());
    }
}
