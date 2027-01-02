//! Integration tests for `src/lua_api/globals/unit_stats.rs`.
//!
//! Each probe has two shapes worth covering:
//! 1. Returns numbers matching the seeded `PlayerState` / `TargetInfo`.
//! 2. Falls back to 0 for units the sim doesn't model (e.g. `"mouseover"`).

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SecondaryPowerState;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── Armor / AP / Ranged AP ────────────────────────────────────────────────────

#[test]
fn unit_armor_returns_five_values_for_player() {
    let env = env();
    let (base, effective, armor, pos, neg): (i32, i32, i32, i32, i32) =
        env.eval(r#"return UnitArmor("player")"#).unwrap();
    assert!(armor > 0, "seeded player has gear-derived armor");
    assert_eq!(base, effective);
    assert_eq!(base, armor);
    assert_eq!(pos, 0);
    assert_eq!(neg, 0);
}

#[test]
fn unit_attack_power_returns_three_values() {
    let env = env();
    let (base, pos, neg): (i32, i32, i32) =
        env.eval(r#"return UnitAttackPower("player")"#).unwrap();
    assert!(base > 0);
    assert_eq!(pos, 0);
    assert_eq!(neg, 0);
}

#[test]
fn unit_ranged_attack_power_matches_melee_in_sim() {
    let env = env();
    let (melee, ranged): (i32, i32) = env
        .eval(r#"return UnitAttackPower("player"), UnitRangedAttackPower("player")"#)
        .unwrap();
    assert_eq!(melee, ranged);
}

// ── Crit / Haste ──────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn unit_critical_strike_reads_player_crit_rating() {
    let env = env();
    let pct: f64 = env.eval(r#"return UnitCriticalStrike("player")"#).unwrap();
    assert!(pct > 0.0, "seeded gear gives a positive crit chance");
}

#[test]
#[cfg(not(modern_retail_api))]
fn unit_ranged_critical_strike_matches_melee_in_sim() {
    let env = env();
    let (melee, ranged): (f64, f64) = env
        .eval(r#"return UnitCriticalStrike("player"), UnitRangedCriticalStrike("player")"#)
        .unwrap();
    assert_eq!(melee, ranged);
}

#[test]
fn unit_spell_haste_derives_from_haste_rating() {
    let env = env();
    let pct: f64 = env.eval(r#"return UnitSpellHaste("player")"#).unwrap();
    assert!(pct > 0.0);
}

// ── Damage ────────────────────────────────────────────────────────────────────

#[test]
fn unit_damage_returns_seven_values() {
    let env = env();
    let (min_dmg, max_dmg, off_min, off_max, phys_pos, phys_neg, pct): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env.eval(r#"return UnitDamage("player")"#).unwrap();
    assert!(min_dmg > 0.0);
    assert!(max_dmg >= min_dmg);
    assert_eq!(off_min, 0.0);
    assert_eq!(off_max, 0.0);
    assert_eq!(phys_pos, 0.0);
    assert_eq!(phys_neg, 0.0);
    assert_eq!(pct, 1.0, "damage multiplier defaults to 1x");
}

/// Item 2848 is a one-hand mace with a delay of 2.6 seconds on every client.
#[test]
fn a_weapon_in_the_off_hand_has_damage() {
    let env = env();
    let damage = |weapons: &[i32]| -> (f64, f64, f64, f64) {
        let mut state = env.state().borrow_mut();
        state.player.equipped_items.clear();
        for &slot in weapons {
            let mace = wow_ui_sim::lua_api::state::EquippedItem::new(2848);
            state.player.equipped_items.insert(slot, mace);
        }
        drop(state);
        env.eval(
            r#"
            local mainMin, mainMax, offMin, offMax = UnitDamage("player")
            return mainMin, mainMax, offMin, offMax
            "#,
        )
        .unwrap()
    };
    let unarmed = damage(&[]);
    let one = damage(&[16]);
    let two = damage(&[16, 17]);
    assert!(one.0 > unarmed.0, "the weapon adds damage");
    assert_eq!((unarmed.2, unarmed.3), (0.0, 0.0));
    assert_eq!((one.2, one.3), (0.0, 0.0));
    assert_eq!((two.0, two.1), (one.0, one.1));
    assert!(0.0 < two.2 && two.2 < two.3);
    assert!(two.3 < two.1, "the off hand has less damage");
}

#[cfg(feature = "client-mists")]
#[test]
fn unit_ranged_damage_returns_legacy_ranged_shape() {
    let env = env();
    let (speed, min_dmg, max_dmg, pos, neg, pct): (f64, f64, f64, f64, f64, f64) =
        env.eval(r#"return UnitRangedDamage("player")"#).unwrap();
    assert!(speed > 0.0);
    assert!(min_dmg > 0.0);
    assert!(max_dmg >= min_dmg);
    assert_eq!(pos, 0.0);
    assert_eq!(neg, 0.0);
    assert_eq!(pct, 1.0);
}

#[cfg(feature = "client-mists")]
#[test]
fn legacy_weapon_speed_and_ranged_attack_are_numeric() {
    let env = env();
    let (main_speed, off_speed, ranged_base, ranged_mod): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local mainSpeed, offSpeed = UnitAttackSpeed("player")
            local rangedBase, rangedMod = UnitRangedAttack("player")
            return mainSpeed, offSpeed, rangedBase, rangedMod
            "#,
        )
        .unwrap();
    assert!(main_speed > 0.0);
    assert!(off_speed > 0.0);
    assert!(ranged_base > 0.0);
    assert_eq!(ranged_mod, 0.0);
}

// ── Defense / Dodge / Parry ───────────────────────────────────────────────────

/// Clean-room answer 274: the modern clients have no `UnitDefense`, and Retail has no
/// `UnitDefenseSkill`. The Classic clients: `tests/unit_attack_both_hands.rs`.
#[cfg(modern_retail_api)]
#[test]
fn defense_globals_exist_only_where_the_client_has_them() {
    let types: (String, String) = env()
        .eval("return type(UnitDefense), type(UnitDefenseSkill)")
        .unwrap();
    let skill = if cfg!(ptr_forever_api) {
        "function"
    } else {
        "nil"
    };
    assert_eq!(types, ("nil".into(), skill.into()));
}

/// The player has no Defense skill line here, so the level gives no value.
#[cfg(ptr_forever_api)]
#[test]
fn defense_skill_uses_the_level_only_for_other_units() {
    let env = env();
    env.exec(
        r#"
        local function check(unit, base)
            local first, second = UnitDefenseSkill(unit)
            assert(first == base and second == 0, unit .. ': ' .. first .. ', ' .. second)
        end
        assert(UnitLevel('player') > 0)
        check('player', 0)
        check('mouseover', 0)
        check('no such unit', 0)
        A_Admin.SetTarget('Kobold', 23, 1, true)
        check('target', 115)
        for _, bad in ipairs({false, {}}) do
            local ok, message = pcall(UnitDefenseSkill, bad)
            assert(not ok and message:find('Usage: local base, modifier = UnitDefenseSkill(unit)', 1, true))
        end
        local ok, message = pcall(UnitDefenseSkill)
        assert(not ok and message:find('Usage: local base, modifier = UnitDefenseSkill(unit)', 1, true))
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(modern_retail_api))]
fn unit_dodge_and_parry_return_base_percents() {
    let env = env();
    let (dodge, parry): (f64, f64) = env
        .eval(r#"return UnitDodge("player"), UnitParry("player")"#)
        .unwrap();
    assert!(dodge >= 5.0, "dodge starts at the 5% baseline");
    assert!(parry >= 5.0, "parry starts at the 5% baseline");
}

// ── Reaction ──────────────────────────────────────────────────────────────────

#[test]
fn unit_reaction_player_to_self_is_friendly() {
    let env = env();
    let reaction: i32 = env
        .eval(r#"return UnitReaction("player", "player")"#)
        .unwrap();
    assert_eq!(reaction, 5);
}

#[test]
fn unit_reaction_is_nil_if_a_unit_does_not_exist() {
    let env = env();
    env.exec(
        r#"
        assert(UnitReaction("mouseover", "player") == nil)
        assert(UnitReaction("player", "mouseover") == nil)
        "#,
    )
    .unwrap();
}

/// See `docs/specs/unit-reaction.md`.
const EXPECT_RELATION: &str = r#"
    function expectRelation(unit, other, reaction, isEnemy, isFriend, canAttack)
        for _, pair in ipairs({ { unit, other }, { other, unit } }) do
            local a, b = unpack(pair)
            local found = { UnitReaction(a, b), UnitIsEnemy(a, b), UnitIsFriend(a, b),
                            UnitCanAttack(a, b), UnitCanAssist(a, b) }
            local wanted = { reaction, isEnemy, isFriend, canAttack, isFriend }
            for index = 1, 5 do
                assert(found[index] == wanted[index],
                    a .. " " .. b .. " " .. index .. " " .. tostring(found[index]))
            end
        end
    end
"#;

#[test]
fn a_relation_reads_both_units_in_both_directions() {
    let env = env();
    env.exec(EXPECT_RELATION).unwrap();
    env.exec(
        r#"
        A_Admin.SetPartySize(1)
        A_Admin.SetTarget("Hogger", 11, 1, true)
        A_Admin.SetFocus("Gnoll", 10, 1, true)
        expectRelation("player", "target", 2, true, false, true)
        expectRelation("party1", "target", 2, true, false, true)
        expectRelation("player", "party1", 5, false, true, false)
        expectRelation("target", "focus", 5, false, true, false)
        ClearTarget()
        assert(not UnitIsFriend("player", "target") and not UnitCanAssist("target", "player"))
        assert(not UnitIsEnemy("player", "target") and not UnitCanAttack("player", "target"))
        "#,
    )
    .unwrap();
}

#[test]
fn the_reaction_gives_the_selection_color() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetTarget("Hogger", 11, 1, true)
        for reaction, wanted in pairs({ [2] = "0 1 0 0 1", [3] = "1 1 0.505882 0 1", [4] = "2 1 1 0 1", [5] = "3 0 1 0 1" }) do
            A_Admin.SetTargetType(nil, nil, reaction)
            local found = ("%d %g %g %g %g"):format(UnitSelectionType("target"), UnitSelectionColor("target"))
            assert(found == wanted, reaction .. ": " .. found)
            assert(UnitIsEnemy("player", "target") == (reaction == 2), reaction)
        end
        A_Admin.SetPartySize(1)
        for unit, types in pairs({ player = "12 12", party1 = "4 6", mouseover = "4 5" }) do
            local found = UnitSelectionType(unit) .. " " .. UnitSelectionType(unit, true)
            assert(found == types, unit .. ": " .. found)
        end
        "#,
    )
    .unwrap();
}

// ── Health / Power max ────────────────────────────────────────────────────────

#[test]
fn unit_health_max_reads_player_health_max() {
    let env = env();
    env.state().borrow_mut().player.health_max = 500_000;
    let hp: i32 = env.eval(r#"return UnitHealthMax("player")"#).unwrap();
    assert_eq!(hp, 500_000);
}

#[test]
fn unit_power_max_returns_only_maximum() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player.power_max = 1000;
        st.player.power_type = 3; // ENERGY
    }
    let (count, max): (i32, i32) = env
        .eval(r#"return select('#', UnitPowerMax("player")), UnitPowerMax("player")"#)
        .unwrap();
    assert_eq!(count, 1, "UnitPowerMax returns a maximum, not a power type");
    assert_eq!(max, 1000);
}

#[test]
fn unit_power_max_returns_requested_secondary_pool_only() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player.power_max = 1000;
        st.player.power_type = 0;
        st.player
            .secondary_powers
            .insert(9, SecondaryPowerState { current: 3, max: 5 });
    }
    let holy_max: i32 = env.eval(r#"return UnitPowerMax("player", 9)"#).unwrap();
    assert_eq!(holy_max, 5);
}

// ── XP / XPMax ────────────────────────────────────────────────────────────────

#[test]
fn unit_xp_reads_player_state() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player.xp = 12_345;
        st.player.xp_max = 200_000;
    }
    let (xp, xp_max): (i64, i64) = env
        .eval(r#"return UnitXP("player"), UnitXPMax("player")"#)
        .unwrap();
    assert_eq!(xp, 12_345);
    assert_eq!(xp_max, 200_000);
}

#[test]
fn unit_xp_zero_for_non_player_units() {
    let env = env();
    env.state().borrow_mut().player.xp = 999;
    let (xp, xp_max): (i64, i64) = env
        .eval(r#"return UnitXP("target"), UnitXPMax("target")"#)
        .unwrap();
    assert_eq!(xp, 0);
    assert_eq!(xp_max, 0);
}

// ── UnitStat ──────────────────────────────────────────────────────────────────

#[test]
fn unit_stat_indexes_map_to_strength_agility_stamina_intellect() {
    let env = env();
    let (strength, agility, stamina, intellect, unused): (f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local s = select(1, UnitStat("player", 1))
            local a = select(1, UnitStat("player", 2))
            local st = select(1, UnitStat("player", 3))
            local i = select(1, UnitStat("player", 4))
            local bogus = select(1, UnitStat("player", 99))
            return s, a, st, i, bogus
            "#,
        )
        .unwrap();
    assert!(strength > 0.0);
    assert!(agility > 0.0);
    assert!(stamina > 0.0);
    assert!(intellect > 0.0);
    assert_eq!(unused, 0.0, "unknown stat indexes return 0");
}

// ── UnitResistance ────────────────────────────────────────────────────────────

#[test]
fn unit_resistance_without_race_or_item_bonus_is_zero() {
    let env = env();
    env.state().borrow_mut().player.equipped_items.clear();
    let (base, res, pos, neg): (i32, i32, i32, i32) =
        env.eval(r#"return UnitResistance("player", 2)"#).unwrap();
    assert_eq!((base, res, pos, neg), (0, 0, 0, 0));
}

// ── PaperDoll helpers ────────────────────────────────────────────────────────

#[test]
fn attack_power_for_stat_is_defined_for_strength_and_agility() {
    let env = env();
    let (str_ap, agi_ap, int_ap): (f64, f64, f64) = env
        .eval(
            r#"
            return GetAttackPowerForStat(1, 150),
                   GetAttackPowerForStat(2, 120),
                   GetAttackPowerForStat(4, 999)
            "#,
        )
        .unwrap();
    // Forever has class-based AP; Retail uses the seeded Protection spec.
    assert_eq!(
        str_ap,
        if cfg!(feature = "client-wowforever") {
            300.0
        } else {
            150.0
        }
    );
    assert_eq!(agi_ap, 0.0);
    assert_eq!(int_ap, 0.0);
}

#[test]
fn paperdoll_attribute_helpers_return_numbers() {
    let env = env();
    let (dodge_from_attr, parry_from_attr): (f64, f64) = env
        .eval(r#"return GetDodgeChanceFromAttribute(), GetParryChanceFromAttribute()"#)
        .unwrap();
    assert!(dodge_from_attr >= 0.0);
    assert!(parry_from_attr >= 0.0);
}

#[test]
fn paperdoll_health_and_ap_sp_helpers_are_available() {
    let env = env();
    let (stamina, hp_max, hp_per_stam, health_mod, health_mod_percent, ap_to_sp, sp_to_ap): (
        f64,
        f64,
        f64,
        f64,
        f64,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            return select(1, UnitStat("player", 3)),
                   UnitHealthMax("player"),
                   UnitHPPerStamina("player"),
                   GetUnitMaxHealthModifier("player"),
                   GetUnitTotalModifiedMaxHealthPercent("player"),
                   HasAPEffectsSpellPower(),
                   HasSPEffectsAttackPower()
            "#,
        )
        .unwrap();
    let projected_hp = stamina * hp_per_stam * health_mod;
    assert!(
        (projected_hp - hp_max).abs() <= 0.5,
        "paperdoll stamina projection should match UnitHealthMax"
    );
    assert!(hp_per_stam > 0.0);
    assert!(health_mod > 0.0);
    assert_eq!(health_mod_percent, 0.0);
    assert_eq!(
        ap_to_sp,
        !cfg!(feature = "client-wowforever"),
        "only Retail's seeded Protection spec enables AP-to-SP"
    );
    assert!(!sp_to_ap);
}

#[test]
fn paperdoll_helpers_track_primary_stat_by_spec() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        // Two class-only records, with distinct strength/agility contributions.
        env.exec(
            r#"
            A_Admin.SetPlayerClass(4); A_Admin.SetSpec(1)
            assert(GetAttackPowerForStat(1, 200) == 200 and GetAttackPowerForStat(2, 120) == 120)
            assert(not HasAPEffectsSpellPower())
            A_Admin.SetPlayerClass(8); A_Admin.SetSpec(1)
            assert(GetAttackPowerForStat(1, 200) == 200 and GetAttackPowerForStat(2, 120) == 0)
            assert(not HasAPEffectsSpellPower())
        "#,
        )
        .unwrap();
        return;
    }
    {
        let mut st = env.state().borrow_mut();
        st.player.class_index = 11; // Druid
        st.player.active_spec_index = 2; // Feral (Agility)
    }
    let (str_ap, agi_ap, ap_to_sp): (f64, f64, bool) = env
        .eval(
            r#"
            return GetAttackPowerForStat(1, 200),
                   GetAttackPowerForStat(2, 200),
                   HasAPEffectsSpellPower()
            "#,
        )
        .unwrap();
    assert_eq!(str_ap, 0.0);
    assert_eq!(agi_ap, 200.0);
    assert!(ap_to_sp);
}

#[test]
fn paperdoll_helpers_disable_ap_to_sp_on_intellect_spec() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player.class_index = 2; // Paladin
        st.player.active_spec_index = 1; // Holy on Retail; class-only Paladin on Forever.
    }
    let (spec_id, primary_stat): (i32, i32) = env
        .eval(
            r#"
        local id, _, _, _, _, stat = C_SpecializationInfo.GetSpecializationInfo(1)
        return id, stat
    "#,
        )
        .unwrap();
    let (expected_id, expected_stat, expected_str_ap) = if cfg!(feature = "client-wowforever") {
        (1486, 0, 400.0) // Camelot: two melee AP per Strength, no spec primary stat.
    } else {
        (65, 4, 0.0) // Holy: Intellect primary, no Strength contribution.
    };
    assert_eq!((spec_id, primary_stat), (expected_id, expected_stat));
    let (str_ap, int_ap, ap_to_sp, sp_to_ap): (f64, f64, bool, bool) = env
        .eval(
            r#"
        return GetAttackPowerForStat(1, 200), GetAttackPowerForStat(4, 200),
               HasAPEffectsSpellPower(), HasSPEffectsAttackPower()
    "#,
        )
        .unwrap();
    assert_eq!(str_ap, expected_str_ap);
    assert_eq!(int_ap, 0.0);
    assert!(!ap_to_sp);
    assert!(!sp_to_ap);
}

// ── Unknown unit tokens ───────────────────────────────────────────────────────

#[test]
fn stats_for_unknown_unit_fall_back_to_zero() {
    let env = env();
    let (armor, ap, damage_min): (i32, i32, f64) = env
        .eval(
            r#"
            local _, armor = UnitArmor("unknown_unit")
            local ap = UnitAttackPower("unknown_unit")
            local min_dmg = UnitDamage("unknown_unit")
            return armor, ap, min_dmg
            "#,
        )
        .unwrap();
    assert_eq!(armor, 0);
    assert_eq!(ap, 0);
    assert_eq!(damage_min, 0.0);
}

#[test]
fn paper_doll_defensive_chance_globals_return_numbers() {
    let env = env();
    let (dodge, parry, block, shield_block): (f64, f64, f64, f64) = env
        .eval(r#"return GetDodgeChance(), GetParryChance(), GetBlockChance(), GetShieldBlock()"#)
        .unwrap();

    assert!(dodge >= 0.0, "dodge={dodge}");
    assert!(parry >= 0.0, "parry={parry}");
    assert!(block >= 0.0, "block={block}");
    assert!(shield_block >= 0.0, "shield block={shield_block}");
}
