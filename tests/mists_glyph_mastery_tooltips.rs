//! Glyph list and mastery tooltips of the original Mists frames.
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(script).unwrap();
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    });
}

#[test]
fn a_glyph_of_the_list_shows_its_name() {
    run(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GlyphUI'))
        local button = CreateFrame('Button', nil, UIParent)
        button.glyphID = select(5, GetGlyphInfo(1))
        GlyphFrameSpell_OnEnter(button)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == GetGlyphInfo(1), GameTooltipTextLeft1:GetText())
    "#);
}

#[test]
fn the_mastery_row_lists_the_mastery_spell() {
    run(r#"
        local row = CreateFrame('Frame', nil, UIParent)
        Mastery_OnEnter(row)
        local spec = C_SpecializationInfo.GetSpecialization()
        local mastery = C_SpecializationInfo.GetSpecializationMasterySpells(spec)[1]
        local name = C_Spell.GetSpellName(mastery)
        local found = false
        for i = 1, GameTooltip:NumLines() do
            found = found or _G['GameTooltipTextLeft' .. i]:GetText() == name
        end
        assert(GameTooltip:IsShown() and found, tostring(name))
    "#);
}
