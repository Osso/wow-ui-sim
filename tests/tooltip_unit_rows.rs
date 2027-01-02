//! The rows of a unit tooltip on Retail, PTR and Forever. See `docs/specs/tooltip-unit-rows.md`.
#![cfg(modern_retail_api)]

use crate::common::panel_fixtures::setup_env;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::TargetInfo;

/// The rows of `GetUnit`, each as `type:text`.
fn rows(env: &WowLuaEnv, unit: &str) -> Vec<String> {
    let text: String = env
        .eval(&format!(
            r#"
            local rows = {{}}
            for index, line in ipairs(C_TooltipInfo.GetUnit("{unit}").lines) do
                rows[index] = line.type .. ":" .. line.leftText
            end
            return table.concat(rows, "|")
            "#
        ))
        .unwrap();
    text.split('|').map(str::to_owned).collect()
}

fn creature_rows(change: impl FnOnce(&mut TargetInfo)) -> Vec<String> {
    let env = setup_env();
    env.exec(r#"A_Admin.SetTarget("Gorehowl", 20, 1, true)"#)
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let target = sim.current_target.as_mut().unwrap();
        target.is_player = false;
        target.creature_type = "Beast".into();
        change(target);
    }
    rows(&env, "target")
}

#[test]
fn the_player_has_title_guild_kind_specialization_and_faction() {
    let env = setup_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.name = "Tester".into();
        sim.player.level = 42;
        sim.player.race_index = 0;
        sim.player.class_index = 2;
        sim.player.active_spec_index = 1;
        sim.player.pvp_actual = true;
        sim.world.guild_name = Some("Lantern Watch".into());
        sim.current_title = 7;
        sim.title_display_formats.insert(7, "Captain %s".into());
    }
    // A Forever class has no specializations to choose from.
    let class_row = if cfg!(feature = "client-wowforever") {
        "0:Paladin"
    } else {
        "0:Holy Paladin"
    };
    assert_eq!(
        rows(&env, "player"),
        [
            "2:Captain Tester",
            "0:Lantern Watch",
            "0:Level 42 Human (Player)",
            class_row,
            "0:Alliance",
            "0:PvP",
        ]
    );
}

#[test]
fn a_party_member_has_no_specialization_and_no_guild() {
    let env = setup_env();
    env.exec(
        r#"
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, "Jaina", 8, 35)
        "#,
    )
    .unwrap();
    let rows = rows(&env, "party1");
    assert_eq!(rows[0], "2:Jaina");
    assert!(
        rows[1].starts_with("0:Level 35 ") && rows[1].ends_with(" (Player)"),
        "{rows:?}"
    );
    assert_eq!(rows[2], "0:Mage");
}

#[test]
fn a_creature_has_its_type_and_no_class() {
    assert_eq!(creature_rows(|_| {}), ["2:Gorehowl", "0:Level 20 Beast"]);
}

#[test]
fn an_elite_creature_says_so() {
    let rows = creature_rows(|target| target.classification = "elite".into());
    assert_eq!(rows[1], "0:Level 20 Beast (Elite)");
}

#[test]
fn a_boss_hides_its_level() {
    let rows = creature_rows(|target| target.classification = "worldboss".into());
    assert_eq!(rows[1], "0:Level ?? Beast (Boss)");
}

#[test]
fn an_enemy_far_above_the_player_hides_its_level() {
    let rows = creature_rows(|target| target.level = 200);
    assert_eq!(rows[1], "0:Level ?? Beast");
}

#[test]
fn a_dead_creature_is_a_corpse() {
    let rows = creature_rows(|target| {
        target.health = 0;
        target.creature_type.clear();
    });
    assert_eq!(rows[1], "0:Level 20 (Corpse)");
}

/// Clean room answer 238.
#[test]
fn a_token_without_a_unit_gives_no_value() {
    let count: i32 = setup_env()
        .eval("return select('#', C_TooltipInfo.GetUnit('mouseover'))")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn the_threat_of_the_player_is_the_last_row() {
    let env = setup_env();
    env.exec(r#"A_Admin.SetTarget("Gorehowl", 20, 1, true)"#)
        .unwrap();
    let without_threat = rows(&env, "target");
    env.exec(r#"A_Admin.SetUnitThreatSituation("player", "target", 2, 85, 93, 1200, true, 110)"#)
        .unwrap();
    let with_threat = rows(&env, "target");
    assert_eq!(with_threat[..without_threat.len()], without_threat);
    assert_eq!(with_threat[without_threat.len()..], ["7:85% Threat"]);
    let level: f64 = env
        .eval(
            r#"
            local lines = C_TooltipInfo.GetUnit("target").lines
            return lines[#lines].threatLevel
            "#,
        )
        .unwrap();
    assert_eq!(level, 2.0);
}

#[test]
fn a_pet_names_its_owner() {
    let env = setup_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.name = "Tester".into();
        sim.player.level = 42;
        sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
        sim.pet.name = Some("Fang".into());
    }
    assert_eq!(
        rows(&env, "pet"),
        ["2:Fang", "16:Tester's Pet", "0:Level 42"]
    );
    env.state().borrow_mut().pet.creature_type_id = Some(3);
    assert_eq!(rows(&env, "pet")[2], "0:Level 42 Demon");
}

/// The stock health bar below the tooltip reads the unit by its GUID.
#[test]
fn the_guid_of_a_pet_gives_its_health_and_token() {
    let env = setup_env();
    env.exec(
        r#"
        A_Admin.SetPet({ icon = "icon", name = "Fang", level = 10, health = 30, healthMax = 120 })
        local guid = C_TooltipInfo.GetUnit("pet").healthGUID
        assert(guid and guid == UnitGUID("pet"))
        assert(UnitPercentHealthFromGUID(guid) == 0.25)
        assert(UnitTokenFromGUID(guid) == "pet")
        assert(UnitOwnerGUID == nil or UnitOwnerGUID("pet") == UnitGUID("player"))
        A_Admin.SetPet({ icon = "icon", name = "Claw", level = 10, health = 30, healthMax = 120 })
        assert(UnitGUID("pet") ~= guid and UnitTokenFromGUID(guid) == nil)
        A_Admin.ClearPet()
        assert(UnitGUID("pet") == nil)
        "#,
    )
    .unwrap();
}
