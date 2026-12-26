//! The values of `UnitCastingInfo("player")` that have another position on Wrath.

/// Lua function `playerCast()`: name, start and end in milliseconds, spell ID, and
/// the trade skill flag.
/// The 3.3.5 tuple has the rank at position 2 and no spell ID.
pub const PLAYER_CAST_LUA: &str = if cfg!(feature = "client-wrath") {
    r#"
    local function playerCast()
        local name, _, _, _, first, last, trade = UnitCastingInfo("player")
        return name, first, last, nil, trade
    end
    "#
} else {
    r#"
    local function playerCast()
        local name, _, _, first, last, trade, _, _, spell = UnitCastingInfo("player")
        return name, first, last, spell, trade
    end
    "#
};
