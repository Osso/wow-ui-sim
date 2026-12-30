//! `C_CurrencyInfo.GetCoinTextureString`, `GetCoinText` and `GetCoinIcon` (clean-room 507).

use wow_ui_sim::lua_api::WowLuaEnv;

fn check(script: &str) {
    let env = WowLuaEnv::new().expect("env");
    env.exec(script).expect("coin check");
}

#[test]
fn coin_texture_text_shows_each_nonzero_part_with_the_font_height() {
    check(
        r#"
        local function coin(count, metal, height)
            return ("%d|TInterface\\MoneyFrame\\UI-%sIcon:%d:%d:2:0|t"):format(count, metal, height, height)
        end
        local get = C_CurrencyInfo.GetCoinTextureString
        local function same(want, ...)
            local got = get(...)
            assert(got == want, got:gsub("|", "||"))
        end
        same(coin(123, "Gold", 14) .. " " .. coin(45, "Silver", 14) .. " " .. coin(67, "Copper", 14), 1234567)
        same(coin(50, "Gold", 14) .. " " .. coin(50, "Copper", 14), 500050, nil)
        same(coin(1, "Gold", 12), 10000, 12.5)
        same(coin(5, "Copper", -3), 5.9, -3)
        same(coin(0, "Copper", 0), 0, 0)
        same(coin(0, "Copper", 14), 2 ^ 31 * 10000)
        "#,
    );
}

#[test]
fn coin_text_uses_the_words_of_the_live_globals() {
    check(
        r#"
        local get = C_CurrencyInfo.GetCoinText
        assert(get(1234567) == "123 Gold, 45 Silver, 67 Copper", get(1234567))
        assert(get(10005, "") == "1 Gold5 Copper", get(10005, ""))
        assert(get(0) == "")
        GOLD_AMOUNT = "%d Or"
        assert(get(20000) == "2 Or", get(20000))
        GOLD_AMOUNT_TEXTURE = "%d[%d/%d]"
        assert(C_CurrencyInfo.GetCoinTextureString(20000, 9) == "2[9/9]")
        "#,
    );
}

#[test]
fn coin_icon_has_six_steps() {
    check(
        r#"
        local steps = {
            {0, 133788}, {9, 133788}, {10, 133789}, {99, 133789}, {100, 133786}, {999, 133786},
            {1000, 133787}, {9999, 133787}, {10000, 133784}, {99999, 133784}, {100000, 133785},
            {2 ^ 53 - 1, 133785},
        }
        for _, step in ipairs(steps) do
            local icon = C_CurrencyInfo.GetCoinIcon(step[1])
            assert(icon == step[2], step[1] .. " gave " .. tostring(icon))
        end
        "#,
    );
}

#[test]
fn an_amount_out_of_range_is_an_argument_error() {
    check(
        r#"
        for _, name in ipairs({"GetCoinIcon", "GetCoinText", "GetCoinTextureString"}) do
            local get = C_CurrencyInfo[name]
            for _, amount in ipairs({-12345, -0.5, 2 ^ 53}) do
                local ok, message = pcall(get, amount)
                assert(not ok and message:find("bad argument #1 to '" .. name .. "'", 1, true), tostring(message))
            end
            assert(not pcall(get) and not pcall(get, nil))
        end
        "#,
    );
}

/// Stock Wrath calls `GetCoinText` and `GetCoinIcon` as globals (MoneyFrame.lua, MailFrame.lua).
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_has_the_coin_functions_as_globals() {
    check(
        r#"
        assert(GetCoinText(10101, " ") == "1 Gold 1 Silver 1 Copper")
        assert(GetCoinIcon(10101) == 133784)
        assert(GetCoinTextureString(100) == C_CurrencyInfo.GetCoinTextureString(100))
        "#,
    );
}
