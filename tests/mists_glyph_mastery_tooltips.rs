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
fn a_glyph_of_the_list_shows_its_name_type_and_text() {
    run(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GlyphUI'))
        local button = CreateFrame('Button', nil, UIParent)
        button.glyphID = 188
        GlyphFrameSpell_OnEnter(button)
        assert(GameTooltip:IsShown() and GameTooltip:NumLines() == 3)
        assert(GameTooltipTextLeft1:GetText() == 'Glyph of Avenging Wrath')
        assert(GameTooltipTextLeft2:GetText() == MAJOR_GLYPH)
        assert(GameTooltipTextLeft3:GetText():find('Avenging Wrath'))
    "#);
}

#[test]
fn a_socket_shows_its_state_or_its_glyph() {
    run(r#"
        local function check(socket, ...)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_RIGHT')
            GameTooltip:SetGlyph(socket)
            for i, text in ipairs({...}) do
                local found = _G['GameTooltipTextLeft' .. i]:GetText()
                assert(found == text, socket .. ': ' .. tostring(found))
            end
        end
        A_Admin.SetPlayerLevel(50)
        check(1, GLYPH_INACTIVE, GLYPH_EMPTY_DESC)
        assert(GameTooltip:NumLines() == 2)
        check(6, GLYPH_INACTIVE, GLYPH_EMPTY_DESC)
        CastGlyphByID(188)
        assert(PlaceGlyphInSocket(2))
        check(2, 'Glyph of Avenging Wrath', MAJOR_GLYPH)
        assert(_G['GameTooltipTextLeft' .. GameTooltip:NumLines()]:GetText() == GLYPH_SLOT_REMOVE_TOOLTIP)
    "#);
}

/// `$?s54924[and physical damage taken by $s2%][]` in the text of Divine Protection (498).
#[test]
fn the_text_of_a_spell_follows_its_glyph() {
    run(r#"
        A_Admin.SetPlayerClass(2)
        A_Admin.SetPlayerLevel(90)
        local function physical()
            GameTooltip:SetOwner(UIParent, 'ANCHOR_RIGHT')
            GameTooltip:SetSpellByID(498)
            local shown = false
            for i = 1, GameTooltip:NumLines() do
                local text = _G['GameTooltipTextLeft' .. i]:GetText() or ''
                shown = shown or text:find('and physical damage taken by', 1, true) ~= nil
            end
            return shown
        end
        assert(not physical())
        CastGlyphByID(186)
        assert(PlaceGlyphInSocket(2))
        assert(physical())
        A_Admin.AddBagItem(0, 16, 79249, 1)
        RemoveGlyphFromSocket(2)
        assert(select(4, GetGlyphSocketInfo(2)) == nil)
        assert(not physical())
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
