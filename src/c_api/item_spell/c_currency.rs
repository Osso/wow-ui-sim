#[cfg(test)]
use sim_items::c_api::item_spell::c_currency::CURRENCY_INFO_HASH_FIELDS;
pub(super) use sim_items::c_api::item_spell::c_currency::register_c_bank;
pub(super) use sim_items::c_api::item_spell::c_currency::register_c_currency_info;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn get_currency_info_returns_seeded_full_row() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (name, field_count): (String, i32) = env
            .eval(
                r#"
                local info = C_CurrencyInfo.GetCurrencyInfo(515)
                info.transferPercentage = nil -- Nilable; only some currencies have it.
                local count = 0
                for _ in pairs(info) do
                    count = count + 1
                end
                return info.name, count
                "#,
            )
            .expect("currency info should evaluate");

        assert_eq!(name, "Darkmoon Prize Ticket");
        assert_eq!(field_count, CURRENCY_INFO_HASH_FIELDS as i32);
    }

    // Native link builder (decomp Round 2 Q1.b, builds 70688 / 70668 / 70707):
    // `|cnIQ<n>:|Hcurrency:<id>:<amount>|h[<name>]|h|r`, named quality token,
    // payload amount always present, list getter passes a constant zero.
    // Wrath pins no generated documentation; the reader is unpublished there.
    // `mists_currency_list.rs` tests the Mists list.
    #[cfg(not(any(feature = "client-wrath", feature = "client-mists")))]
    #[test]
    fn currency_list_link_uses_the_native_quality_token_format() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (link, expected): (String, String) = env
            .eval(
                r#"
                local link, expected
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local info = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not info.isHeader and not link then
                        link = C_CurrencyInfo.GetCurrencyListLink(index)
                        expected = "|cnIQ" .. info.quality .. ":|Hcurrency:"
                            .. info.currencyTypesID .. ":0|h[" .. info.name .. "]|h|r"
                    end
                end
                return link, expected
                "#,
            )
            .expect("currency list link should evaluate");

        assert_eq!(link, expected);
    }

    // Native shared destination buffer (decomp Round 2 Q1.c): the builder is
    // zero-initialised once and never cleared, so an id that does not resolve
    // publishes the buffer itself. A header row carries id zero.
    // Wrath pins no generated documentation; the reader is unpublished there.
    // `mists_currency_list.rs` tests the Mists list.
    #[cfg(not(any(feature = "client-wrath", feature = "client-mists")))]
    #[test]
    fn currency_list_link_header_row_publishes_the_untouched_buffer() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (kind, link): (String, String) = env
            .eval(
                r#"
                local index
                for candidate = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    if C_CurrencyInfo.GetCurrencyListInfo(candidate).isHeader then
                        index = candidate
                        break
                    end
                end
                assert(index, "the displayed list holds a header row")
                local link = C_CurrencyInfo.GetCurrencyListLink(index)
                return type(link), link
                "#,
            )
            .expect("header row link should evaluate");

        assert_eq!(kind, "string", "the builder always publishes a cstring");
        assert_eq!(link, "", "the shared buffer starts empty, and is not nil");
    }

    // Wrath pins no generated documentation; the reader is unpublished there.
    // `mists_currency_list.rs` tests the Mists list.
    #[cfg(not(any(feature = "client-wrath", feature = "client-mists")))]
    #[test]
    fn currency_list_link_header_row_repeats_the_previous_link() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (header_link, previous): (String, String) = env
            .eval(
                r#"
                local headerIndex, rowIndex
                for candidate = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(candidate)
                    if row.isHeader then
                        headerIndex = headerIndex or candidate
                    elseif not rowIndex then
                        rowIndex = candidate
                    end
                end
                assert(headerIndex and rowIndex, "the list holds a header and a currency row")
                local previous = C_CurrencyInfo.GetCurrencyListLink(rowIndex)
                return C_CurrencyInfo.GetCurrencyListLink(headerIndex), previous
                "#,
            )
            .expect("header row link should evaluate");

        assert!(!previous.is_empty(), "a currency row builds a link");
        assert_eq!(header_link, previous, "the buffer keeps the last link");
    }

    // Native `GetCurrencyLink` forwards the optional amount, zero when absent
    // (decomp Round 2 Q1.a), to the same builder as the list getter.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn currency_link_forwards_the_amount_to_the_shared_builder() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (plain, with_amount, head, name): (String, String, String, String) = env
            .eval(
                r#"
                local info
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not row.isHeader then
                        info = row
                        break
                    end
                end
                assert(info, "the displayed list holds a currency row")
                return C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID),
                    C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID, 1847),
                    "|cnIQ" .. info.quality .. ":|Hcurrency:" .. info.currencyTypesID .. ":",
                    info.name
                "#,
            )
            .expect("currency link should evaluate");

        assert_eq!(plain, format!("{head}0|h[{name}]|h|r"));
        assert_eq!(with_amount, format!("{head}1847|h[{name}]|h|r"));
    }

    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn currency_link_reuses_the_shared_buffer_for_an_unknown_id() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (known, stale_kind, stale): (String, String, String) = env
            .eval(
                r#"
                local info
                for index = 1, C_CurrencyInfo.GetCurrencyListSize() do
                    local row = C_CurrencyInfo.GetCurrencyListInfo(index)
                    if not row.isHeader then
                        info = row
                        break
                    end
                end
                local known = C_CurrencyInfo.GetCurrencyLink(info.currencyTypesID)
                local stale = C_CurrencyInfo.GetCurrencyLink(999999)
                return known, type(stale), stale
                "#,
            )
            .expect("currency link should evaluate");

        assert!(!known.is_empty(), "a known id builds a link");
        assert_eq!(stale_kind, "string", "the builder publishes a cstring");
        assert_eq!(stale, known, "an unresolved id leaves the buffer untouched");
    }

    // Wrath pins no generated documentation; the reader is unpublished there.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn currency_list_link_returns_one_nil_past_the_list() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let (count, value_is_nil): (i32, bool) = env
            .eval(
                r#"
                local size = C_CurrencyInfo.GetCurrencyListSize()
                return select('#', C_CurrencyInfo.GetCurrencyListLink(size + 1)),
                    C_CurrencyInfo.GetCurrencyListLink(size + 1) == nil
                "#,
            )
            .expect("out-of-range link should evaluate");

        assert_eq!(count, 1, "the publisher emits nil for a null link");
        assert!(value_is_nil);
    }

    #[test]
    fn coin_helpers_can_be_aliased_by_deprecated_currency_script() {
        let env = WowLuaEnv::new().expect("env should initialize");
        let aliases_match: bool = env
            .eval(
                r#"
                GetCoinIcon = C_CurrencyInfo.GetCoinIcon
                GetCoinText = C_CurrencyInfo.GetCoinText
                return GetCoinIcon == C_CurrencyInfo.GetCoinIcon
                    and GetCoinText == C_CurrencyInfo.GetCoinText
                "#,
            )
            .expect("coin aliases should evaluate");

        assert!(aliases_match);
    }
}
