//! Tests of the explicitly inferred simulator comparison projection, not native formatting.
#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::item_tooltip::{ItemTooltipInput, ItemTooltipStat};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn supplied_tooltip_stats_follow_explicit_operands_and_optional_pair() {
    let env = WowLuaEnv::new().expect("Lua environment");
    for (id, level, amount) in [(211993, 571, 41), (221125, 437, 13), (211993, 500, 19)] {
        env.state().borrow_mut().item_tooltip_inputs.insert(
            (id, level),
            ItemTooltipInput {
                stats: vec![ItemTooltipStat {
                    label: "Stamina".to_owned(),
                    amount,
                }],
                ..Default::default()
            },
        );
    }
    env.exec(
        r##"
        A_Admin.EquipItem(1, 221125)
        local api = C_TooltipComparison
        local a = {hyperlink = "item:211993"}
        local b = {hyperlink = "item:221125"}
        local info = assert(api.GetItemComparisonInfo(a, "extra"))
        assert(select("#", api.GetItemComparisonInfo(a)) == 1)
        assert(info.method == Enum.TooltipComparisonMethod.Single)
        assert(info.item.hyperlink:find("item:221125", 1, true))
        assert(type(info.additionalItems) == "table" and #info.additionalItems == 0)
        local noLiveGuid = {guid = "Item-0-999-211993", hyperlink = a.hyperlink}
        assert(select("#", api.GetItemComparisonInfo(noLiveGuid)) == 0, "usable GUID takes precedence even if absent")
        local fallback = {guid = "invalid", hyperlink = a.hyperlink}
        assert(api.GetItemComparisonInfo(fallback).item.hyperlink == info.item.hyperlink)

        local function line(...)
            assert(select("#", api.GetItemComparisonDelta(...)) == 1)
            local rows = api.GetItemComparisonDelta(...)
            assert(#rows == 1 and type(rows[1]) == "string")
            return rows[1]
        end
        local forward, reverse = line(a,b), line(b,a)
        assert(forward ~= reverse, "Delta uses explicit equipped operand, not inventory")
        assert(line(a,b,nil,0) == forward and line(a,b,nil,"") == forward)
        local subtract = line(a,b,b,false)
        assert(line(a,b,b,nil) == subtract)
        local add = line(a,b,b,true)
        assert(add ~= subtract)
        for _, truthy in ipairs({0,"",{}}) do
            assert(line(a,b,b,truthy) == add)
        end
        assert(line({hyperlink=a.hyperlink, overrideItemLevel="500.9"}, b)
           == line({hyperlink=a.hyperlink, overrideItemLevel=500}, b))
        assert(line({hyperlink=a.hyperlink, overrideItemLevel=500}, b) ~= forward)
        for _, bad in ipairs({math.huge, 2147483648, {}, "invalid"}) do
            assert(line({hyperlink=a.hyperlink, overrideItemLevel=bad}, b) == forward)
        end
        assert(select("#", api.GetItemComparisonDelta(a,a)) == 1)
        assert(type(api.GetItemComparisonDelta(a,a)) == "table" and #api.GetItemComparisonDelta(a,a) == 0)
        "##,
    )
    .expect("simulator inference uses existing equipment and host-provided stats only");
}

/// Clean room answer 661, 15: the rows of stats and of a lost socket.
#[test]
fn client_stats_have_the_native_order_and_a_lost_socket_has_a_row() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_color_globals(&env);
    env.exec(
        r##"
        local plain = {hyperlink = "item:206448::::::::80:70:::"}
        local socketed = {hyperlink = "item:206448::::::::80:70:::1:523"}
        local function one(...)
            local rows = C_TooltipComparison.GetItemComparisonDelta(...)
            assert(#rows == 1, table.concat(rows, " / "))
            return rows[1]
        end
        local icon = "|TInterface\\ItemSocketingFrame\\UI-EmptySocket-Prismatic.blp:12|t  " .. EMPTY_SOCKET_PRISMATIC
        -- INCREASE_STAT_COLOR and DECREASE_STAT_COLOR of GlobalColor; the stock globals are not loaded here.
        local function row(color, sign)
            return TOOLTIP_ITEM_COMPARE_FORMAT:format(color, sign:byte(), "1", icon)
        end
        local lost, gained = one(plain, socketed), one(socketed, plain)
        assert(lost == row("ffff2020", "-"), lost)
        assert(gained == row("ff00ff00", "+"), gained)

        local higher = {hyperlink = plain.hyperlink, overrideItemLevel = 200}
        local text = table.concat(C_TooltipComparison.GetItemComparisonDelta(higher, plain), "\n")
        local last = 0
        for _, name in ipairs({ITEM_MOD_DAMAGE_PER_SECOND_SHORT, ITEM_MOD_STRENGTH_SHORT,
            ITEM_MOD_STAMINA_SHORT, ITEM_MOD_CRIT_RATING_SHORT, ITEM_MOD_HASTE_RATING_SHORT}) do
            local place = text:find(name, 1, true)
            assert(place and place > last, name .. " in " .. text)
            last = place
        end
        "##,
    )
    .expect("the rows of the client stats");
}

/// 4130 has 12 dodge rating, which Forever shows as 1.0%; 10659 has none.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_rating_of_forever_has_a_percent_row() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_color_globals(&env);
    env.exec(
        r##"
        local dodge, other = {hyperlink = "item:4130"}, {hyperlink = "item:10659"}
        local function has(color, sign, ...)
            local wanted = TOOLTIP_ITEM_COMPARE_FORMAT_PERCENTAGE:format(
                color:GenerateHexColor(), sign:byte(), "1.0", ITEM_MOD_DODGE_RATING_SHORT)
            local rows = C_TooltipComparison.GetItemComparisonDelta(...)
            assert(tContains(rows, wanted), wanted .. " in " .. table.concat(rows, " / "))
        end
        has(INCREASE_STAT_COLOR, "+", dodge, other)
        has(DECREASE_STAT_COLOR, "-", other, dodge)
        "##,
    )
    .expect("the percent rows");
}
