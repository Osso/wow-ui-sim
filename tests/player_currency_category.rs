//! Direct tests for `C_CurrencyInfo.GetPlayerCurrencyCategoryInfo`.
//!
//! VERIFIED (clean-room summary R88h316): required integer `categoryID`,
//! optional `includeAccountWide` defaulting to true; one returned table with
//! string-or-nil `categoryName` and integer arrays `currencyTypes` /
//! `childCategories`.
//!
//! INFERRED here: categories and direct currencies come from the static DB2
//! CSVs in ascending ID order. A currency is listed when it has a
//! `SimState.currency_info` entry and is discovered, or when it is
//! account-wide and `includeAccountWide` is true. `childCategories` holds
//! direct static child category IDs only.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::collections::HashMap;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::CurrencyInfo;

#[cfg(feature = "client-retail")]
const CONTROLLED_CATEGORY_ID: i32 = 22;
#[cfg(feature = "client-wowforever")]
const CONTROLLED_CATEGORY_ID: i32 = 142;
#[cfg(feature = "client-retail")]
const CONTROLLED_CATEGORY_NAME: &str = "Dungeon and Raid";
#[cfg(feature = "client-wowforever")]
const CONTROLLED_CATEGORY_NAME: &str = "Hidden";
#[cfg(feature = "client-retail")]
const CONTROLLED_WITH_ACCOUNT_WIDE: &str = "101,221,1166";
#[cfg(feature = "client-wowforever")]
const CONTROLLED_WITH_ACCOUNT_WIDE: &str = "3485,3498";
#[cfg(feature = "client-retail")]
const CONTROLLED_WITHOUT_ACCOUNT_WIDE: &str = "101,1166";
#[cfg(feature = "client-wowforever")]
const CONTROLLED_WITHOUT_ACCOUNT_WIDE: &str = "3498";

#[cfg(feature = "client-retail")]
const CHILD_ASSERTIONS: &str = r#"
    local legacy = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(257, true)
    assert(legacy.categoryName == "Legacy", tostring(legacy.categoryName))
    assert(pc_joined(legacy.childCategories) == "4,21,23,81,133,137,141,143,245,250,260",
        pc_joined(legacy.childCategories))
    assert(pc_joined(legacy.currencyTypes) == "", pc_joined(legacy.currencyTypes))
    local war_within = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(260, true)
    assert(war_within.categoryName == "War Within", tostring(war_within.categoryName))
    assert(pc_joined(war_within.childCategories) == "263,265",
        pc_joined(war_within.childCategories))
    local midnight = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(264, true)
    assert(midnight.categoryName == "Midnight", tostring(midnight.categoryName))
    assert(pc_joined(midnight.childCategories) == "268,277,280,281,282,283,284",
        pc_joined(midnight.childCategories))
"#;

#[cfg(feature = "client-wowforever")]
const CHILD_ASSERTIONS: &str = r#"
    local expected = {
        [1] = { "Miscellaneous", "515" },
        [2] = { "Player vs. Player", "1792,3468" },
        [22] = { "Dungeon and Raid", "3469" },
        [273] = { "Professions & Tradeskills", "3402" },
    }
    for category_id, want in pairs(expected) do
        local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(category_id, true)
        assert(info.categoryName == want[1], tostring(info.categoryName))
        assert(pc_joined(info.childCategories) == "", pc_joined(info.childCategories))
        assert(pc_joined(info.currencyTypes) == want[2], pc_joined(info.currencyTypes))
    end
"#;

const LUA_HELPERS: &str = r#"
    function pc_joined(t) return table.concat(t, ",") end
    function pc_contains(t, v)
        for i = 1, #t do if t[i] == v then return true end end
        return false
    end
    function pc_ascending(t)
        for i = 2, #t do if t[i - 1] >= t[i] then return false end end
        return true
    end
"#;

fn set_flags(
    currencies: &mut HashMap<i32, CurrencyInfo>,
    currency_id: i32,
    discovered: bool,
    is_account_wide: bool,
) {
    let info = currencies
        .entry(currency_id)
        .or_insert_with(|| CurrencyInfo {
            currency_id,
            ..CurrencyInfo::default()
        });
    info.discovered = discovered;
    info.is_account_wide = is_account_wide;
}

fn seed_fixtures(currencies: &mut HashMap<i32, CurrencyInfo>) {
    // Non-CSV control: present and discovered, but in no static category.
    set_flags(currencies, 999_998, true, false);

    #[cfg(feature = "client-retail")]
    {
        // Category 22 direct CSV currencies: 101, 102, 221, 301, 341, 1166.
        set_flags(currencies, 101, true, false);
        set_flags(currencies, 102, false, false);
        set_flags(currencies, 221, false, true);
        currencies.remove(&301);
        set_flags(currencies, 341, false, false);
        set_flags(currencies, 1166, false, true);
        set_flags(currencies, 515, true, false);
        set_flags(currencies, 1792, true, false);
    }
    #[cfg(feature = "client-wowforever")]
    {
        // Category 142 direct CSV currencies: 3473, 3485, 3498, 3499.
        set_flags(currencies, 3473, false, false);
        set_flags(currencies, 3485, false, true);
        set_flags(currencies, 3498, true, false);
        currencies.remove(&3499);
        set_flags(currencies, 515, true, false);
        set_flags(currencies, 1792, true, false);
        set_flags(currencies, 3468, true, false);
        set_flags(currencies, 3469, true, false);
        set_flags(currencies, 3402, true, false);
    }
}

fn env_with_fixtures() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    {
        let mut sim = env.state().borrow_mut();
        seed_fixtures(&mut sim.currency_info);
    }
    env.exec(LUA_HELPERS).unwrap();
    env
}

#[test]
fn player_currency_category_returns_one_table_shape() {
    let env = env_with_fixtures();
    let (arity, name, types_kind, children_kind, first_type, ascending): (
        i32,
        String,
        String,
        String,
        String,
        bool,
    ) = env
        .eval(&format!(
            r#"
            local arity = select('#', C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}))
            local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}, true)
            return arity,
                   info.categoryName,
                   type(info.currencyTypes),
                   type(info.childCategories),
                   type(info.currencyTypes[1]),
                   pc_ascending(info.currencyTypes)
            "#
        ))
        .unwrap();
    assert_eq!(arity, 1);
    assert_eq!(name, CONTROLLED_CATEGORY_NAME);
    assert_eq!(types_kind, "table");
    assert_eq!(children_kind, "table");
    assert_eq!(first_type, "number");
    assert!(ascending);
}

#[test]
fn player_currency_category_includes_discovered_and_account_wide() {
    let env = env_with_fixtures();
    let joined: String = env
        .eval(&format!(
            r#"
            local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}, true)
            return pc_joined(info.currencyTypes)
            "#
        ))
        .unwrap();
    assert_eq!(joined, CONTROLLED_WITH_ACCOUNT_WIDE);
}

#[test]
fn player_currency_category_defaults_to_including_account_wide() {
    let env = env_with_fixtures();
    let joined: String = env
        .eval(&format!(
            r#"
            local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID})
            return pc_joined(info.currencyTypes)
            "#
        ))
        .unwrap();
    assert_eq!(joined, CONTROLLED_WITH_ACCOUNT_WIDE);
}

#[test]
fn player_currency_category_false_excludes_undiscovered_account_wide() {
    let env = env_with_fixtures();
    let joined: String = env
        .eval(&format!(
            r#"
            local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}, false)
            return pc_joined(info.currencyTypes)
            "#
        ))
        .unwrap();
    assert_eq!(joined, CONTROLLED_WITHOUT_ACCOUNT_WIDE);
}

#[test]
fn player_currency_category_excludes_missing_and_non_csv_currencies() {
    let env = env_with_fixtures();
    let (missing_present, non_csv_present): (bool, bool) = env
        .eval(&format!(
            r#"
            local removed = {removed}
            local with_account_wide = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}, true)
            local without = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo({CONTROLLED_CATEGORY_ID}, false)
            return pc_contains(with_account_wide.currencyTypes, removed)
                or pc_contains(without.currencyTypes, removed),
                   pc_contains(with_account_wide.currencyTypes, 999998)
                or pc_contains(without.currencyTypes, 999998)
            "#,
            removed = if cfg!(feature = "client-retail") {
                301
            } else {
                3499
            }
        ))
        .unwrap();
    assert!(
        !missing_present,
        "CSV currency without a currency_info entry"
    );
    assert!(
        !non_csv_present,
        "discovered currency outside every CSV category"
    );
}

#[test]
fn player_currency_category_child_categories_are_direct_static_ids() {
    let env = env_with_fixtures();
    env.exec(CHILD_ASSERTIONS).unwrap();
}

#[test]
fn player_currency_category_miss_returns_nil_name_and_empty_arrays() {
    let env = env_with_fixtures();
    let (arity, rendered): (i32, String) = env
        .eval(
            r#"
            local arity = select('#', C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(999999))
            local info = C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(999999, false)
            return arity,
                   tostring(info.categoryName) .. "|"
                       .. pc_joined(info.currencyTypes) .. "|"
                       .. pc_joined(info.childCategories)
            "#,
        )
        .unwrap();
    assert_eq!(arity, 1);
    assert_eq!(rendered, "nil||");
}
