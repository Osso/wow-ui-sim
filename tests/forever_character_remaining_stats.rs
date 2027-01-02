//! Forever Camelot character-panel stat-row inputs, exercised through Lua.

#[cfg(feature = "client-wowforever")]
mod forever {
    use wow_ui_sim::lua_api::WowLuaEnv;
    use wow_ui_sim::lua_api::state::{EquippedItem, TargetInfo};

    fn env() -> WowLuaEnv {
        WowLuaEnv::new().expect("Forever environment")
    }

    fn item(item_id: u32) -> EquippedItem {
        EquippedItem::new(item_id)
    }

    #[test]
    fn spirit_constant_and_required_globals_have_forever_shapes() {
        let env = env();
        let (spirit, types, ranged_arity, defense_arity): (i32, bool, i32, i32) = env
            .eval(
                "local function count(...) return select('#', ...) end; \
                 return LE_UNIT_STAT_SPIRIT, \
                 type(IsDualWielding) == 'function' and type(IsRangedWeapon) == 'function' \
                 and type(GetOverrideAPBySpellPower) == 'function' \
                 and type(GetOverrideSpellPowerByAP) == 'function' \
                 and type(GetRangedHitModifier) == 'function' \
                 and type(GetArmorPenetration) == 'function' \
                 and type(GetSpellPenetration) == 'function' \
                 and type(UnitDefenseSkill) == 'function', \
                 count(GetRangedHaste()), count(UnitDefenseSkill('player'))",
            )
            .unwrap();
        assert_eq!(spirit, 5);
        assert!(types);
        assert_eq!((ranged_arity, defense_arity), (2, 2));
    }

    #[test]
    fn configured_modifiers_and_quiver_haste_are_returned_in_row_units() {
        let env = env();
        let baseline_haste: f64 = env.eval("return GetHaste()").unwrap();
        {
            let state = env.state();
            let mut sim = state.borrow_mut();
            let stats = &mut sim.player.stats;
            stats.ranged_hit_modifier_pct = 1.25;
            stats.armor_penetration = 250.0;
            stats.spell_penetration = 42.0;
            stats.spell_power_to_attack_power = 0.45;
            stats.attack_power_to_spell_power = 0.75;
            stats.quiver_haste_pct = 3.5;
        }
        let (hit, armor, spell, ap, sp, haste, quiver, melee): (
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
        ) = env
            .eval(
                "local haste, quiver = GetRangedHaste(); return GetRangedHitModifier(), \
             GetArmorPenetration(), GetSpellPenetration(), GetOverrideAPBySpellPower(), \
             GetOverrideSpellPowerByAP(), haste, quiver, GetHaste()",
            )
            .unwrap();
        assert_eq!((hit, armor, spell, ap, sp), (1.25, 250.0, 42.0, 0.45, 0.75));
        assert_eq!(
            (haste, quiver, melee),
            (baseline_haste, 3.5, baseline_haste)
        );
        let fresh = WowLuaEnv::new().expect("independent Forever environment");
        let (hit, armor, spell, ap, sp, quiver): (f64, f64, f64, f64, f64, f64) = fresh
            .eval("local _, q = GetRangedHaste(); return GetRangedHitModifier(), GetArmorPenetration(), GetSpellPenetration(), GetOverrideAPBySpellPower(), GetOverrideSpellPowerByAP(), q")
            .unwrap();
        assert_eq!(
            (hit, armor, spell, ap, sp, quiver),
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn ammo_predicate_resolves_player_class_without_equipment() {
        let env = env();
        env.state().borrow_mut().player.equipped_items.clear();
        for (class, expected) in [(1, true), (3, true), (4, true), (2, false), (8, false)] {
            env.state().borrow_mut().player.class_index = class;
            let result: (bool, bool, i32) = env.eval("return UnitUsesAmmo('player'), UnitUsesAmmo('self'), select('#', UnitUsesAmmo('player'))").unwrap();
            assert_eq!(result, (expected, expected, 1));
        }
        env.state().borrow_mut().current_target = Some(TargetInfo {
            unit_id: "target".into(),
            name: "Ammo subject".into(),
            class_index: 3,
            level: 20,
            health: 100,
            health_max: 100,
            power: 0,
            power_max: 0,
            power_type: 0,
            power_type_name: "MANA".into(),
            is_player: true,
            is_enemy: false,
            guid: "Player-2-3".into(),
            has_vehicle_ui: false,
            interaction: Default::default(),
            classification: "normal".into(),
            creature_type: "Humanoid".into(),
            race_index: None,
            reaction: 5,
        });
        assert!(env.eval::<bool>("return UnitUsesAmmo('target')").unwrap());
        env.state()
            .borrow_mut()
            .current_target
            .as_mut()
            .unwrap()
            .is_player = false;
        env.exec("assert(not UnitUsesAmmo('target')); assert(not UnitUsesAmmo('mouseover')); assert(not UnitUsesAmmo(123))").unwrap();
        for call in [
            "UnitUsesAmmo()",
            "UnitUsesAmmo(nil)",
            "UnitUsesAmmo(false)",
            "UnitUsesAmmo({})",
        ] {
            let error = env
                .exec(call)
                .expect_err("required string-compatible unit")
                .to_string();
            assert!(
                error.contains("Usage: local result = UnitUsesAmmo(unit)"),
                "{error}"
            );
        }
    }

    #[test]
    fn offhand_hit_modifier_reads_independent_state_without_a_weapon() {
        let env = env();
        assert_eq!(
            env.eval::<f64>("return GetOffhandHitModifier()").unwrap(),
            0.0
        );
        env.state().borrow_mut().player.equipped_items.remove(&17);
        for value in [1.25, -2.5] {
            {
                let state = env.state();
                let mut sim = state.borrow_mut();
                sim.player.stats.hit_modifier = 19.0;
                sim.player.stats.offhand_hit_modifier = value;
            }
            let (offhand, melee, count): (f64, f64, i32) = env
                .eval("return GetOffhandHitModifier(), GetHitModifier(), select('#', GetOffhandHitModifier())")
                .unwrap();
            assert_eq!((offhand, melee, count), (value, 19.0, 1));
        }
    }

    #[test]
    fn defense_skill_resolves_player_target_and_missing_unit() {
        let env = env();
        env.state().borrow_mut().player.level = 12;
        // The skill line gives the base, not the level. Rank 0 gives base 0.
        for (row, expected) in [
            ("rank=47, tempPoints=3, modifier=4", (50, 4)),
            ("rank=0, tempPoints=3, modifier=4", (0, 4)),
        ] {
            let skill: (i32, i32) = env
                .eval(&format!(
                    "A_Admin.SetSkillLines({{{{skillID=95, name='Defense', {row}}}}}); \
                     return UnitDefenseSkill('player')"
                ))
                .unwrap();
            assert_eq!(skill, expected);
        }
        env.state().borrow_mut().current_target = Some(TargetInfo {
            unit_id: "target".into(),
            name: "Target".into(),
            health: 100,
            health_max: 100,
            power: 0,
            power_max: 0,
            power_type: 0,
            power_type_name: "MANA".into(),
            is_player: false,
            is_enemy: true,
            guid: "Creature-0-0".into(),
            level: 23,
            class_index: 1,
            classification: "normal".into(),
            creature_type: "Humanoid".into(),
            race_index: None,
            reaction: 2,
            has_vehicle_ui: false,
            interaction: Default::default(),
        });
        let (target, target_mod, missing, missing_mod): (i32, i32, i32, i32) = env
            .eval("local a, b = UnitDefenseSkill('target'); local c, d = UnitDefenseSkill('mouseover'); return a, b, c, d")
            .unwrap();
        assert_eq!((target, target_mod, missing, missing_mod), (115, 0, 0, 0));
    }

    #[test]
    fn relic_slot_follows_player_class_transitions_and_aliases() {
        let env = env();
        for (class, expected) in [
            (2, true),
            (7, true),
            (11, true),
            (1, false),
            (6, false),
            (0, false),
        ] {
            env.state().borrow_mut().player.class_index = class;
            let (player, alias): (bool, bool) = env
                .eval("return UnitHasRelicSlot('player'), UnitHasRelicSlot('self')")
                .unwrap();
            assert_eq!((player, alias), (expected, expected), "class {class}");
        }
    }

    #[test]
    fn relic_slot_resolves_target_focus_and_unknown_unit() {
        let env = env();
        {
            let state = env.state();
            let mut sim = state.borrow_mut();
            sim.player.class_index = 2;
            sim.current_target = Some(TargetInfo {
                unit_id: "target".into(),
                name: "Shaman".into(),
                class_index: 7,
                level: 20,
                health: 100,
                health_max: 100,
                power: 100,
                power_max: 100,
                power_type: 0,
                power_type_name: "MANA".into(),
                is_player: true,
                is_enemy: false,
                guid: "Player-0-1".into(),
                classification: "normal".into(),
                creature_type: "Humanoid".into(),
                race_index: None,
                reaction: 5,
                has_vehicle_ui: false,
                interaction: Default::default(),
            });
            let mut focus = sim.current_target.as_ref().unwrap().clone();
            focus.unit_id = "focus".into();
            focus.name = "Warrior".into();
            focus.guid = "Player-0-2".into();
            focus.class_index = 1;
            sim.current_focus = Some(focus);
        }
        let (player, target, focus, unknown, pet): (bool, bool, bool, bool, bool) = env
            .eval("return UnitHasRelicSlot('player'), UnitHasRelicSlot('target'), UnitHasRelicSlot('focus'), UnitHasRelicSlot('absent'), UnitHasRelicSlot('pet')")
            .unwrap();
        assert_eq!(
            (player, target, focus, unknown, pet),
            (true, true, false, false, false)
        );
        {
            let state = env.state();
            let mut sim = state.borrow_mut();
            sim.current_target.as_mut().unwrap().class_index = 1;
            sim.current_focus.as_mut().unwrap().class_index = 11;
        }
        let (target, focus): (bool, bool) = env
            .eval("return UnitHasRelicSlot('target'), UnitHasRelicSlot('focus')")
            .unwrap();
        assert_eq!((target, focus), (false, true));
    }

    #[test]
    fn relic_slot_requires_unit_string_and_returns_one_boolean() {
        let env = env();
        let (arity, result_type, missing_ok, nil_ok, number_ok): (i32, String, bool, bool, bool) = env
            .eval("local function count(...) return select('#', ...) end; local a = pcall(UnitHasRelicSlot); local b = pcall(UnitHasRelicSlot, nil); local c = pcall(UnitHasRelicSlot, 12); return count(UnitHasRelicSlot('player')), type(UnitHasRelicSlot('player')), a, b, c")
            .unwrap();
        assert_eq!((arity, result_type.as_str()), (1, "boolean"));
        assert_eq!((missing_ok, nil_ok, number_ok), (false, false, false));
    }

    #[test]
    fn weapon_predicates_follow_equipment_metadata_and_removal() {
        let env = env();
        let (dual, ranged): (bool, bool) = env
            .eval("return IsDualWielding(), IsRangedWeapon()")
            .unwrap();
        assert_eq!((dual, ranged), (false, false));
        {
            let state = env.state();
            let mut sim = state.borrow_mut();
            sim.player.equipped_items.insert(16, item(935)); // one-hand weapon, invtype 13
            sim.player.equipped_items.insert(17, item(2217)); // shield, invtype 14
            sim.player.equipped_items.insert(18, item(2504)); // bow, invtype 15
        }
        let (dual, ranged): (bool, bool) = env
            .eval("return IsDualWielding(), IsRangedWeapon()")
            .unwrap();
        assert_eq!((dual, ranged), (false, true));
        env.state()
            .borrow_mut()
            .player
            .equipped_items
            .insert(17, item(2194)); // one-hand weapon, invtype 13
        let (dual, ranged): (bool, bool) = env
            .eval("return IsDualWielding(), IsRangedWeapon()")
            .unwrap();
        assert_eq!((dual, ranged), (true, true));
        env.state().borrow_mut().player.equipped_items.remove(&17);
        env.state().borrow_mut().player.equipped_items.remove(&18);
        let (dual, ranged): (bool, bool) = env
            .eval("return IsDualWielding(), IsRangedWeapon()")
            .unwrap();
        assert_eq!((dual, ranged), (false, false));
        env.state()
            .borrow_mut()
            .player
            .equipped_items
            .insert(18, item(2508)); // gun, ranged-right, invtype 26
        assert!(env.eval::<bool>("return IsRangedWeapon()").unwrap());
    }
}
