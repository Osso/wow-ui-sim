//! keep-models-85: three stub replacements with native-evidenced contracts.
//!
//! 1. `C_Item.GetItemNumAddedSockets` — the selector-8 addend half of
//!    `GetItemNumSockets` (pr46-49 Round 2 Q2.b, VERIFIED in 70688/70668/70707).
//!    Its `itemInfo` key dword has no writer in those builds, so it publishes
//!    the integer 0. Declaration publishes one non-nil number.
//! 2. `GetQuestResetTime` — real global over the modeled daily reset
//!    (`C_DateAndTime.GetSecondsUntilDailyReset`, INFERRED R88df schedule).
//!    VERIFIED (keepmodels85q3q4 answer:4-6): same helpers/state as the
//!    daily-reset global in each build; exactly one number; 0 at/after
//!    the deadline.
//! 3. `C_Texture.GetFilenameFromFileDataID` — bundled-listfile reverse
//!    lookup. Known-ID path form is INFERRED; unknown-ID result UNKNOWN
//!    (declaration says the string return is not nilable).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Publish a host secret number wrapping `value` as global `name`
/// (pattern from `tests/tooltip_round7.rs`).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn publish_secret_number(env: &WowLuaEnv, name: &str, value: f64) {
    use rilua::LuaApiMut;
    let loader = env.loader_env();
    let mut lua = loader.rilua_mut();
    rilua::table_security::register_table_security(&mut lua).unwrap();
    let secret = rilua::table_security::wrap_host_secret_number(lua.state_mut(), value);
    lua.state_mut().push(secret);
    lua.set_global_val(name, secret).unwrap();
    lua.state_mut().pop();
}

// ── 1. C_Item.GetItemNumAddedSockets ───────────────────────────────────

/// Strom'kar (128910) carries two fixed sockets; the added half stays 0
/// because nothing writes the selector key in the evidenced builds (Q2.d).
/// Registration is every profile except Wrath.
#[cfg(not(feature = "client-wrath"))]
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
#[cfg(not(feature = "client-wrath"))]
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

/// A bare constant-zero producer (`function() return 0 end`) fails here:
/// on Retail/PTR/Forever the Rust getter applies the `AllowedWhenUntainted`
/// reader, so tainted execution with a secret argument raises, while an
/// untainted caller reads the secret item ID and still gets `0`. Pattern
/// follows `tooltip_round7_item_num_sockets_checks_secret_input_without_guessing_output_policy`.
/// Only Retail/PTR/Forever apply the `AllowedWhenUntainted` reader.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn get_item_num_added_sockets_rejects_secret_from_tainted_execution() {
    let env = env();
    publish_secret_number(&env, "KM85Secret", 128910.0);
    env.exec(
        r#"
        local function tainted()
            local ok, message = pcall(C_Item.GetItemNumAddedSockets, KM85Secret)
            local has_secret_error = message:find(
                'Secret values are only allowed during untainted execution for this argument.',
                1, true)
            assert(not ok and has_secret_error, tostring(message))
            assert(C_Item.GetItemNumAddedSockets(128910) == 0, 'plain input still works')
        end
        debug.setobjecttaint(tainted, 'KeepModels85Probe')
        tainted()
        assert(C_Item.GetItemNumAddedSockets(KM85Secret) == 0, 'secure caller reads the wrapped item ID')
        assert(issecretvalue(KM85Secret), 'do not declassify caller input')
        "#,
    )
    .unwrap();
}

// ── 2. GetQuestResetTime ───────────────────────────────────────────────

/// Agrees with the modeled daily reset and follows the admin schedule:
/// default now 12:00 with reset hour 7 gives 19 h; hour 0 gives 12 h.
/// The producer must be the Rust global, not the Lua fallback used on
/// PTR and other non-Retail/Forever profiles (embedded Lua reports
/// source `=(string)`). Gated to Retail/Forever where the Rust
/// producer registers.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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
    // VERIFIED boundary (keepmodels85q3q4 answer:4): at the reset hour
    // the value is 0, not a full day. Default now is 12:00; reset
    // hour 12 puts the deadline exactly at now.
    env.exec("A_Admin.SetWeeklyResetSchedule(3, 12)").unwrap();
    let at_deadline: i32 = env.eval("return GetQuestResetTime()").unwrap();
    assert_eq!(at_deadline, 0, "at the daily deadline the countdown is 0");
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
    // VERIFIED (keepmodels85q3q4 answer:12): missing/nil/table raise.
    // Unknown-integer payload stays UNKNOWN (answer:11); sim "" kept.
    let raises: String = env
        .eval(
            r#"
            local function rejected(...)
                local ok = pcall(C_Texture.GetFilenameFromFileDataID, ...)
                return not ok
            end
            if not rejected() then return "missing" end
            if not rejected(nil) then return "nil" end
            if not rejected({}) then return "table" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(raises, "ok");
}

/// On Retail/PTR/Forever the getter applies the `AllowedWhenUntainted`
/// reader (PTR `TextureUtilsDocumentation.lua:91-104` declares the same
/// policy): tainted execution with a secret argument raises instead of
/// publishing `""`, while an untainted caller reads the secret ID.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn get_filename_from_file_data_id_rejects_secret_from_tainted_execution() {
    let env = env();
    publish_secret_number(&env, "KM85Secret", 136243.0);
    env.exec(
        r#"
        local function tainted()
            local ok, message = pcall(C_Texture.GetFilenameFromFileDataID, KM85Secret)
            local has_secret_error = message:find(
                'Secret values are only allowed during untainted execution for this argument.',
                1, true)
            assert(not ok and has_secret_error, tostring(message))
            assert(C_Texture.GetFilenameFromFileDataID(136243)
                == 'Interface/Icons/Trade_Engineering.blp', 'plain input still works')
        end
        debug.setobjecttaint(tainted, 'KeepModels85Probe')
        tainted()
        assert(C_Texture.GetFilenameFromFileDataID(KM85Secret)
            == 'Interface/Icons/Trade_Engineering.blp', 'secure caller reads the wrapped ID')
        assert(issecretvalue(KM85Secret), 'do not declassify caller input')
        "#,
    )
    .unwrap();
}
