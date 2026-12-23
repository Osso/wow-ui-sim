//! `GetItemInfo` separates items from other names. See `docs/specs/classic-item-catalog.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn only_a_text_that_names_an_item_gives_item_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for label, query in pairs({ global = GetItemInfo, namespace = C_Item.GetItemInfo }) do
            local _, link = query(6948)
            assert(link, label)
            for _, item in ipairs({ "Hearthstone", "hearthstone", "item:6948", link }) do
                assert(query(item) == "Hearthstone", label .. " " .. item)
            end
            for _, text in ipairs({ "Flash of Light", "No Such Item", "" }) do
                assert(select('#', query(text)) == 0, label .. " " .. text)
            end
        end
        "#,
    )
    .unwrap();
}

/// The simulator has no row for each ID: this placeholder is a gap in the spec.
#[test]
fn an_item_id_without_a_row_keeps_the_placeholder() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(GetItemInfo(99999999) == "Unknown")
        assert(GetItemInfo("item:99999999") == "Unknown")
        "#,
    )
    .unwrap();
}
