#![cfg(feature = "client-wrath")]

use crate::common;

const PALADIN: i32 = 2;
const HUNTER: i32 = 3;
const MAGE: i32 = 8;

const ASSERT_STAT_ROWS: &str = r#"
    local expected = ...
    SetCVar('playerStatLeftDropdown', '')
    SetCVar('playerStatRightDropdown', '')
    PaperDollFrame_OnEvent(PaperDollFrame, 'VARIABLES_LOADED')
    assert(GetCVar('playerStatLeftDropdown') == 'PLAYERSTAT_BASE_STATS')
    assert(GetCVar('playerStatRightDropdown') == expected, GetCVar('playerStatRightDropdown'))
    for _, column in ipairs({'PlayerStatFrameLeft', 'PlayerStatFrameRight'}) do
        for row = 1, 6 do
            for _, part in ipairs({'Label', 'StatText'}) do
                local name = column .. row .. part
                assert((_G[name]:GetText() or '') ~= '', name .. ' has no text')
            end
        end
    end
"#;

#[test]
fn character_pane_fills_all_twelve_stat_rows_for_each_default_column() {
    let env = common::panel_fixtures::setup_env();
    for (class, right_column) in [
        (PALADIN, "PLAYERSTAT_MELEE_COMBAT"),
        (HUNTER, "PLAYERSTAT_RANGED_COMBAT"),
        (MAGE, "PLAYERSTAT_SPELL_COMBAT"),
    ] {
        env.state().borrow_mut().player.class_index = class;
        env.exec(&format!(
            "(function(...) {ASSERT_STAT_ROWS} end)('{right_column}')"
        ))
        .unwrap_or_else(|error| panic!("class {class}: {error}"));
    }
}

#[test]
fn the_spirit_row_names_the_health_and_mana_from_the_game_tables() {
    let env = common::panel_fixtures::setup_env();
    {
        let mut sim = env.state().borrow_mut();
        let player = &mut sim.player;
        (player.class_index, player.level) = (PALADIN, 80);
        (player.stats.spirit, player.stats.intellect) = (150.0, 400.0);
    }
    env.exec(
        r#"
        assert(UnitStat('player', 5) == 150)
        -- 50 * 0.263158 + 100 * 0.125 and 150 * sqrt(400) * 0.003345
        assert(math.abs(GetUnitHealthRegenRateFromSpirit('player') - 25.6579) < 0.001)
        assert(math.abs(GetUnitManaRegenRateFromSpirit('player') - 10.035) < 0.001)
        assert(GetUnitHealthRegenRateFromSpirit('pet') == 0)
        PaperDollFrame_SetStat(PlayerStatFrameLeft5, 5)
        local mana = format(MANA_REGEN_FROM_SPIRIT, 50)
        assert(PlayerStatFrameLeft5.tooltip2:find(mana, 1, true), PlayerStatFrameLeft5.tooltip2)
        "#,
    )
    .expect("the stock Spirit row");
}
