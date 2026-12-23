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
