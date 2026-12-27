//! Retail, PTR and Forever: the cast time of the client table in the original
//! cast bar, the spell query and the tooltip. See `docs/specs/spell-cast-times.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Hearthstone was not in the old list of three spells.
#[test]
fn a_ten_second_spell_fills_the_original_cast_bar() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    env.exec(
        r#"
        A_Admin.LearnSpell(8690)
        CastSpellByID(8690)
        local name, _, _, first, last, _, _, _, spellID = UnitCastingInfo("player")
        assert(name == "Hearthstone" and spellID == 8690, tostring(name))
        assert(math.abs(last - first - 10000) < 0.001, last - first)
        local bar = PlayerCastingBarFrame
        assert(bar.casting and bar.Text:GetText() == "Hearthstone")
        assert(math.abs(bar.maxValue - 10) < 0.001, bar.maxValue)
        assert(C_Spell.GetSpellInfo(8690).castTime == 10000)
        assert(C_Spell.GetSpellInfo(642).castTime == 0, "Divine Shield is instant")
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetSpellByID(8690)
        assert(GameTooltipTextLeft2:GetText() == format(SPELL_CAST_TIME_SEC, 10))
    "#,
    )
    .expect("Hearthstone cast");
}

/// Judgment of each Paladin specialization: SpellName, SpellMisc and SpellEffect 12.1.5.70783,
/// equal on PTR 12.1.7.70493. The class table of the spellbook gives the records.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_class_spells_have_records() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("environment");
    env.exec(
        r#"
        for _, id in ipairs({ 20271, 275773, 275779 }) do
            local info = C_Spell.GetSpellInfo(id)
            assert(info.name == "Judgment" and info.iconID == 135959 and info.castTime == 0, id)
            assert(C_Spell.IsSpellHarmful(id) and not C_Spell.IsSpellHelpful(id), id)
        end
        assert(C_Spell.GetSpellSubtext(20608) == "Passive", "Reincarnation")
    "#,
    )
    .expect("class spells");
}
