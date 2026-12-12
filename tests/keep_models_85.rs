//! keep-models-85: three stub replacements with native-evidenced contracts.
//!
//! 1. `C_Item.GetItemNumAddedSockets` — the selector-8 addend half of
//!    `GetItemNumSockets` (pr46-49 Round 2 Q2.b, VERIFIED in 70688/70668/70707).
//!    Its `itemInfo` key dword has no writer in those builds, so it publishes
//!    the integer 0. Declaration publishes one non-nil number.
//! 2. `GetQuestResetTime` — real global over the modeled daily reset
//!    (`C_DateAndTime.GetSecondsUntilDailyReset`, INFERRED R88df schedule).
//!    Source identity with the native global is INFERRED; no decomp answer.
//! 3. `C_Texture.GetFilenameFromFileDataID` — bundled-listfile reverse
//!    lookup. Known-ID path form is INFERRED; unknown-ID result UNKNOWN
//!    (declaration says the string return is not nilable).

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ── 1. C_Item.GetItemNumAddedSockets ───────────────────────────────────

/// Strom'kar (128910) carries two fixed sockets; the added half stays 0
/// because nothing writes the selector key in the evidenced builds (Q2.d).
#[test]
fn get_item_num_added_sockets_publishes_zero_for_socketed_item() {
    let env = env();
    let (added, total): (i32, i32) = env
        .eval(
            r#"
            local link = "|cnIQ4:|Hitem:128910::::::::90:::::::::1:1234|h[x]|h|r"
            return C_Item.GetItemNumAddedSockets(128910),
                   C_Item.GetItemNumSockets(link)
            "#,
        )
        .unwrap();
    assert_eq!(
        added, 0,
        "the added-socket half is data-dead in these builds"
    );
    assert_eq!(total, 2, "fixed sockets still count on the sibling getter");
}

/// Unknown items publish the integer 0, never nil and never no values (Q2,
/// P3 unknown-item rule applied to the addend half).
#[test]
fn get_item_num_added_sockets_publishes_zero_for_unknown_item() {
    let env = env();
    let (kind, count, arity): (String, i32, i32) = env
        .eval(
            r#"
            local count = C_Item.GetItemNumAddedSockets(999999999)
            return type(count), count, select('#', C_Item.GetItemNumAddedSockets(999999999))
            "#,
        )
        .unwrap();
    assert_eq!(kind, "number");
    assert_eq!(count, 0);
    assert_eq!(arity, 1);
}

// ── 2. GetQuestResetTime ───────────────────────────────────────────────

/// Agrees with the modeled daily reset and follows the admin schedule:
/// default now 12:00 with reset hour 7 gives 19 h; hour 0 gives 12 h.
/// The producer must be the Rust global, not the retired Lua fallback
/// (embedded Lua reports source `=(string)`).
#[test]
fn get_quest_reset_time_matches_modeled_daily_reset() {
    let env = env();
    let (before, daily, after, rust_producer): (i32, i32, i32, bool) = env
        .eval(
            r#"
            local before = GetQuestResetTime()
            local daily = C_DateAndTime.GetSecondsUntilDailyReset()
            local rustProducer = debug.getinfo(GetQuestResetTime, "S").source ~= "=(string)"
            A_Admin.SetWeeklyResetSchedule(1, 0)
            return before, daily, GetQuestResetTime(), rustProducer
            "#,
        )
        .unwrap();
    assert!(rust_producer, "GetQuestResetTime must be the Rust producer");
    assert_eq!(before, daily, "quest reset tracks the daily reset model");
    assert_eq!(before, 68400, "12:00 to next 07:00 is 19 hours");
    assert_eq!(after, 43200, "reset hour 0 leaves 12 hours from noon");
}

// ── 3. C_Texture.GetFilenameFromFileDataID ─────────────────────────────

/// 136243 is Trade_Engineering in the bundled listfile; the reverse lookup
/// returns its path. The placeholder icon 134400 resolves to the question
/// mark icon. Unknown IDs publish the empty string, not nil (INFERRED from
/// the non-nilable declaration; native unknown case UNKNOWN).
#[test]
fn get_filename_from_file_data_id_resolves_bundled_paths() {
    let env = env();
    let (engineering, question_mark, unknown_kind): (String, String, String) = env
        .eval(
            r#"
            local unknown = C_Texture.GetFilenameFromFileDataID(999999999)
            return C_Texture.GetFilenameFromFileDataID(136243),
                   C_Texture.GetFilenameFromFileDataID(134400),
                   type(unknown) .. ":" .. (unknown == "" and "empty" or "other")
            "#,
        )
        .unwrap();
    assert_eq!(engineering, "Interface/Icons/Trade_Engineering.blp");
    assert_eq!(question_mark, "interface/icons/inv_misc_questionmark.blp");
    assert_eq!(unknown_kind, "string:empty");
}
