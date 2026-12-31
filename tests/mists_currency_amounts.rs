//! Shown and stored amounts of Mists currencies. Clean room answer 110: currencies
//! with record flag 8 are stored in hundredths.
#![cfg(feature = "client-mists")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::CurrencyInfo;

const CONQUEST: i32 = 390;
const JUSTICE: i32 = 395;
/// A currency without record flag 8.
const DARKMOON_TICKET: i32 = 515;

fn update(env: &WowLuaEnv, id: i32, change: impl FnOnce(&mut CurrencyInfo)) {
    change(env.state().borrow_mut().currency_info.get_mut(&id).unwrap());
}

/// The tooltip lines without color codes.
fn tooltip_lines(env: &WowLuaEnv, id: i32) -> Vec<String> {
    let text: String = env
        .eval(&format!(
            r#"
            local lines = {{}}
            for _, line in ipairs(C_TooltipInfo.GetCurrencyByID({id}).lines) do
                lines[#lines + 1] = line.leftText:gsub("|c%x%x%x%x%x%x%x%x", ""):gsub("|r", "")
            end
            return table.concat(lines, "\n")
            "#
        ))
        .unwrap();
    text.lines().map(str::to_owned).collect()
}

#[test]
fn a_scaled_count_is_truncated_toward_zero() {
    let env = WowLuaEnv::new().unwrap();
    for (stored, shown) in [(199, 1), (99, 0), (125_000, 1250)] {
        update(&env, JUSTICE, |info| info.quantity = stored);
        env.exec(&format!(
            r#"
            local direct = C_CurrencyInfo.GetCurrencyInfo({JUSTICE})
            local linked = C_CurrencyInfo.GetCurrencyInfoFromLink("|Hcurrency:{JUSTICE}:0|h[x]|h")
            assert(direct.quantity == {shown}, direct.quantity)
            assert(linked.quantity == {shown}, linked.quantity)
            assert(select(6, GetCurrencyListInfo(8)) == {shown})
            assert(select(2, GetBackpackCurrencyInfo(3)) == {shown})
            "#
        ))
        .unwrap();
    }
}

#[test]
fn the_record_divides_the_maxima_and_the_total_but_not_the_earned_week() {
    let env = WowLuaEnv::new().unwrap();
    for id in [JUSTICE, DARKMOON_TICKET] {
        update(&env, id, |info| {
            info.max_quantity = 400_000;
            info.max_weekly_quantity = 100_000;
            info.quantity_earned_this_week = 25_000;
            info.total_earned = 70_050;
        });
    }
    env.exec(&format!(
        r#"
        local function check(id, maximum, weekly, week, total)
            local info = C_CurrencyInfo.GetCurrencyInfo(id)
            assert(info.maxQuantity == maximum, info.maxQuantity)
            assert(info.maxWeeklyQuantity == weekly, info.maxWeeklyQuantity)
            assert(info.quantityEarnedThisWeek == week, info.quantityEarnedThisWeek)
            assert(info.totalEarned == total, info.totalEarned)
        end
        check({JUSTICE}, 4000, 1000, 25000, 700)
        check({DARKMOON_TICKET}, 400000, 100000, 25000, 70050)
        local row = {{GetCurrencyListInfo(8)}}
        assert(row[8] == 400000 and row[10] == 25000, "legacy maximum and week are stored")
        "#
    ))
    .unwrap();
}

#[test]
fn the_tooltip_shows_the_divided_amount_and_maximum() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    assert_eq!(
        tooltip_lines(&env, JUSTICE),
        ["Justice Points", "Total Maximum: 1250/4000"]
    );
    update(&env, JUSTICE, |info| {
        info.max_weekly_quantity = 100_000;
        info.quantity_earned_this_week = 25_000;
        info.season_quantity = 90_000;
    });
    assert_eq!(
        tooltip_lines(&env, JUSTICE),
        [
            "Justice Points",
            "Weekly Maximum: 250/1000",
            "Total Maximum: 1250/4000",
            "Season Total Earned: 900",
        ]
    );
}

#[test]
fn a_maximum_on_earned_points_has_a_total_line_and_no_season_line() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    update(&env, CONQUEST, |info| {
        info.discovered = true;
        info.use_total_earned_for_max_qty = true;
        info.quantity = 50_000;
        info.total_earned = 120_000;
        info.max_quantity = 200_000;
        info.season_quantity = 120_000;
    });
    assert_eq!(
        tooltip_lines(&env, CONQUEST)[1..],
        ["Total: 500", "Total Maximum: 1200/2000"]
    );
    update(&env, CONQUEST, |info| info.max_quantity = 0);
    assert_eq!(
        tooltip_lines(&env, CONQUEST)[1..],
        ["Season Total Earned: 1200"]
    );
    update(&env, CONQUEST, |info| info.season_quantity = 0);
    assert_eq!(tooltip_lines(&env, CONQUEST)[1..], ["Total: 1200"]);
}

#[test]
fn a_currency_without_an_entry_has_no_amount_lines() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    update(&env, JUSTICE, |info| info.discovered = false);
    assert_eq!(tooltip_lines(&env, JUSTICE), ["Justice Points"]);
}

/// The amounts of the total line and their color. The tooltip data of Mists gives the
/// color markup of a line as `leftColorSegments`.
fn total_cap_amounts(env: &WowLuaEnv) -> (String, String) {
    crate::common::load_color_globals(env);
    env.eval(&format!(
        r#"
        local segments = C_TooltipInfo.GetCurrencyByID({JUSTICE}).lines[2].leftColorSegments
        local amounts = segments[#segments]
        return amounts.text, amounts.color:GenerateHexColor()
        "#
    ))
    .unwrap()
}

#[test]
fn the_total_cap_line_is_highlight_below_the_maximum_and_error_at_it() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    assert_eq!(
        total_cap_amounts(&env),
        ("1250/4000".into(), "ffffffff".into())
    );
    update(&env, JUSTICE, |info| info.quantity = info.max_quantity);
    assert_eq!(
        total_cap_amounts(&env),
        ("4000/4000".into(), "ffff2020".into())
    );
}
