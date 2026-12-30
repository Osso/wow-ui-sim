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
/// no `GetPrimaryTooltipData` and no `GameTooltipTextLeft1` widget, so
/// the hover return + `NumLines` prove publication while the direct
/// `C_TooltipInfo.GetSpellBookItem` lines prove the exact spell.
/// Slots 1 and 2 must publish distinct spells (Auto Attack vs
/// Hearthstone), so a constant producer fails.
/// The stock handler sets the owner before each call (line 222); without an owner the
/// tooltip hides and drops its rows (clean room answer 345).
#[cfg(feature = "client-mists")]
fn mists_hover(env: &WowLuaEnv, call: &str) -> (bool, i64) {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:SetOwner(UIParent, 'ANCHOR_RIGHT'); \
         __mists_hover_ret = ({call}); __mists_hover_lines = GameTooltip:NumLines()"
    ))
    .unwrap();
    let shown: bool = env.eval("return __mists_hover_ret == true").unwrap();
    let lines: i64 = env.eval("return __mists_hover_lines").unwrap();
    (shown, lines)
}

#[cfg(feature = "client-mists")]
fn mists_getter_title(env: &WowLuaEnv, call: &str) -> Option<String> {
    env.exec(&format!(
        "__mists_getter = {call}; assert(__mists_getter, 'getter must return data'); \
         assert(__mists_getter.lines, 'getter must publish lines')"
    ))
    .unwrap();
    env.eval("return __mists_getter.lines[1] and __mists_getter.lines[1].leftText")
        .unwrap()
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_classic_spellbook_string_spell_token_publishes_player_spell() {
    let env = full_env();
    env.publish_tooltip_getters_for_tests();
    assert_eq!(
        mists_hover(
            &env,
            "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Player)"
        ),
        (true, 2),
        "numeric player hover must publish two lines"
    );
    let title_one = mists_getter_title(
        &env,
        "C_TooltipInfo.GetSpellBookItem(1, Enum.SpellBookSpellBank.Player)",
    );
    assert_eq!(title_one.as_deref(), Some("Auto Attack"));
    let title_two = mists_getter_title(
        &env,
        "C_TooltipInfo.GetSpellBookItem(2, Enum.SpellBookSpellBank.Player)",
    );
    // The second active General spell of the human paladin; passive spells come later.
    assert_eq!(title_two.as_deref(), Some("Will to Survive"));
    assert_ne!(
        title_one, title_two,
        "distinct slots publish distinct spells"
    );
    assert_eq!(
        mists_hover(&env, "GameTooltip:SetSpellBookItem(1, BOOKTYPE_SPELL)"),
        (true, 2),
        "Classic string player hover must publish like base"
    );
    assert_eq!(
        mists_getter_title(&env, "C_TooltipInfo.GetSpellBookItem(1, BOOKTYPE_SPELL)"),
        title_one,
        "string token must resolve the same player spell as the numeric bank"
    );
    assert_eq!(
        mists_hover(&env, "GameTooltip:SetSpellBookItem(1, BOOKTYPE_PET)"),
        (false, 0),
        "pet string token must publish no player spell"
    );
    assert_eq!(
        mists_hover(
            &env,
            "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Pet)"
        ),
        (false, 0),
        "pet numeric token must agree with the string token"
    );
}
