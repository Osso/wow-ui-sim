#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

//! retire-workarounds-97b: real-frame shipped-consumer checks after normal
//! startup loading, exact absence of natively-absent defaults on Retail and
//! Forever, and base preservation elsewhere. See
//! docs/specs/inert-global-offsets-retire-workarounds-97.md.
//!
//! RED note: fresh-env absence selectors and the commentator body selector
//! fail on 3df8993f50 code (fabricated defaults and unconditional success).
//! Real-frame Y-offset selectors pass at 3df8993f50 on Retail (toast -190,
//! clock untouched) except Forever clock ends at 0 via Camelot; they are
//! preservation-of-consumer-wiring selectors, labelled as such. PTR and
//! Classic selectors are preservation checks (pass at base).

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

fn exec(env: &WowLuaEnv, code: &str) {
    env.exec(code).expect("profile publication must hold");
}

fn expected_ticker_y() -> i32 {
    if cfg!(feature = "client-wowforever") {
        0
    } else {
        1
    }
}

const NO_OVERRIDE_GLOBALS: &str = r#"
assert(rawget(_G, "EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE") == nil,
    "event-toast override must not be fabricated on model profiles")
assert(rawget(_G, "CLOCK_TICKER_Y_OVERRIDE") == nil,
    "clock ticker override must not be fabricated on model profiles")
"#;

const NO_ABSENT_DEFAULTS: &str = r#"
assert(rawget(_G, "BNGetFriendInfo") == nil,
    "BNGetFriendInfo must stay absent on model profiles")
assert(rawget(_G, "ACCOUNT_BINDINGS") == nil,
    "ACCOUNT_BINDINGS must stay absent on model profiles")
assert(rawget(_G, "CHARACTER_BINDINGS") == nil,
    "CHARACTER_BINDINGS must stay absent on model profiles")
assert(rawget(_G, "CHARACTERBINDINGS") == nil,
    "CHARACTERBINDINGS must stay absent on model profiles")
"#;

const MODELED_PRODUCERS: &str = r#"
assert(UnitExists("player") == true, "UnitExists must be the modeled producer")
assert(UnitExists("target") == false, "UnitExists target must read modeled state")
assert(GetCurrentRegionName() == "US", "region name must be the modeled producer")
assert(C_SocialRestrictions.IsChatDisabled() == false, "chat disabled must be modeled")
assert(C_Commentator.IsSpectating() == false, "spectating must be modeled")
assert(C_FriendList.GetNumFriends() == 3, "friend count must read seeded state")
assert(C_FriendList.GetNumOnlineFriends() == 2, "online count must read seeded state")
assert(C_FriendList.GetNumIgnores() == 0, "ignore count must read seeded state")
assert(select('#', C_FriendList.GetIgnoreName(1)) == 1
    and C_FriendList.GetIgnoreName(1) == nil, "ignore name out of range")
assert(IsOnTournamentRealm() == false, "tournament realm must be modeled")
"#;

const TOAST_REAL_FRAME_Y: &str = r#"
assert(EventToastManagerFrameMixin ~= nil, "shipped toast mixin must publish")
assert(select('#', EventToastManagerFrame:GetPoint(1)) == 5, "toast anchor arity")
local point, _, _, _, y = EventToastManagerFrame:GetPoint(1)
assert(point == "TOP" and y == -190, "real toast frame must anchor at -190")
assert(rawget(_G, "EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE") == nil,
    "shipped startup must not assign the toast override on this game type")
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_fabricate_no_override_globals() {
    exec(&env(), NO_OVERRIDE_GLOBALS);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_leave_absent_defaults_absent() {
    exec(&env(), NO_ABSENT_DEFAULTS);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_publish_modeled_producers() {
    exec(&env(), MODELED_PRODUCERS);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_toast_anchor_uses_shipped_override_contract() {
    test_timeout! {
        exec(&env(), NO_OVERRIDE_GLOBALS);
        exec(&full_startup_env(), TOAST_REAL_FRAME_Y);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_clock_ticker_keeps_xml_y_offset() {
    test_timeout! {
        exec(&env(), NO_OVERRIDE_GLOBALS);
        let full = full_startup_env();
        let setup = format!(
            "EXPECTED_TICKER_Y = {}; \
             assert(TimeManagerClockTicker ~= nil, \"shipped ticker must exist\")",
            expected_ticker_y()
        );
        exec(&full, &setup);
        exec(
            &full,
            r#"
            local _, _, _, _, y = TimeManagerClockTicker:GetPoint(1)
            assert(y == EXPECTED_TICKER_Y, "real ticker frame must keep its shipped y")
            assert(rawget(_G, "CLOCK_TICKER_Y_OVERRIDE") == nil,
                "enUS startup must not assign the clock override")
            "#,
        );
    }
}

#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
#[test]
fn ptr_and_mists_publication_stays_equal_to_base() {
    exec(
        &env(),
        r#"
        assert(EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE == false, "base toast override")
        assert(CLOCK_TICKER_Y_OVERRIDE == false, "base clock override")
        assert(type(BNGetFriendInfo) == "function", "base BNGetFriendInfo")
        assert(ACCOUNT_BINDINGS == 1, "base ACCOUNT_BINDINGS")
        assert(CHARACTER_BINDINGS == 2, "base CHARACTER_BINDINGS")
        assert(CHARACTERBINDINGS == 2, "base CHARACTERBINDINGS")
        assert(C_FriendList.GetNumFriends() == 3, "base modeled friend count")
        "#,
    );
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_publication_stays_equal_to_base() {
    exec(
        &env(),
        r#"
        assert(EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE == false, "base toast override")
        assert(CLOCK_TICKER_Y_OVERRIDE == false, "base clock override")
        assert(type(BNGetFriendInfo) == "function", "base BNGetFriendInfo")
        assert(ACCOUNT_BINDINGS == 1, "base ACCOUNT_BINDINGS")
        assert(CHARACTER_BINDINGS == 2, "base CHARACTER_BINDINGS")
        assert(CHARACTERBINDINGS == 2, "base CHARACTERBINDINGS")
        "#,
    );
}
