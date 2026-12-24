//! Classic `GetItemQualityColor` answers each quality's own colour.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const PROBE: &str = r#"
local get = GetItemQualityColor or C_Item.GetItemQualityColor
local escape = ...
local names = {
    [0] = "ITEM_POOR_COLOR", "ITEM_STANDARD_COLOR", "ITEM_GOOD_COLOR", "ITEM_SUPERIOR_COLOR",
    "ITEM_EPIC_COLOR", "ITEM_LEGENDARY_COLOR", "ITEM_ARTIFACT_COLOR", "ITEM_SCALING_STAT_COLOR",
}
local expected = {
    [0] = "ff9d9d9d", [1] = "ffffffff", [2] = "ff1eff00", [3] = "ff0070dd",
    [4] = "ffa335ee", [5] = "ffff8000", [6] = "ffe6cc80", [7] = "ff00ccff",
}
for quality, text in pairs(expected) do
    local r, g, b, hex = get(quality)
    assert(hex == escape .. text, quality .. " " .. hex)
    local named = _G[names[quality]]
    assert(named.r == r and named.g == g and named.b == b, names[quality])
    local channel = function(at) return tonumber(text:sub(at, at + 1), 16) / 255 end
    assert(math.abs(r - channel(3)) < 0.001 and math.abs(g - channel(5)) < 0.001)
    assert(math.abs(b - channel(7)) < 0.001)
end
assert(select(4, get(99)) == escape .. "ffff00ff")
"#;

#[test]
fn each_quality_has_its_own_colour() {
    let env = WowLuaEnv::new().unwrap();
    // Wrath `FrameXML/UIParent.lua:583` puts this text directly before an item name.
    let escape = if cfg!(feature = "client-wrath") {
        "|c"
    } else {
        ""
    };
    env.exec(&PROBE.replace("local escape = ...", &format!("local escape = '{escape}'")))
        .unwrap();
}
