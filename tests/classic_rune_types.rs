//! Rune kinds of a Death Knight on Wrath and Mists.
#![cfg(any(feature = "client-wrath", feature = "client-mists"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn each_kind_has_two_slots() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        for slot, kind in ipairs({1, 1, 2, 2, 3, 3}) do
            assert(GetRuneType(slot) == kind, slot)
        end
        assert(GetRuneType(0) == nil and GetRuneType(7) == nil)
        "#,
    )
    .expect("rune kinds");
}

#[cfg(feature = "client-wrath")]
#[test]
fn the_stock_rune_buttons_show_their_kind() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.exec(
        r#"
        local kinds = {}
        for button = 1, 6 do
            local rune = _G["RuneButtonIndividual" .. button]
            RuneButton_Update(rune, nil, true)
            kinds[button] = rune.rune:GetTexture():match("%-(%a+)$")
        end
        local shown = table.concat(kinds, " ")
        assert(shown == "Blood Blood Frost Frost Unholy Unholy", shown)
        "#,
    )
    .expect("rune pictures");
}
