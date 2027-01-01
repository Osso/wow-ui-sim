//! Integration tests for `src/lua_api/globals/real/pet_stats.rs`.

use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── GetPetExperience ──────────────────────────────────────────────────────────

#[test]
fn get_pet_experience_defaults_zero() {
    let env = env();
    let (xp, xp_max): (i32, i32) = env.eval("return GetPetExperience()").unwrap();
    assert_eq!(xp, 0);
    assert_eq!(xp_max, 0);
}

#[test]
fn get_pet_experience_reads_pet_state() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.pet.xp = 12_000;
        st.pet.xp_max = 50_000;
    }
    let (xp, xp_max): (i32, i32) = env.eval("return GetPetExperience()").unwrap();
    assert_eq!(xp, 12_000);
    assert_eq!(xp_max, 50_000);
}

// ── GetPetHappiness ───────────────────────────────────────────────────────────

#[cfg(modern_retail_api)]
#[test]
fn get_pet_happiness_absent_after_4_1_0() {
    let env = env();
    let absent: bool = env
        .eval("return rawget(_G, 'GetPetHappiness') == nil and GetPetHappiness == nil")
        .unwrap();
    assert!(absent);
}

/// Clean-room answer 161: always three values, on Mists `nil, 100, 0` without a hunter pet.
/// INFERRED: the same on Era and Anniversary. Wrath and Forever give the stored numbers.
#[cfg(not(modern_retail_api))]
#[test]
fn get_pet_happiness_has_three_values_without_a_pet() {
    let env = env();
    let expected = if cfg!(feature = "client-wrath") {
        "0 0 0"
    } else {
        "nil 100 0"
    };
    assert_eq!(pet_happiness(&env), expected);
}

#[cfg(not(modern_retail_api))]
#[test]
fn get_pet_happiness_reads_the_state_of_a_hunter_pet() {
    const WARLOCK: i32 = 9;
    const HUNTER: i32 = 3;
    let env = env();
    let read_as = |class| {
        {
            let mut st = env.state().borrow_mut();
            st.player.class_index = class;
            st.pet.icon = Some("fixture".into());
            st.pet.happiness = 3; // Happy
            st.pet.damage_percent = 125;
            st.pet.loyalty_rate = 5;
        }
        pet_happiness(&env)
    };
    let stored = "3 125 5";
    let missing = "nil 100 0";
    let (warlock, hunter) = if cfg!(feature = "client-mists") {
        // `Classic/PetFrame.lua:171`: "disabled (e.g., Cata+), then happiness should be nil".
        (missing, missing)
    } else if cfg!(feature = "client-wrath") {
        (stored, stored)
    } else {
        (missing, stored)
    };
    assert_eq!(read_as(WARLOCK), warlock);
    assert_eq!(read_as(HUNTER), hunter);
}

#[cfg(not(modern_retail_api))]
fn pet_happiness(env: &WowLuaEnv) -> String {
    env.eval(
        "assert(select('#', GetPetHappiness()) == 3); \
         local happiness, damage, loyalty = GetPetHappiness(); \
         return tostring(happiness) .. ' ' .. damage .. ' ' .. loyalty",
    )
    .unwrap()
}

// ── GetPetLoyalty ─────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn get_pet_loyalty_nil_when_label_empty() {
    let env = env();
    let v: Option<String> = env.eval("return GetPetLoyalty()").unwrap();
    assert_eq!(v, None);
}

#[test]
#[cfg(not(modern_retail_api))]
fn get_pet_loyalty_reads_pet_state() {
    let env = env();
    env.state().borrow_mut().pet.loyalty_label = "Devoted".into();
    let label: String = env.eval("return GetPetLoyalty()").unwrap();
    assert_eq!(label, "Devoted");
}

// ── GetPetTimeInCombat ────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn get_pet_time_in_combat_defaults_zero() {
    let env = env();
    let seconds: i32 = env.eval("return GetPetTimeInCombat()").unwrap();
    assert_eq!(seconds, 0);
}

#[test]
#[cfg(not(modern_retail_api))]
fn get_pet_time_in_combat_reads_pet_state() {
    let env = env();
    env.state().borrow_mut().pet.time_in_combat = 45;
    let seconds: i32 = env.eval("return GetPetTimeInCombat()").unwrap();
    assert_eq!(seconds, 45);
}

#[test]
fn pet_stats_globals_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/pet_stats.rs").exists()
            && !source_path("crates").read_dir().unwrap().any(|dir| dir
                .unwrap()
                .path()
                .join("src/lua_api/globals/pet_stats.rs")
                .exists()),
        "pet-stat globals are modeled through SimState and belong under globals::real",
    );
    assert!(
        source_path("crates/sim-combat/src/lua_api/globals/real/pet_stats.rs").exists(),
        "pet-stat globals should stay classified as real modeled Lua globals",
    );
}

// ── GetPetSpellBonusDamage ───────────────────────────────────────────────────

#[test]
fn get_pet_spell_bonus_damage_defaults_zero() {
    let env = env();
    let bonus: i32 = env.eval("return GetPetSpellBonusDamage()").unwrap();
    assert_eq!(bonus, 0);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_pet_presentation_tracks_summoned_state() {
    let env = env();
    let path = crate::common::blizzard_ui_dir().join("Blizzard_FrameXML/PetHappiness.lua");
    env.exec_named(
        &std::fs::read_to_string(&path).unwrap(),
        &format!("@{}", path.display()),
    )
    .unwrap();
    env.exec("assert(select('#', C_PetInfo.GetPetHappiness()) == 0); assert(select('#', C_PetInfo.GetPetLoyalty()) == 0); assert(select('#', C_PetInfo.GetPetTalentTree()) == 0); assert(#C_PetInfo.GetPetFoodTypes() == 0); assert(not C_PetInfo.CanPetEatItem(6303))").unwrap();
    for (happiness, damage, rate, food, item, name, points, scene) in [
        (1, 75, -4, "Fish", 6303, "Pet One", 12, 11),
        (3, 125, 5, "Meat", 2672, "Pet Two", 32, 12),
    ] {
        let mut sim = env.state().borrow_mut();
        let pet = &mut sim.pet;
        pet.icon = Some("fixture".into());
        pet.happiness = happiness;
        pet.damage_percent = damage;
        pet.loyalty_rate = rate;
        pet.loyalty_label = name.into();
        pet.forever.food_types = vec![food.into()];
        pet.forever.edible_items = [item].into();
        pet.forever.talent_tree = Some(name.into());
        pet.forever.total_training_points = points;
        pet.forever.used_training_points = points / 2;
        pet.forever.model_scene_id = scene;
        pet.reaction = 1;
        drop(sim);
        assert_forever_pet_presentation(
            &env,
            (happiness, damage, rate),
            food,
            item,
            name,
            points,
            scene,
        );
    }
}

#[cfg(feature = "client-wowforever")]
fn assert_forever_pet_presentation(
    env: &WowLuaEnv,
    stats: (i32, i32, i32),
    food: &str,
    item: u32,
    name: &str,
    points: i32,
    scene: u32,
) {
    let actual: (i32, i32, i32) = env
        .eval("return PetHappinessIndicatorMixin:GetHappinessStats()")
        .unwrap();
    assert_eq!(actual, stats);
    env.exec(&format!(
        r#"
        assert(C_PetInfo.GetPetFoodTypes()[1] == '{food}')
        assert(C_PetInfo.CanPetEatItem({item}) and not C_PetInfo.CanPetEatItem(6948))
        assert(C_PetInfo.GetPetLoyalty() == '{name}')
        assert(C_PetInfo.GetPetTalentTree() == '{name}')
        local total, used = C_PetInfo.GetPetTrainingPoints()
        assert(total == {points} and used == total / 2)
        assert(C_PetInfo.GetPetUIModelSceneID() == {scene})
        C_PetInfo.PetAssistMode()
    "#
    ))
    .unwrap();
    assert_eq!(env.state().borrow().pet.reaction, 3);
}
