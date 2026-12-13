//! Spellbook tooltip consumers: numeric pet bank on Forever/Retail and
//! the legacy string bank token playerside on Mists/Classic.
//!
//! The spellbook hover passes its spell bank to `SetSpellBookItem`
//! (`Blizzard_SpellBookItem.lua:489` modern; `Classic/SpellBookFrame.lua:223`
//! with `SpellBookFrame.bookType`). Each case uses two distinct supplied
//! inputs so a constant producer fails. The quest-log currency hover has
//! no passing case here: see docs/specs/tooltip-forever-322.md Defect 2.

#![cfg(all(
    feature = "optional-tests",
    any(
        feature = "client-wowforever",
        feature = "client-retail",
        feature = "client-mists"
    )
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;

fn full_env() -> WowLuaEnv {
    tooltip_full_env_helpers::load_full_env_without_post_load()
}

fn require_source(env: &WowLuaEnv, call: &str, suffix: &str) {
    env.exec(&format!(
        "local source = debug.getinfo({call}, 'S').source:gsub('\\\\', '/'); \
         assert(source:find('{suffix}', 1, true), 'consumer must come from {suffix}: ' .. source)"
    ))
    .unwrap();
}

fn hover_lines(env: &WowLuaEnv, call: &str) -> Vec<Option<String>> {
    env.exec(&format!(
        "GameTooltip:Hide(); if GameTooltip.ClearHandlerInfo then GameTooltip:ClearHandlerInfo() end; GameTooltip:ClearLines(); {call}"
    ))
    .unwrap();
    env.eval(
        "local data = GameTooltip:GetPrimaryTooltipData(); \
         if not data then return {} end; \
         local texts = {}; \
         for i, line in ipairs(data.lines or {}) do texts[i] = line.leftText end; \
         return texts",
    )
    .unwrap()
}

#[cfg(not(feature = "client-mists"))]
#[test]
fn forever_spellbook_pet_bank_publish_no_player_spell() {
    let env = full_env();
    require_source(
        &env,
        "GameTooltip.SetSpellBookItem",
        "TooltipDataHandler.lua",
    );
    let player = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        !player.is_empty(),
        "player bank slot 1 must publish its spell tooltip"
    );
    let pet = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet,
        Vec::<Option<String>>::new(),
        "pet bank must not publish the player spell from slot 1"
    );
    let pet_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet_two,
        Vec::<Option<String>>::new(),
        "pet bank slot 2 must not publish the player spell from slot 2"
    );
    let player_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        player_two != player,
        "distinct player slots must publish distinct spells"
    );
}

/// Classic/Mists spellbook hover passes the legacy string token
/// `SpellBookFrame.bookType` (`"spell"` for the player bank) to
/// `SetSpellBookItem` (`Classic/SpellBookFrame.lua:223`). That player
/// hover must publish the same spell as base on every profile; the
/// `"pet"` token must publish no player spell (no ordered pet-bank
/// model exists; see docs/specs/tooltip-forever-322.md Defect 1).
/// On Mists the accessor is the native fallback (source `=[C]`), not
/// the Lua delegate installed on Retail/Forever, and the fixture has
/// no `GetPrimaryTooltipData`, so assertions read the classic surface
/// (`NumLines` / `TextLeft1`). Slots 1 and 2 must publish distinct
/// spells, so a constant producer fails.
#[cfg(feature = "client-mists")]
fn mists_hover_texts(env: &WowLuaEnv, call: &str) -> Vec<Option<String>> {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearLines(); {call}"
    ))
    .unwrap();
    env.eval(
        "local texts = {}; for i = 1, GameTooltip:NumLines() do \
         local line = _G['GameTooltipTextLeft' .. i]; \
         texts[i] = line and line:GetText() or nil; end; return texts",
    )
    .unwrap()
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_classic_spellbook_string_spell_token_publishes_player_spell() {
    let env = full_env();
    let player = mists_hover_texts(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        !player.is_empty(),
        "numeric player bank slot 1 must publish its spell tooltip"
    );
    let player_two = mists_hover_texts(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        player_two != player,
        "distinct player slots must publish distinct spells"
    );
    let string_player = mists_hover_texts(
        &env,
        "GameTooltip:SetSpellBookItem(1, BOOKTYPE_SPELL)",
    );
    assert_eq!(
        string_player, player,
        "Classic string bank token must publish the player spell like base"
    );
    let string_pet =
        mists_hover_texts(&env, "GameTooltip:SetSpellBookItem(1, BOOKTYPE_PET)");
    assert_eq!(
        string_pet,
        Vec::<Option<String>>::new(),
        "pet string token must not publish the player spell from slot 1"
    );
    let numeric_pet = mists_hover_texts(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(string_pet, numeric_pet, "pet tokens must agree");
}
