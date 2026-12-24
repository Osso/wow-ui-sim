//! `GetItemInfo` separates items from other names. See `docs/specs/classic-item-catalog.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn only_a_text_that_names_an_item_gives_item_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- `pairs` skips the global on a client without it.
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
        assert(C_Item.GetItemInfo(99999999) == "Unknown")
        assert(C_Item.GetItemInfo("item:99999999") == "Unknown")
        "#,
    )
    .unwrap();
}
