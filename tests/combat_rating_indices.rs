//! The rating functions follow the `CR_*` constants of the client's own PaperDollFrame.lua.
//! Era and Anniversary load the Vanilla file, which has no such constant.
#![cfg(not(any(feature = "client-era", feature = "client-anniversary")))]

use crate::common;

#[test]
fn vendor_rating_constants_name_the_matching_ratings() {
    let env = common::panel_fixtures::setup_env();
    {
        let mut state = env.state().borrow_mut();
        let stats = &mut state.player.stats;
        stats.crit_rating = 360;
        stats.haste_rating = 340;
        stats.mastery_rating = 260;
        stats.versatility_rating = 410;
        stats.speed_rating = 90;
        stats.leech_rating = 180;
        stats.avoidance_rating = 270;
    }
    env.exec(
        r#"
        local expected = {
            CR_HIT_MELEE = 0, CR_HIT_RANGED = 0, CR_HIT_SPELL = 0,
            CR_CRIT_MELEE = 360, CR_CRIT_RANGED = 360, CR_CRIT_SPELL = 360,
            CR_HASTE_MELEE = 340, CR_HASTE_RANGED = 340, CR_HASTE_SPELL = 340,
            CR_MASTERY = 260, CR_SPEED = 90, CR_LIFESTEAL = 180, CR_AVOIDANCE = 270,
            CR_VERSATILITY_DAMAGE_DONE = 410, CR_VERSATILITY_DAMAGE_TAKEN = 410,
        }
        assert(CR_HIT_MELEE and CR_CRIT_SPELL and CR_HASTE_SPELL, "PaperDollFrame.lua is loaded")
        for name, rating in pairs(expected) do
            local index = _G[name]
            if index then
                local value = GetCombatRating(index)
                assert(value == rating, name .. " gives " .. tostring(value))
            end
        end
        assert(GetCombatRatingBonus(CR_HASTE_MELEE) == GetHaste(), "haste percentage")
        assert(UnitSpellHaste("player") == GetHaste(), "one haste value")
        "#,
    )
    .expect("vendor rating constants");
}
