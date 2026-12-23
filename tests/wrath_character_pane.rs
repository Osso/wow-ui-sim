//! The original Wrath character pane shows the values of the player.
#![cfg(feature = "client-wrath")]

mod common;

#[test]
fn defense_and_rating_columns_show_values() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        ShowUIPanel(CharacterFrame)
        UpdatePaperdollStats("PlayerStatFrameRight", "PLAYERSTAT_DEFENSES")
        for index = 1, 6 do
            local text = _G["PlayerStatFrameRight" .. index .. "StatText"]:GetText()
            assert(text and text ~= "", "defense row " .. index)
        end
        assert(PlayerStatFrameRight2StatText:GetText():find(tostring(UnitLevel("player") * 5)), "defense skill")

        UpdatePaperdollStats("PlayerStatFrameLeft", "PLAYERSTAT_MELEE_COMBAT")
        assert(GetCombatRating(CR_HIT_MELEE) == 0, "no hit rating in the model")
        assert(GetCombatRating(CR_HASTE_MELEE) > 0 and GetCombatRating(CR_HASTE_SPELL) > 0, "haste")
        assert(GetCombatRating(CR_CRIT_SPELL) == GetCombatRating(CR_CRIT_MELEE), "crit")
        "#,
    )
    .expect("character statistics");
}
