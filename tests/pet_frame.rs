//! The original `PetFrame` and pet action bar follow the pet. Wrath: `wrath_macro_commands.rs`.
#![cfg(not(feature = "client-wrath"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

const GIVE_PET: &str = r#"
    A_Admin.SetPet({
        icon = "Interface/Icons/Ability_Hunter_Pet_Wolf", name = "Rex",
        level = 12, health = 300, healthMax = 400,
        power = 60, powerMax = 100, powerType = 2,
        happiness = 3, damagePercent = 125, loyaltyRate = 5,
    })
"#;

/// Retail has no happiness icon.
const HAPPINESS_SHOWN: &str =
    "return PetFrameHappiness ~= nil and PetFrameHappiness:IsShown() == true";

fn game_ui() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    env.state().borrow_mut().lua_errors.clear();
    env
}

const HUNTER: i32 = 3;

fn set_class(env: &WowLuaEnv, class: i32) {
    env.state().borrow_mut().player.class_index = class;
}

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap();
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_pet_frame_shows_the_supplied_pet() {
    let env = game_ui();
    set_class(&env, HUNTER);
    run(
        &env,
        "assert(not PetFrame:IsShown() and not PetUsesPetFrame())",
    );
    run(&env, GIVE_PET);
    run(
        &env,
        r#"
        assert(PetFrame:IsVisible() and PetName:GetText() == "Rex", PetName:GetText())
        assert(PetFrameHealthBar:GetValue() == 300)
        assert(select(2, PetFrameHealthBar:GetMinMaxValues()) == 400)
        assert(PetFrameManaBar:GetValue() == 60)
        assert(select(2, PetFrameManaBar:GetMinMaxValues()) == 100)
        assert(UnitHealth("player") ~= 300)
        assert(PetPortrait:GetTexture() ~= nil)
        "#,
    );
    // On Retail the pet has the level of its owner.
    let level = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        env.eval("return UnitLevel('player')").unwrap()
    } else {
        12
    };
    assert_eq!(env.eval::<i32>("return UnitLevel('pet')").unwrap(), level);
    let has_happiness = !cfg!(any(feature = "client-mists", feature = "client-retail"));
    let happiness_shown: bool = env.eval(HAPPINESS_SHOWN).unwrap();
    assert_eq!(happiness_shown, has_happiness);
    run(&env, "A_Admin.ClearPet() assert(not PetFrame:IsShown())");
}

#[test]
fn the_pet_of_a_warlock_has_no_happiness_icon() {
    let env = game_ui();
    set_class(&env, 9);
    run(&env, GIVE_PET);
    run(
        &env,
        r#"
        assert(PetFrame:IsVisible())
        assert(HasPetUI() and not select(2, HasPetUI()))
        "#,
    );
    assert!(!env.eval::<bool>(HAPPINESS_SHOWN).unwrap());
}

#[test]
fn the_pet_action_bar_follows_the_pet() {
    let env = game_ui();
    run(&env, "assert(not PetActionBar:IsShown())");
    run(&env, GIVE_PET);
    run(
        &env,
        r#"
        local buttons = PetActionBar.actionButtons
        assert(PetActionBar:IsShown())
        assert(buttons[1].tooltipName == PET_ACTION_ATTACK and IsPetAttackAction(1))
        assert(buttons[2]:GetChecked() and not buttons[3]:GetChecked(), "follow")
        assert(buttons[9]:GetChecked() and not buttons[10]:GetChecked(), "defensive")
        assert(not select(1, GetPetActionInfo(4)))
        A_Admin.ClearPet()
        assert(not PetActionBar:IsShown() and not PetHasActionBar())
        "#,
    );
}

/// The attack order in a slot counts with a pet, also while the pet does not attack.
#[test]
fn an_attack_slot_is_an_attack_action_only_with_a_pet() {
    let env = game_ui();
    run(
        &env,
        r#"
        A_Admin.SetPetActionSlot(1, "PET_ACTION_ATTACK", "PET_ATTACK_TEXTURE", nil, nil, true)
        assert(GetPetActionInfo(1) == "PET_ACTION_ATTACK" and not IsPetAttackAction(1))
        "#,
    );
    run(&env, GIVE_PET);
    run(
        &env,
        "assert(IsPetAttackAction(1) and not IsPetAttackAction(2) and not IsPetAttackAction(0))",
    );
}

#[test]
fn a_click_on_the_pet_bar_gives_the_order_or_the_stance() {
    let env = game_ui();
    run(&env, GIVE_PET);
    run(
        &env,
        r#"
        local buttons = PetActionBar.actionButtons
        A_Admin.SetTarget("Creature", 20, 1, true)
        CastPetAction(1)
        assert(buttons[1]:GetChecked() and not buttons[2]:GetChecked(), "attack")
        CastPetAction(3)
        assert(buttons[3]:GetChecked() and not buttons[1]:GetChecked(), "stay")
        CastPetAction(10)
        assert(buttons[10]:GetChecked() and not buttons[9]:GetChecked(), "passive")
        "#,
    );
}

/// Clean-room answer 161: `PET_UI_CLOSE` only for a new hunter pet, `PET_UI_UPDATE` only with a pet.
#[test]
fn a_pet_change_sends_the_events_of_the_new_pet() {
    let env = WowLuaEnv::new().expect("env");
    event_log::install(&env);
    let hunter_pet = [
        "PET_UI_CLOSE",
        "UNIT_PET|player",
        "PET_BAR_UPDATE",
        "PET_UI_UPDATE",
    ];
    let other_pet = &hunter_pet[1..];
    let no_pet = &hunter_pet[1..3];
    for (class, change, expected) in [
        (HUNTER, GIVE_PET, &hunter_pet[..]),
        (HUNTER, GIVE_PET, &hunter_pet[..]),
        (HUNTER, "A_Admin.ClearPet()", no_pet),
        (9, GIVE_PET, other_pet),
        (9, "A_Admin.ClearPet()", no_pet),
    ] {
        set_class(&env, class);
        event_log::take(&env);
        env.exec(change).unwrap();
        assert_eq!(event_log::take(&env), expected, "class {class}: {change}");
    }
    env.exec("A_Admin.ClearPet()").unwrap();
    assert!(event_log::take(&env).is_empty(), "there was no pet");
}

#[test]
fn a_supplied_pet_action_updates_the_bar_before_the_pet_frame() {
    let env = WowLuaEnv::new().expect("env");
    event_log::install(&env);
    env.exec("A_Admin.SetPetActionSlot(1, 'Claw', 'icon', 16827)")
        .unwrap();
    assert_eq!(event_log::take(&env), ["PET_BAR_UPDATE", "PET_UI_UPDATE"]);
}
