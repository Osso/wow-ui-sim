//! `C_CurrencyInfo.GetCurrencyListInfo` and `GetBackpackCurrencyInfo` rows. Mists has
//! only the legacy globals; `mists_currency_list.rs` tests those.
#![cfg(not(feature = "client-mists"))]

use crate::currency_info_probes::{FIRST_WATCHED_ID, env};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const SHARED_CURRENCY_MEMBERSHIP: &str = r#"
        assert(C_CurrencyInfo.GetCurrencyListSize() == 19)
        local header = C_CurrencyInfo.GetCurrencyListInfo(1)
        assert(header.currencyTypesID == 0)
        assert(header.name == "The War Within")
        assert(header.quantity == 0 and header.maxQuantity == 0)
        assert(header.iconFileID == 0 and header.quality == 0)
        assert(header.isHeader == true and header.isHeaderExpanded == true)
        assert(header.isShowInBackpack == false)

        local listed = C_CurrencyInfo.GetCurrencyListInfo(6)
        assert(listed.currencyTypesID == 3089)
        assert(listed.name == "Resonance Crystals" and listed.quantity == 620)
        assert(listed.maxQuantity == 4000)
        assert(listed.iconFileID == 3528287 and listed.quality == 3)
        assert(listed.isHeader == false and listed.isHeaderExpanded == false)
        assert(listed.isShowInBackpack == true)
        local watched = C_CurrencyInfo.GetBackpackCurrencyInfo(2)
        assert(watched.currencyTypesID == 3089)
        assert(watched.name == "Resonance Crystals" and watched.quantity == 620)
        assert(watched.iconFileID == 3528287)
        assert(C_CurrencyInfo.GetBackpackCurrencyInfo(3).currencyTypesID == 1792)

        for _, index in ipairs({0, 20}) do
            assert(select('#', C_CurrencyInfo.GetCurrencyListInfo(index)) == 1)
            assert(C_CurrencyInfo.GetCurrencyListInfo(index) == nil)
        end
        for _, index in ipairs({0, 4}) do
            assert(select('#', C_CurrencyInfo.GetBackpackCurrencyInfo(index)) == 0)
        end
        "#;

fn assert_currency_membership_preserved(env: &WowLuaEnv) {
    if cfg!(feature = "client-wowforever") {
        assert_forever_currency_membership_preserved(env);
        return;
    }
    env.eval::<()>(SHARED_CURRENCY_MEMBERSHIP).unwrap();
}

fn assert_forever_currency_membership_preserved(env: &WowLuaEnv) {
    env.exec(r#"
        local C = C_CurrencyInfo
        assert(C.GetCurrencyListSize() == 9)
        local header = C.GetCurrencyListInfo(1)
        assert(header.currencyTypesID == 0 and header.name == 'Miscellaneous')
        assert(header.quantity == 0 and header.maxQuantity == 0)
        assert(header.iconFileID == 0 and header.quality == 0)
        assert(header.isHeader and header.isHeaderExpanded and not header.isShowInBackpack)
        local listed = C.GetCurrencyListInfo(9)
        assert(listed.currencyTypesID == 3402 and listed.name == "Merchant's Favor")
        assert(listed.quantity == 2 and listed.maxQuantity == 0)
        assert(listed.iconFileID == 135725 and listed.quality == 2)
        assert(not listed.isHeader and not listed.isHeaderExpanded and listed.isShowInBackpack)
        local watched = C.GetBackpackCurrencyInfo(2)
        assert(watched.currencyTypesID == 3402 and watched.name == "Merchant's Favor")
        assert(watched.quantity == 2 and watched.iconFileID == 135725)
        for _, index in ipairs({0,10}) do
            assert(select('#',C.GetCurrencyListInfo(index)) == 1 and C.GetCurrencyListInfo(index) == nil)
        end
        for _, index in ipairs({0,3}) do
            assert(select('#',C.GetBackpackCurrencyInfo(index)) == 0)
        end
    "#).unwrap();
}

fn update_watched_currency(env: &WowLuaEnv, row: (&str, i32, i32, u32, i32)) {
    let mut state = env.state().borrow_mut();
    let info = state.currency_info.get_mut(&FIRST_WATCHED_ID).unwrap();
    let (name, quantity, max_quantity, icon, quality) = row;
    info.name = name.into();
    info.quantity = quantity;
    info.max_quantity = max_quantity;
    info.icon_file_id = icon;
    info.quality = quality;
}

#[test]
fn get_currency_list_info_reflects_successive_existing_currency_updates() {
    let env = env();
    for (name, quantity, max_quantity, icon, quality) in [
        ("Updated watched currency", 73, 250, 134400, 4),
        ("Revised watched currency", 0, 0, 134401, 0),
    ] {
        update_watched_currency(&env, (name, quantity, max_quantity, icon, quality));
        let actual = query_watched_list_display(&env);
        assert_eq!(
            actual,
            (
                name.into(),
                quantity,
                max_quantity,
                i64::from(icon),
                quality
            )
        );
        assert_currency_membership_preserved(&env);
    }
}

// Forever's modeled list now includes the modern identity and weekly/transfer fields.
const WATCHED_LIST_DISPLAY: &str = r#"
    local modern, expectedCount, retail = ...
    local listed = C_CurrencyInfo.GetCurrencyListInfo(2)
    assert(listed.currencyTypesID == FirstWatchedID)
    if modern then assert(listed.currencyID == FirstWatchedID) end
    assert(listed.isHeader == false)
    assert(listed.isHeaderExpanded == false)
    assert(listed.isShowInBackpack == true)
    local fieldCount = 0
    for _ in pairs(listed) do fieldCount = fieldCount + 1 end
    assert(fieldCount == expectedCount, 'unexpected list field count: '..fieldCount)
    local detail = C_CurrencyInfo.GetCurrencyInfo(FirstWatchedID)
    assert(detail.currencyID == FirstWatchedID)
    if retail then
        -- CurrencyInfoDocumentation.lua:297-310,705-707 declares these fields.
        assert(type(listed.isAccountWide) == 'boolean' and listed.isAccountWide == detail.isAccountWide)
        assert(type(listed.isAccountTransferable) == 'boolean' and listed.isAccountTransferable == detail.isAccountTransferable)
        assert(listed.transferPercentage == detail.transferPercentage)
    end
    assert(listed.name == detail.name)
    assert(listed.quantity == detail.quantity)
    assert(listed.maxQuantity == detail.maxQuantity)
    assert(listed.iconFileID == detail.iconFileID)
    assert(listed.quality == detail.quality)
    return listed.name, listed.quantity, listed.maxQuantity, listed.iconFileID, listed.quality
"#;

fn query_watched_list_display(env: &WowLuaEnv) -> (String, i32, i32, i64, i32) {
    let (modern, expected_count) = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => (true, 15),
        ClientProfile::WowForever => (true, 20),
        _ => (false, 9),
    };
    env.eval(&format!(
        "local query = function(...) {WATCHED_LIST_DISPLAY} end; return query({modern}, {expected_count}, {})",
        matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
    ))
    .unwrap()
}

const WATCHED_BACKPACK_PROJECTION: &str = r#"
                local watched = C_CurrencyInfo.GetBackpackCurrencyInfo(1)
                assert(watched.currencyTypesID == FirstWatchedID)
                assert(watched.maxQuantity == nil and watched.quality == nil)
                assert(watched.isHeader == nil and watched.isHeaderExpanded == nil)
                assert(watched.isShowInBackpack == nil and watched.currencyID == nil)
                local fieldCount = 0
                for _ in pairs(watched) do fieldCount = fieldCount + 1 end
                assert(fieldCount == 4)
                local detail = C_CurrencyInfo.GetCurrencyInfo(FirstWatchedID)
                assert(detail.currencyID == FirstWatchedID)
                assert(watched.name == detail.name)
                assert(watched.quantity == detail.quantity)
                assert(watched.iconFileID == detail.iconFileID)
                return watched.name, watched.quantity, watched.iconFileID,
                       detail.maxQuantity, detail.quality
                "#;

#[test]
fn get_backpack_currency_info_reflects_successive_existing_currency_updates() {
    let env = env();
    for (name, quantity, max_quantity, icon, quality) in [
        ("Updated watched currency", 73, 250, 134400, 4),
        ("Revised watched currency", 0, 0, 134401, 0),
    ] {
        update_watched_currency(&env, (name, quantity, max_quantity, icon, quality));
        let actual: (String, i32, i64, i32, i32) = env.eval(WATCHED_BACKPACK_PROJECTION).unwrap();
        assert_eq!(
            actual,
            (
                name.into(),
                quantity,
                i64::from(icon),
                max_quantity,
                quality
            )
        );
        assert_currency_membership_preserved(&env);
    }
}

#[test]
fn get_currency_list_info_returns_nil_when_existing_currency_row_is_removed() {
    let env = env();
    assert!(
        env.state()
            .borrow_mut()
            .currency_info
            .remove(&FIRST_WATCHED_ID)
            .is_some()
    );
    env.eval::<()>(
        r#"
        assert(select('#', C_CurrencyInfo.GetCurrencyListInfo(2)) == 1)
        assert(C_CurrencyInfo.GetCurrencyListInfo(2) == nil)
        assert(select('#', C_CurrencyInfo.GetCurrencyInfo(FirstWatchedID)) == 0)
        "#,
    )
    .unwrap();
    assert_currency_membership_preserved(&env);
}

#[test]
fn get_backpack_currency_info_returns_nothing_when_existing_currency_row_is_removed() {
    let env = env();
    assert!(
        env.state()
            .borrow_mut()
            .currency_info
            .remove(&FIRST_WATCHED_ID)
            .is_some()
    );
    env.eval::<()>(
        r#"
        assert(select('#', C_CurrencyInfo.GetBackpackCurrencyInfo(1)) == 0)
        assert(C_CurrencyInfo.GetBackpackCurrencyInfo(1) == nil)
        assert(select('#', C_CurrencyInfo.GetCurrencyInfo(FirstWatchedID)) == 0)
        "#,
    )
    .unwrap();
    assert_currency_membership_preserved(&env);
}

#[test]
fn get_currency_list_link_matches_the_displayed_row() {
    // Pinned declarations: CurrencyInfoDocumentation.lua:312-326 (Retail, PTR,
    // Forever) and 117-128 (Mists, Era, Anniversary). Original consumers read the
    // link and match `currency:<id>` out of it:
    // Blizzard_PTRFeedback/Blizzard_PTRFeedback_Tooltips.lua:44 (Mists cache) and
    // :180 (Retail cache).
    // Native builder (decomp Round 2 Q1.b, builds 70688 / 70668 / 70707).
    if ACTIVE == ClientProfile::Wrath {
        return;
    }
    let env = env();
    let (link, expected, past_the_list, header_kind): (String, String, i32, String) = env
        .eval(
            r#"
            local size = C_CurrencyInfo.GetCurrencyListSize()
            assert(size > 0, "the currency list holds rows")
            local index, info, headerIndex
            for candidate = 1, size do
                local row = C_CurrencyInfo.GetCurrencyListInfo(candidate)
                if row and row.isHeader then
                    headerIndex = headerIndex or candidate
                elseif row and not index then
                    index, info = candidate, row
                end
            end
            assert(index, "a currency row")
            local link = C_CurrencyInfo.GetCurrencyListLink(index)
            local consumerID = tonumber(string.match(link, "currency:(%d+)"))
            assert(consumerID == info.currencyTypesID,
                "the consumer extracts the row currency id")
            return link,
                "|cnIQ" .. info.quality .. ":|Hcurrency:" .. info.currencyTypesID
                    .. ":0|h[" .. info.name .. "]|h|r",
                select('#', C_CurrencyInfo.GetCurrencyListLink(size + 1)),
                headerIndex ~= nil
                    and type(C_CurrencyInfo.GetCurrencyListLink(headerIndex))
                    or "no-header-row"
            "#,
        )
        .expect("the currency list link should be readable on this profile");

    assert_eq!(link, expected);
    assert_eq!(past_the_list, 1, "the publisher emits nil for a null link");
    assert_eq!(
        header_kind, "string",
        "a header row publishes the link buffer"
    );
}
