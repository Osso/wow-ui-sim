//! Casts of the player: the values of `UnitCastingInfo("player")` that have another position on
//! Wrath, and spells with a modeled effect that the client has.

use wow_ui_sim::lua_api::{WowLuaEnv, cast_completion::tick_casting};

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

/// A spell on an enemy and its modeled damage: Crusader Strike, or Hammer of Wrath on the clients
/// without that spell.
pub const DAMAGE_SPELL: (u32, i32) = if cfg!(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)) {
    (24275, 30_000)
} else {
    (35395, 15_000)
};

/// A spell with a modeled heal of 20,000: Word of Glory, or Flash of Light on the clients without
/// that spell.
pub const HEAL_SPELL: u32 = if cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
)) {
    85673
} else {
    19750
};

/// Learn and cast a spell, on `unit` if it is given, and wait for its end. The environment needs a
/// manual clock.
pub fn cast_to_the_end(env: &WowLuaEnv, spell_id: u32, unit: Option<&str>) {
    let unit = unit.map_or(String::new(), |unit| format!(", \"{unit}\""));
    env.exec(&format!(
        "A_Admin.LearnSpell({spell_id}) CastSpellByID({spell_id}{unit}) A_Admin.AdvanceTime(3)"
    ))
    .expect("cast a spell");
    tick_casting(env);
}

/// Run a script in parts. The cast of the player comes to its end at each line `--@ the cast ends`;
/// the script advances the clock.
pub fn run_with_cast_ends(env: &WowLuaEnv, script: &str) {
    for (index, part) in script.split("--@ the cast ends\n").enumerate() {
        if index > 0 {
            tick_casting(env);
        }
        env.exec(part)
            .unwrap_or_else(|error| panic!("part {index}: {error}"));
    }
}
