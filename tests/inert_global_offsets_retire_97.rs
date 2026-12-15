#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

//! retire-workarounds-97: on Retail/Forever the inert bootstrap no longer
//! fabricates the EVENT/CLOCK override globals or guarded stubs for modeled
//! Rust producers. See docs/specs/inert-global-offsets-retire-workarounds-97.md.
//!
//! Fresh-env selectors are RED on base 38026eba68 (unconditional inert block
//! sets both overrides to false). Full-startup selectors first repeat the
//! fresh-env absence (so they fail at base or under a restored fabrication),
//! then drive the shipped consumers through their normal paths. PTR/Classic
//! selectors are preservation checks (pass at base).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

fn full_startup_env() -> WowLuaEnv {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

const NO_OVERRIDE_GLOBALS: &str = r#"
assert(rawget(_G, "EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE") == nil,
    "event-toast override must not be fabricated on model profiles")
assert(rawget(_G, "CLOCK_TICKER_Y_OVERRIDE") == nil,
    "clock ticker override must not be fabricated on model profiles")
"#;

const MODELED_PRODUCERS: &str = r#"
assert(select('#', UnitExists("player")) == 1
    and UnitExists("player") == true,
    "UnitExists must be the modeled producer")
assert(select('#', UnitExists("target")) == 1
    and UnitExists("target") == false,
    "UnitExists target must read modeled state")
assert(select('#', GetCurrentRegionName()) == 1
    and GetCurrentRegionName() == "US",
    "GetCurrentRegionName must be the modeled producer")
assert(select('#', C_SocialRestrictions.IsChatDisabled()) == 1
    and C_SocialRestrictions.IsChatDisabled() == false,
    "IsChatDisabled must be the modeled producer")
assert(select('#', C_Commentator.IsSpectating()) == 1
    and C_Commentator.IsSpectating() == false,
    "IsSpectating must be the modeled producer")
assert(select('#', C_FriendList.GetNumFriends()) == 1
    and C_FriendList.GetNumFriends() == 3,
    "GetNumFriends must read seeded social friends")
assert(select('#', C_FriendList.GetNumOnlineFriends()) == 1
    and C_FriendList.GetNumOnlineFriends() == 2,
    "GetNumOnlineFriends must read seeded online friends")
assert(select('#', C_FriendList.GetNumIgnores()) == 1
    and C_FriendList.GetNumIgnores() == 0,
    "GetNumIgnores must read the seeded ignore list")
assert(select('#', C_FriendList.GetIgnoreName(1)) == 1
    and C_FriendList.GetIgnoreName(1) == nil,
    "GetIgnoreName out of range must return one nil")
assert(select('#', IsOnTournamentRealm()) == 1
    and IsOnTournamentRealm() == false,
    "IsOnTournamentRealm must be the modeled producer")
"#;

const TOAST_DEFAULT_AND_WRITER: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_FrameXML"),
    "shipped FrameXML must load")
assert(EventToastManagerFrameMixin ~= nil,
    "shipped EventToastManager must publish its frame mixin")
assert(select('#', EventToastManagerFrame:GetPoint(1)) == 5,
    "toast frame must carry one anchor after shipped OnLoad")
local _, _, _, _, defaultY = EventToastManagerFrame:GetPoint(1)
assert(defaultY == -190,
    "absent override must anchor the toast frame at -190")
local saved = EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE
EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE = -100
EventToastManagerFrameMixin.UpdateAnchor(EventToastManagerFrame)
local _, _, _, _, writtenY = EventToastManagerFrame:GetPoint(1)
assert(writtenY == -100,
    "written override must anchor the toast frame at -100")
EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE = saved
EventToastManagerFrameMixin.UpdateAnchor(EventToastManagerFrame)
"#;

const CLOCK_CONSUMER: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_TimeManager"),
    "shipped TimeManager must load")
assert(type(TimeManagerClockButton_OnLoad) == "function",
    "shipped TimeManager must publish the clock button loader")
local button = CreateFrame("Button", nil, UIParent)
local beforePoint = TimeManagerClockTicker:GetPoint(1)
TimeManagerClockButton_OnLoad(button)
local afterPoint = TimeManagerClockTicker:GetPoint(1)
assert(beforePoint == afterPoint,
    "absent override must leave the clock ticker point untouched")
local saved = CLOCK_TICKER_Y_OVERRIDE
CLOCK_TICKER_Y_OVERRIDE = 2
TimeManagerClockButton_OnLoad(button)
local _, _, _, _, writtenY = TimeManagerClockTicker:GetPoint(1)
assert(writtenY == EXPECTED_CLOCK_Y,
    "written override must produce the shipped clock ticker y-offset")
CLOCK_TICKER_Y_OVERRIDE = saved
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_fabricate_no_override_globals() {
    let env = env();
    env.exec(NO_OVERRIDE_GLOBALS)
        .expect("model profiles must not fabricate override globals");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_publish_modeled_producers() {
    let env = env();
    env.exec(MODELED_PRODUCERS)
        .expect("model profiles must publish modeled producers");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_toast_anchor_uses_shipped_override_contract() {
    test_timeout! {
        env().exec(NO_OVERRIDE_GLOBALS)
            .expect("event-toast override must stay unfabricated");
        full_startup_env().exec(TOAST_DEFAULT_AND_WRITER)
            .expect("shipped toast consumer must follow the override contract");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_clock_loader_uses_shipped_override_contract() {
    // VERIFIED: Retail keeps the override y=2; Forever Camelot overrides
    // re-anchor the ticker to y=0 after the original loader
    // (Blizzard_TimeManagerOverrides.lua:9-10).
    let expected_clock_y = if cfg!(feature = "client-wowforever") {
        0
    } else {
        2
    };
    test_timeout! {
        env().exec(NO_OVERRIDE_GLOBALS)
            .expect("clock override must stay unfabricated");
        let full_env = full_startup_env();
        full_env.exec(&format!("EXPECTED_CLOCK_Y = {expected_clock_y}"))
            .expect("clock expectation should be set");
        full_env.exec(CLOCK_CONSUMER)
            .expect("shipped clock consumer must follow the override contract");
    }
}

#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
#[test]
fn ptr_and_mists_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        assert(EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE == false,
            "non-model profiles must keep the base toast override")
        assert(CLOCK_TICKER_Y_OVERRIDE == false,
            "non-model profiles must keep the base clock override")
        assert(select('#', C_FriendList.GetNumFriends()) == 1
            and C_FriendList.GetNumFriends() == 3,
            "non-model friend counts must keep the modeled base values")
        "#,
    )
    .expect("PTR/Mists publication must stay equal to base");
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        assert(EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE == false,
            "Classic profiles must keep the base toast override")
        assert(CLOCK_TICKER_Y_OVERRIDE == false,
            "Classic profiles must keep the base clock override")
        "#,
    )
    .expect("Classic publication must stay equal to base");
}
