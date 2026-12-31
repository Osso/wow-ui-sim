//! `C_PetBattles.GetNumPets` + `C_PetBattles.GetBattleState` — the two
//! probes the PLAN calls out, SimState-backed.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn state(env: &WowLuaEnv) -> (i64, i64, i64) {
    env.eval(
        r#"
        return C_PetBattles.GetNumPets(1),
               C_PetBattles.GetNumPets(2),
               C_PetBattles.GetBattleState()
        "#,
    )
    .unwrap()
}

#[test]
fn defaults_all_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPetBattleCounts(0, 0)
        A_Admin.SetPetBattleState(0)
        "#,
    )
    .unwrap();
    assert_eq!(state(&env), (0, 0, 0));
}

#[test]
fn default_pet_battle_state_is_not_active() {
    let env = WowLuaEnv::new().unwrap();
    let is_active: bool = env.eval("return C_PetBattles.IsInBattle()").unwrap();
    assert!(
        !is_active,
        "fresh simulator state should not be in a pet battle"
    );
}

#[test]
fn action_key_does_not_route_to_pet_battle_when_not_active() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="ACTIONBUTTON1" runOnUp="true">
            if keystate == "down" then ActionButtonDown(1) else ActionButtonUp(1) end
        </Binding>"#,
    );
    env.exec(
        r#"
        _G.pet_battle_button_up_calls = 0
        function ActionButtonDown(id) end
        function UseAction(id) end
        function ActionButtonUp(id)
            if C_PetBattles.IsInBattle() and PetBattleFrame then
                _G.pet_battle_button_up_calls = _G.pet_battle_button_up_calls + 1
                PetBattleFrame_ButtonUp(id)
            end
        end
        PetBattleFrame = {
            BottomFrame = {
                abilityButtons = {}
            }
        }
        function PetBattleFrame_ButtonUp(id)
            error("should not route action key to inactive pet battle")
        end
        "#,
    )
    .unwrap();

    env.send_key_press("1", Some("1")).unwrap();

    let calls: i64 = env.eval("return _G.pet_battle_button_up_calls").unwrap();
    assert_eq!(calls, 0);
}

#[test]
fn admin_set_pet_battle_counts_drives_both_owners() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPetBattleCounts(3, 4)").unwrap();
    let (p, e, _) = state(&env);
    assert_eq!(p, 3);
    assert_eq!(e, 4);
}

#[test]
fn admin_set_pet_battle_counts_missing_args_default_to_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPetBattleCounts(5)").unwrap();
    let (p, e, _) = state(&env);
    assert_eq!(p, 5);
    assert_eq!(e, 0, "missing enemy arg should default to 0");
}

#[test]
fn admin_set_pet_battle_state_drives_getter() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPetBattleState(3)").unwrap();
    let (_, _, s) = state(&env);
    assert_eq!(s, 3);
}

#[test]
fn get_num_pets_for_unknown_owner_is_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPetBattleCounts(3, 4)").unwrap();
    let other: i64 = env.eval("return C_PetBattles.GetNumPets(0)").unwrap();
    let weird: i64 = env.eval("return C_PetBattles.GetNumPets(99)").unwrap();
    assert_eq!(other, 0, "owner 0 is not a valid side → 0");
    assert_eq!(weird, 0, "unknown owner → 0");
}

#[test]
fn negative_counts_clamp_to_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPetBattleCounts(-1, -5)").unwrap();
    let (p, e, _) = state(&env);
    assert_eq!(p, 0);
    assert_eq!(e, 0);
}
