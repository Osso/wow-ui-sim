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

#[cfg(not(feature = "client-anniversary"))]
const ITEM_EVENTS: &str = r##"
    received = {}
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("GET_ITEM_INFO_RECEIVED")
    watcher:RegisterEvent("ITEM_DATA_LOAD_RESULT")
    watcher:SetScript("OnEvent", function(_, event, item, success)
        received[#received + 1] = event .. ":" .. item .. ":" .. tostring(success)
        -- The auction house and other original panels query again here.
        C_Item.GetItemInfo(item)
    end)
"##;

/// Clean room answer 113, items 9 and 14.
#[cfg(not(feature = "client-anniversary"))]
#[test]
fn an_unknown_item_id_gives_no_values_and_one_failure_event() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(ITEM_EVENTS).unwrap();
    env.exec(
        r#"
        for _, item in ipairs({ 99999999, "item:99999999", 0 }) do
            assert(select('#', C_Item.GetItemInfo(item)) == 0, item)
        end
        assert(C_Item.GetItemInfo(6948) == "Hearthstone")
        assert(#received == 0, "the event comes after the call")
        "#,
    )
    .unwrap();
    for _ in 0..3 {
        env.process_timers().unwrap();
    }
    let received: String = env.eval("return table.concat(received, ',')").unwrap();
    // UNKNOWN on Wrath: no event there.
    let expected = if cfg!(feature = "client-wrath") {
        ""
    } else {
        "GET_ITEM_INFO_RECEIVED:99999999:false"
    };
    assert_eq!(received, expected);
}
