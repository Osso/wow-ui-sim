//! The stats of the client tables: `GetItemStats` and the tooltip of an item. See `docs/specs/item-values.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    Stats = GetItemStats or C_Item.GetItemStats
    Delta = GetItemStatDelta or C_Item.GetItemStatDelta
    function Check(actual, expected)
        assert(actual == expected, tostring(actual) .. " is not " .. tostring(expected))
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.publish_tooltip_getters_for_tests();
    env.exec(HELPERS).expect("install the helpers");
    env
}

#[test]
fn an_unknown_item_has_no_stats() {
    env()
        .exec(
            r#"
            Check(Stats("item:999999999"), nil)
            Check(Delta("item:19019", "item:999999999"), nil)
            "#,
        )
        .unwrap();
}

/// Clean room answer 661, 12.
#[test]
fn the_modern_clients_return_nothing_for_an_unknown_item() {
    let count = usize::from(!cfg!(modern_retail_api));
    env()
        .exec(&format!(
            r##"Check(select("#", Stats("item:999999999")), {count})"##
        ))
        .unwrap();
}

/// Clean room answer 661, 12: VERIFIED on Mists.
#[cfg(not(modern_retail_api))]
#[test]
fn a_supplied_table_gets_the_stats_and_keeps_its_other_entries() {
    env()
        .exec(
            r#"
            local mine = { other = 3, ITEM_MOD_AGILITY_SHORT = 99 }
            Check(GetItemStats("item:19019", mine), mine)
            Check(mine.other, 3)
            Check(mine.ITEM_MOD_AGILITY_SHORT, 5)
            assert(GetItemStats("item:19019", nil) ~= mine)
            local ok, message = pcall(GetItemStats, "item:19019", 1)
            Check(ok, false)
            assert(message:find("Usage: GetItemStats(itemLink[, statTable])", 1, true), message)
            "#,
        )
        .unwrap();
}

#[test]
fn only_the_modern_clients_have_the_functions_in_the_namespace() {
    let is_modern = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    env()
        .exec(&format!(
            r#"
            local modern = {is_modern}
            Check(C_Item.GetItemStats ~= nil, modern)
            Check(C_Item.GetItemStatDelta ~= nil, modern)
            Check(GetItemStats ~= nil, not modern)
            "#
        ))
        .unwrap();
}

/// The row of Thunderfury. Retail and PTR calculate other numbers.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn an_item_has_the_stats_of_its_row_in_the_function_and_the_tooltip() {
    env()
        .exec(
            r#"
            local stats = Stats("item:19019")
            Check(stats.ITEM_MOD_AGILITY_SHORT, 5)
            Check(stats.ITEM_MOD_STAMINA_SHORT, 8)
            Check(stats.RESISTANCE2_NAME, 8)
            Check(stats.RESISTANCE3_NAME, 9)
            assert(stats.ITEM_MOD_DAMAGE_PER_SECOND_SHORT > 30, stats.ITEM_MOD_DAMAGE_PER_SECOND_SHORT)
            Check(next(Delta("item:19019", "item:19019")), nil)
            Check(Delta("item:19019", "item:6948").ITEM_MOD_AGILITY_SHORT, 5)

            local lines = {}
            for _, line in ipairs(C_TooltipInfo.GetItemByID(19019).lines) do
                lines[#lines + 1] = line.leftText
            end
            local text = table.concat(lines, "\n")
            local order = "+5 Agility\n+8 Stamina\n+8 Fire Resistance\n+9 Nature Resistance"
            assert(text:find(order, 1, true), text)
            "#,
        )
        .unwrap();
}

/// Bonus list 523 is one prismatic socket.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_bonus_list_adds_a_socket() {
    env()
        .exec(
            r#"
            local plain = Stats("item:206448::::::::80:70:::")
            local socketed = Stats("item:206448::::::::80:70:::1:523")
            assert(plain.ITEM_MOD_STRENGTH_SHORT > 0 and plain.ITEM_MOD_STAMINA_SHORT > 0)
            Check(plain.EMPTY_SOCKET_PRISMATIC, nil)
            Check(socketed.EMPTY_SOCKET_PRISMATIC, 1)
            "#,
        )
        .unwrap();
}

/// INFERRED from the other clients.
#[cfg(feature = "client-wrath")]
#[test]
fn only_a_tooltip_has_tooltip_methods() {
    env()
        .exec(
            r#"
            local frame, button = CreateFrame("Frame"), CreateFrame("Button")
            local tooltip = CreateFrame("GameTooltip", "StatsTestTooltip", nil, "GameTooltipTemplate")
            for _, name in ipairs({ "SetOwner", "SetHyperlink", "SetUnitBuff", "AddLine", "NumLines" }) do
                Check(frame[name], nil)
                Check(button[name], nil)
                Check(type(tooltip[name]), "function")
            end
            "#,
        )
        .unwrap();
}
