//! The rune frame of a Mists Death Knight (docs/specs/rune-cooldowns.md).
#![cfg(feature = "client-mists")]

use crate::common::panel_fixtures::{
    clear_recorded_lua_errors, recorded_lua_errors, setup_env_with_inputs,
};

#[test]
fn the_rune_frame_shows_the_pairs_and_their_recharge() {
    let env = setup_env_with_inputs(|env| env.exec("A_Admin.SetPlayerClass(6)").unwrap());
    clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        assert(RuneFrame:IsShown())
        for slot, tip in ipairs({COMBAT_TEXT_RUNE_BLOOD, COMBAT_TEXT_RUNE_BLOOD,
            COMBAT_TEXT_RUNE_UNHOLY, COMBAT_TEXT_RUNE_UNHOLY,
            COMBAT_TEXT_RUNE_FROST, COMBAT_TEXT_RUNE_FROST}) do
            assert(_G['Rune' .. slot].tooltipText == tip, 'rune ' .. slot)
        end

        A_Admin.SpendRune(1, 10)
        local _, recharge = GetRuneCooldown(1) -- haste makes it shorter than 10
        local function Check(slot, start, ready)
            local from, duration, isReady = GetRuneCooldown(slot)
            assert(abs(from - start) < .001 and duration == (ready and 0 or recharge), 'time of rune ' .. slot)
            assert(isReady == ready, 'state of rune ' .. slot)
            assert(_G['Rune' .. slot .. 'Cooldown']:IsShown() == not ready, 'swipe ' .. slot)
        end
        for slot = 2, 3 do A_Admin.SpendRune(slot, 10) end
        Check(1, 100, false)
        Check(2, 100 + recharge, false) -- waits for the other Blood rune
        Check(3, 100, false)
        A_Admin.AdvanceTime(recharge + .01)
        Check(1, 0, true)
        Check(2, 100 + recharge, false)
        Check(3, 0, true)
        assert(not Rune1.energize:IsPlaying(), 'a normal recharge is no refresh')
        A_Admin.AdvanceTime(recharge)
        Check(2, 0, true)
        assert(GetRuneCount == nil and select('#', GetRuneCooldown(7)) == 0)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
