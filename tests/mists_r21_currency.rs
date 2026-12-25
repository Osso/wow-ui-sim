#![cfg(feature = "client-mists")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

const WATCH_FOUR: &str = r#"
    R21CurrencyRows = {}
    for i = 1, GetCurrencyListSize() do
        local _, header = GetCurrencyListInfo(i)
        if not header then
            SetCurrencyBackpack(i, 0)
            R21CurrencyRows[#R21CurrencyRows + 1] = i
        end
    end
    assert(#R21CurrencyRows >= 4, 'fixture must exceed UI limit')
    for i = 1, 4 do SetCurrencyBackpack(R21CurrencyRows[i], i) end
"#;

#[test]
fn mists_r21_currency_watch_flags_have_no_native_three_slot_cap() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(WATCH_FOUR).unwrap();
    env.exec(r#"
        for i = 1, 4 do
            local list = {GetCurrencyListInfo(R21CurrencyRows[i])}
            local watched = {GetBackpackCurrencyInfo(tostring(i))}
            assert(select('#', GetBackpackCurrencyInfo(i)) == 4)
            assert(watched[1] == list[1] and watched[2] == list[6])
            assert(watched[3] == list[7] and watched[4] == list[12])
            assert(list[5] == true, 'list publishes changed watch flag')
        end
        for _, index in ipairs({0, -1, 5, 999}) do
            assert(select('#', GetBackpackCurrencyInfo(index)) == 4, 'empty slot has four nils')
            local a, b, c, d = GetBackpackCurrencyInfo(index)
            assert(a == nil and b == nil and c == nil and d == nil)
        end
        SetCurrencyBackpack(R21CurrencyRows[2], 0)
        assert(select(4, GetBackpackCurrencyInfo(2)) == select(12, GetCurrencyListInfo(R21CurrencyRows[3])))
        assert(GetBackpackCurrencyInfo(4) == nil, 'removal rebuilds watched list')
        SetCurrencyBackpack(R21CurrencyRows[2], -2)
        assert(GetBackpackCurrencyInfo(4) ~= nil, 'nonzero numeric enable')
    "#).unwrap();
}

#[test]
fn mists_r21_watch_membership_survives_currency_info_refresh() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("SetCurrencyBackpack(2, 1)").unwrap();
    {
        let mut state = env.state().borrow_mut();
        let info = state.currency_info.get_mut(&738).unwrap();
        info.name = "Updated Lesser Charm".into();
        info.is_show_in_backpack = false;
    }

    let actual: (bool, i32, i32) = env
        .eval(
            r#"
            local listed = {GetCurrencyListInfo(2)}
            local _, _, _, watchedId = GetBackpackCurrencyInfo(1)
            return listed[5], listed[12], watchedId
            "#,
        )
        .unwrap();
    assert_eq!(actual, (true, 738, 738));
}

#[test]
fn mists_r21_currency_original_backpack_ui_observes_watch_changes() {
    with_blizzard_addon_startup_shape(
        &["Blizzard_UIPanels_Game", "Blizzard_TokenUI"],
        &[],
        |env, _| {
            env.exec(
                r#"
                local source = debug.getinfo(BackpackTokenFrame_Update, 'S').source:gsub('\\', '/')
                assert(source:find('Blizzard_TokenUI/Cata/Blizzard_TokenUI.lua', 1, true), source)
            "#,
            )
            .unwrap();
            env.exec(WATCH_FOUR).unwrap();
            env.exec(r#"
                BackpackTokenFrame_Update()
                assert(MAX_WATCHED_TOKENS == 3 and GetBackpackCurrencyInfo(4) ~= nil)
                for i = 1, 3 do
                    local button = _G['BackpackTokenFrameToken' .. i]
                    local name, count, icon, id = GetBackpackCurrencyInfo(i)
                    assert(
                        name and button:IsShown() and button.currencyID == id,
                        'slot ' .. i .. ': name=' .. tostring(name) ..
                            ' shown=' .. tostring(button:IsShown()) ..
                            ' currencyID=' .. tostring(button.currencyID) .. ' id=' .. tostring(id)
                    )
                    assert(button.icon:GetTexture() == icon, 'slot ' .. i .. ' icon mismatch')
                    assert(
                        button.count:GetText() == (count <= 99999 and tostring(count) or '*'),
                        'slot ' .. i .. ' count mismatch'
                    )
                end
                local oldFirst = BackpackTokenFrameToken1.currencyID
                SetCurrencyBackpack(R21CurrencyRows[1], 0)
                BackpackTokenFrame_Update()
                assert(BackpackTokenFrameToken1.currencyID ~= oldFirst, 'UI updates after unwatch')
                assert(BackpackTokenFrameToken3.currencyID == select(12, GetCurrencyListInfo(R21CurrencyRows[4])))
            "#).unwrap();
        },
    );
}

#[test]
fn legacy_currency_rows_have_the_native_result_shape() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        let info = state.currency_info.get_mut(&738).unwrap();
        info.icon_file_id = 0;
        info.max_weekly_quantity = 1000;
        info.quantity_earned_this_week = 250;
        info.is_tradeable = true;
    }
    env.exec(
        r#"
        local header = {GetCurrencyListInfo(1)}
        assert(select('#', GetCurrencyListInfo(1)) == 5, 'header without a currency')
        assert(header[2] == true and header[3] == true and header[4] == false and header[5] == false)
        local row = {GetCurrencyListInfo(2)}
        assert(row[7] == nil and row[9] == true and row[10] == 250)
        assert(row[11] == true and row[12] == 738)
        assert(select(9, GetCurrencyListInfo(3)) == false, 'no weekly maximum')
        for _, index in ipairs({0, -1, GetCurrencyListSize() + 1}) do
            assert(select('#', GetCurrencyListInfo(index)) == 0, index)
        end
        assert(not pcall(GetCurrencyListInfo) and not pcall(GetCurrencyListInfo, {}))
        local name, _, icon, id = GetBackpackCurrencyInfo(1)
        assert(name == 'Lesser Charm of Good Fortune' and icon == nil and id == 738)
        "#,
    )
    .unwrap();
}

/// Justice Points have record flag 8. The legacy getters divide the count only;
/// `C_CurrencyInfo` divides the maximum too. Clean room answers 104 and 110.
#[test]
fn legacy_getters_divide_the_count_of_a_scaled_currency_by_100() {
    let env = WowLuaEnv::new().unwrap();
    let (stored, maximum) = {
        let state = env.state().borrow();
        let justice = &state.currency_info[&395];
        (justice.quantity, justice.max_quantity)
    };
    assert_eq!((stored, maximum), (125_000, 400_000));
    env.exec(
        r#"
        local row = {GetCurrencyListInfo(8)}
        assert(row[1] == 'Justice Points' and row[12] == 395)
        assert(row[6] == 1250 and row[8] == 400000)
        assert(C_CurrencyInfo.GetCurrencyListInfo == nil)
        assert(C_CurrencyInfo.GetBackpackCurrencyInfo == nil)
        local name, count, icon, id = GetBackpackCurrencyInfo(3)
        assert(name == 'Justice Points' and count == 1250 and icon == 463446 and id == 395)
        "#,
    )
    .unwrap();
}

#[test]
fn the_currency_list_holds_mists_currencies_only() {
    let env = WowLuaEnv::new().unwrap();
    let rows: String = env
        .eval(
            r#"
            local rows = {}
            for index = 1, GetCurrencyListSize() do
                local name, isHeader = GetCurrencyListInfo(index)
                rows[index] = (isHeader and '# ' or '') .. name
            end
            return table.concat(rows, '\n')
            "#,
        )
        .unwrap();
    assert_eq!(
        rows.lines().collect::<Vec<_>>(),
        [
            "# Mists of Pandaria",
            "Lesser Charm of Good Fortune",
            "Elder Charm of Good Fortune",
            "Mogu Rune of Fate",
            "Warforged Seal",
            "Timeless Coin",
            "# Dungeon and Raid",
            "Justice Points",
            "Valor Points",
            "# Player vs. Player",
            "Honor Points",
            "Conquest Points",
            "# Miscellaneous",
            "Ironpaw Token",
            "Darkmoon Prize Ticket",
            "Champion's Seal",
        ]
    );
    let valorstones: bool = env
        .eval("return C_CurrencyInfo.GetCurrencyInfo(2245) == nil")
        .unwrap();
    assert!(
        valorstones,
        "The War Within currencies do not exist on Mists"
    );
}
