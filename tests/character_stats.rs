//! Tests for character stats: base + gear computation, stat API queries.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "retail-12-0-5")]
#[path = "character_stats/explicit_inputs.rs"]
mod explicit_inputs;

#[cfg(feature = "explicit-stat-inputs")]
#[path = "character_stats/missing_apis.rs"]
mod missing_apis;

#[cfg(feature = "retail-12-0-5")]
#[path = "character_stats/stat_restriction.rs"]
mod stat_restriction;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn the_level_gives_the_crit_rating_for_one_percent() {
    let env = env();
    let per_percent = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            [(10, 3.056530805), (11, 3.056530805), (90, 46.0)]
        }
        ClientProfile::WowForever => [(1, 14.0), (20, 14.0), (60, 14.0)],
        _ => [(1, 180.0), (20, 180.0), (60, 180.0)],
    };
    for (level, rating) in per_percent {
        env.state().borrow_mut().player.level = level;
        let bonus: f64 = env
            .eval("return GetCombatRatingBonusForCombatRatingValue(9, 360)")
            .unwrap();
        assert_eq!(bonus, 360.0 / rating, "level {level}");
    }
}

// ============================================================================
// UnitStat
// ============================================================================

#[test]
fn test_unit_stat_strength_positive_with_default_gear() {
    let env = env();
    let str_val: f64 = env
        .eval("local b, e = UnitStat('player', 1); return b")
        .unwrap();
    assert!(
        str_val > 100.0,
        "strength={str_val}, expected > 100 with gear"
    );
}

#[test]
fn test_unit_stat_stamina_high_with_gear() {
    let env = env();
    let sta: f64 = env
        .eval("local b, e = UnitStat('player', 3); return b")
        .unwrap();
    // The Forever character wears an outfit of level 20.
    let expected = if cfg!(feature = "client-wowforever") {
        150.0
    } else {
        650.0
    };
    assert!(
        sta > expected,
        "stamina={sta}, expected > {expected} with full gear"
    );
}

#[test]
fn test_unit_stat_strength_is_primary_for_paladin() {
    let env = env();
    let (str_val, agi, int): (f64, f64, f64) = env
        .eval(
            "local s = UnitStat('player', 1); \
             local a = UnitStat('player', 2); \
             local i = UnitStat('player', 4); \
             return s, a, i",
        )
        .unwrap();
    assert!(
        str_val > agi,
        "Paladin: str={str_val} should be > agi={agi}"
    );
    assert!(
        str_val > int,
        "Paladin: str={str_val} should be > int={int}"
    );
}

#[test]
fn test_unit_stat_returns_four_values() {
    let env = env();
    let (base, eff, pos, neg): (f64, f64, f64, f64) =
        env.eval("return UnitStat('player', 1)").unwrap();
    assert_eq!(base, eff);
    assert_eq!(pos, 0.0);
    assert_eq!(neg, 0.0);
}

// ============================================================================
// Combat Ratings
// ============================================================================

#[test]
fn test_combat_rating_crit_positive() {
    let env = env();
    let crit: i32 = env.eval("return GetCombatRating(9)").unwrap();
    assert!(crit > 0, "crit rating={crit}, expected > 0 with gear");
}

#[test]
fn test_combat_rating_haste_positive() {
    let env = env();
    // PaperDollFrame.lua of each client: CR_HIT_MELEE is 6, CR_HASTE_MELEE to _SPELL 18-20.
    let haste: [i32; 4] = [6, 18, 19, 20].map(|index| {
        env.eval(&format!("return GetCombatRating({index})"))
            .unwrap()
    });
    assert_eq!(haste[0], 0, "the model has no hit rating");
    assert!(haste[1] > 0, "haste rating={haste:?}");
    assert!(haste[1] == haste[2] && haste[1] == haste[3], "{haste:?}");
}

/// The TBC and Wrath files have no `CR_MASTERY`.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_combat_rating_mastery_positive() {
    let env = env();
    let mastery: i32 = env.eval("return GetCombatRating(26)").unwrap();
    assert!(mastery > 0, "mastery rating={mastery}");
}

/// Only the Mainline and Camelot files have `CR_VERSATILITY_DAMAGE_DONE`.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_combat_rating_versatility_positive() {
    let env = env();
    let vers: i32 = env.eval("return GetCombatRating(29)").unwrap();
    assert!(vers > 0, "vers rating={vers}");
}

/// Player guides: a rating gives half as much damage reduction as damage.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn the_client_has_one_rating_for_versatility_done_and_one_for_taken() {
    let env = env();
    let (rating, expected) = match ACTIVE {
        ClientProfile::WowForever => (20, (2.0, 2.0, 2.0)),
        _ => (108, (2.0, 1.0, 1.0)),
    };
    {
        let mut sim = env.state().borrow_mut();
        sim.player.level = 90;
        sim.player.stats.versatility_rating = rating;
    }
    let bonuses: (f64, f64, f64) = env
        .eval("return GetCombatRatingBonus(29), GetCombatRatingBonus(31), GetCombatRatingBonusForCombatRatingValue(31, GetCombatRating(29))")
        .unwrap();
    assert_eq!(bonuses, expected);
    let shown: i32 = env.eval("return GetCombatRating(31)").unwrap();
    assert_eq!(shown, rating);
}

#[test]
fn test_combat_rating_bonus_is_percentage() {
    let env = env();
    let crit_pct: f64 = env.eval("return GetCombatRatingBonus(9)").unwrap();
    assert!(crit_pct > 0.0, "crit %={crit_pct}");
    assert!(crit_pct < 100.0, "crit % should be reasonable: {crit_pct}");
}

// ============================================================================
// Secondary Stats
// ============================================================================

#[test]
fn test_get_crit_chance_includes_base() {
    let env = env();
    let crit: f64 = env.eval("return GetCritChance()").unwrap();
    // 5% base + rating bonus
    assert!(crit > 5.0, "crit chance={crit}, expected > 5%");
}

#[test]
fn test_get_haste_positive() {
    let env = env();
    let haste: f64 = env.eval("return GetHaste()").unwrap();
    assert!(haste > 0.0, "haste={haste}");
}

/// The TBC and Wrath files have no `CR_MASTERY`.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_get_mastery_effect_two_values() {
    let env = env();
    let (total, coefficient): (f64, f64) = env.eval("return GetMasteryEffect()").unwrap();
    let rating_bonus: f64 = env.eval("return GetCombatRatingBonus(26)").unwrap();
    assert_eq!(coefficient, 1.0);
    assert_eq!(total, 8.0 + rating_bonus * coefficient);
}

#[cfg(modern_retail_api)]
#[test]
fn the_versatility_bonus_has_no_rating_part() {
    let env = env();
    let bonus = |index: i32| -> f64 {
        env.eval(&format!("return GetVersatilityBonus({index})"))
            .unwrap()
    };
    assert_eq!((bonus(29), bonus(31)), (0.0, 0.0));
    env.state().borrow_mut().player.stats.versatility_bonus_pct = 3.0;
    let taken = if cfg!(feature = "client-wowforever") {
        3.0
    } else {
        1.5
    };
    assert_eq!((bonus(29), bonus(31), bonus(9)), (3.0, taken, 0.0));
}

#[cfg(modern_retail_api)]
#[test]
fn the_attributes_give_crit_only_on_forever() {
    let env = env();
    {
        let stats = &mut env.state().borrow_mut().player.stats;
        stats.crit_rating = 0;
        stats.agility = 200.0;
        stats.intellect = 300.0;
    }
    let crit: (f64, f64, f64) = env
        .eval("return GetCritChance(), GetRangedCritChance(), GetSpellCritChance(2)")
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        (7.0, 7.0, 8.0)
    } else {
        (5.0, 5.0, 5.0)
    };
    assert_eq!(crit, expected);
}

#[test]
fn test_paper_doll_combat_stat_helpers_return_safe_numbers() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            local base, combat = GetManaRegen()
            local values = {
                GetSpellCritChance(2),
                GetSpellCritChance(),
                GetRangedCritChance(),
                GetCombatRatingBonusForCombatRatingValue(CR_CRIT_MELEE or 9, 180),
                GetSpeed(),
                GetLifesteal(),
                GetAvoidance(),
                base,
                combat,
                GetMeleeHaste(),
                GetRangedHaste(),
                GetHitModifier(),
                GetSpellHitModifier(),
                (GetExpertise()),
                (GetExpertisePercent()),
                GetModResilienceDamageReduction(),
                GetPvpPowerDamage(),
                GetPvpPowerHealing(),
            }
            for _, value in ipairs(values) do
                if type(value) ~= "number" or value < 0 then
                    return false
                end
            end
            return GetCritChanceProvidesParryEffect() == false
            "#,
        )
        .unwrap();

    assert!(
        ok,
        "PaperDoll combat stat helpers should return safe numeric values"
    );
}

#[test]
#[cfg(classic_client_api)]
fn the_mana_of_spirit_follows_the_game_tables() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.class_index = 5;
        sim.player.level = 60;
        sim.player.stats.spirit = 150.0;
    }
    // Era and Anniversary: 50 * 0.25 + 100 * 0.125. Mists: 150 * 0.225754.
    let expected = if cfg!(feature = "client-mists") {
        33.8631
    } else {
        25.0
    };
    let rate: f64 = env
        .eval("return GetUnitManaRegenRateFromSpirit('player')")
        .unwrap();
    assert!((rate - expected).abs() < 0.001, "{rate}");
    env.exec("local base, casting = GetManaRegen() assert(base > casting + 25 - 5, base)")
        .unwrap();
}

#[test]
#[cfg(not(modern_retail_api))]
fn classic_combat_stat_helpers_return_safe_numbers() {
    let env = env();
    env.exec(
        r#"
        for _, name in ipairs({
            "GetCritChanceFromAgility", "GetSpellCritChanceFromIntellect",
            "GetUnitManaRegenRateFromSpirit",
        }) do
            local value = _G[name]("player")
            assert(type(value) == "number" and value >= 0, name)
        end
        "#,
    )
    .unwrap();
}

// ============================================================================
// Stats change with equipment
// ============================================================================

#[test]
fn test_unequip_reduces_stats() {
    let env = env();
    let before: f64 = env.eval("return UnitStat('player', 1)").unwrap();
    env.exec("A_Admin.UnequipItem(5)").unwrap(); // Remove the chest armor
    let after: f64 = env.eval("return UnitStat('player', 1)").unwrap();
    assert!(
        after < before,
        "str after unequip={after} should be < before={before}"
    );
}

#[test]
fn test_equip_increases_stats() {
    let env = env();
    env.exec("A_Admin.UnequipItem(1)").unwrap();
    let before: f64 = env.eval("return UnitStat('player', 1)").unwrap();
    env.exec("A_Admin.EquipItem(1, 12640)").unwrap(); // Re-equip helm
    let after: f64 = env.eval("return UnitStat('player', 1)").unwrap();
    assert!(
        after > before,
        "str after equip={after} should be > before={before}"
    );
}

// ============================================================================
// Stats with no gear (via Lua API)
// ============================================================================

#[test]
fn test_stats_drop_to_base_with_no_gear() {
    let env = env();
    // Unequip all slots
    env.exec(
        "for slot = 1, 19 do \
             A_Admin.UnequipItem(slot) \
         end",
    )
    .unwrap();
    let str_val: f64 = env.eval("return UnitStat('player', 1)").unwrap();
    let crit: i32 = env.eval("return GetCombatRating(9)").unwrap();
    // Base stats only, no gear
    assert!(str_val < 200.0, "base str without gear={str_val}");
    assert_eq!(crit, 0, "no gear = no crit rating");
}

/// Strength and Spirit: the race is a fixed difference, the class and the level give the rest.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
)))]
#[test]
fn the_base_stats_follow_the_race_the_class_and_the_level() {
    env()
        .exec(
            r#"
            for slot = 1, 19 do A_Admin.UnequipItem(slot) end
            local HUMAN, TAUREN, WARRIOR, PRIEST = 0, 5, 1, 5
            local function expect(race, class, level, strength, spirit)
                A_Admin.SetPlayerRace(race)
                A_Admin.SetPlayerClass(class)
                A_Admin.SetPlayerLevel(level)
                local text = UnitStat("player", 1) .. " " .. UnitStat("player", 5)
                assert(text == strength .. " " .. spirit, text)
            end
            expect(HUMAN, WARRIOR, 60, 120, 45)
            expect(TAUREN, WARRIOR, 60, 125, 47)
            expect(HUMAN, PRIEST, 60, 35, 125)
            expect(HUMAN, PRIEST, 1, 20, 23)
            "#,
        )
        .unwrap();
}

const INTEGRAL_PRIMARY_STATS_LUA: &str = r#"
    for _, index in ipairs({1, 2, 3, 4, 5}) do
        for _, set in ipairs({{UnitStat('player', index)}, {UnitStat('pet', index)}}) do
            for _, value in ipairs(set) do
                assert(value == math.floor(value), 'primary stat must be integral: ' .. tostring(value))
            end
        end
    end
"#;

#[test]
fn unit_stat_primary_values_are_integral_with_gear() {
    let env = env();
    env.exec(INTEGRAL_PRIMARY_STATS_LUA).unwrap();
}

// Wrath PaperDollFrame has no CharacterStatsPane.
#[cfg(not(feature = "client-wrath"))]
#[path = "tooltip_full_env_helpers.rs"]
mod paper_doll_env_helpers;

// Cata/PaperDollFrame.lua of Mists shows the stats in fixed category rows.
#[cfg(feature = "client-mists")]
#[test]
fn paper_doll_attribute_rows_show_whole_stats() {
    let env = paper_doll_env_helpers::load_full_env_without_post_load();
    env.exec(
        r#"
        ToggleCharacter('PaperDollFrame')
        for row, stat in pairs({ [1] = LE_UNIT_STAT_STRENGTH, [3] = LE_UNIT_STAT_STAMINA }) do
            local text = _G['CharacterStatsPaneCategory2Stat' .. row .. 'StatText']:GetText()
            local whole = UnitStat('player', stat)
            assert(whole == math.floor(whole), whole)
            assert(text == BreakUpLargeNumbers(whole), text)
        end
        "#,
    )
    .unwrap();
}

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn paper_doll_primary_stat_pane_shows_no_fraction() {
    let env = paper_doll_env_helpers::load_full_env_without_post_load();
    if cfg!(feature = "client-wowforever") {
        // The outfit of level 20 gives no stat above 999.
        env.exec("for slot = 1, 15 do A_Admin.EquipItem(slot, 17193) end")
            .unwrap();
    }
    let shown: String = env
        .eval(
            r#"
            A_Admin.SetManualClock(100)
            ToggleCharacter('PaperDollFrame')
            A_Admin.AdvanceTime(.25)
            local statFrame = CharacterStatsPane.statsFramePool:Acquire()
            PaperDollFrame_SetStat(statFrame, 'player', LE_UNIT_STAT_STRENGTH)
            local strength = statFrame.Value:GetText() or ''
            PaperDollFrame_SetStat(statFrame, 'player', LE_UNIT_STAT_STAMINA)
            local stamina = statFrame.Value:GetText() or ''
            CharacterStatsPane.statsFramePool:Release(statFrame)
            return strength .. '|' .. stamina
            "#,
        )
        .unwrap();
    assert!(
        !shown.contains('.'),
        "fractional primary stat shown: {shown}"
    );
    assert!(
        shown.contains(','),
        "large primary stat not grouped: {shown}"
    );
}
