#![cfg(feature = "client-mists")]

use crate::common::{blizzard_ui_dir, load_game_startup_inventory};

use wow_ui_sim::c_api::pet_battle_runtime_model::{PetBattleAbility, PetBattleAbilityState};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::PetBattlePet;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn load_full_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn supply_battle(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let battle = &mut sim.pet_battles;
    battle.player_pets = vec![PetBattlePet {
        display_id: Some(1),
        ability_ids: vec![110, 111, 112],
        ..PetBattlePet::default_player()
    }];
    battle.enemy_pets = vec![PetBattlePet {
        display_id: Some(2),
        ..PetBattlePet::default_enemy()
    }];
    battle.num_pets_player = 1;
    battle.num_pets_enemy = 1;
    for (slot, id) in (1..).zip([110, 111, 112]) {
        battle.runtime.abilities.insert(
            id,
            PetBattleAbility {
                name: format!("Supplied ability {id}"),
                icon: 136116,
                max_cooldown: 0,
                description: "Supplied description".into(),
                num_turns: 1,
                pet_type: 1,
                no_strong_weak_hints: true,
            },
        );
        battle.runtime.ability_states.insert(
            (1, 1, slot),
            PetBattleAbilityState {
                usable: true,
                cooldown: 0,
                lockdown: 0,
            },
        );
    }
}

#[test]
fn mists_pet_journal_and_battle_pet_ui_render_and_interact() {
    let env = load_full_game_ui();
    supply_battle(&env);
    env.exec(
        r#"
        ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_PETS)
        if PetJournal == nil or PetJournal:IsShown() ~= true then
            error("PetJournal did not open")
        end

        local petID = C_PetJournal.GetPetInfoByIndex(1)
        if type(petID) ~= "string" or petID == "" then
            error("PetJournal first petID missing")
        end
        PetJournal_SelectPet(PetJournal, petID)
        if PetJournalPetCard.petID ~= petID then
            error("PetJournal card did not select pet")
        end
        if PetJournalPetCard.PetInfo.name:GetText() == nil then
            error("PetJournal card has no pet name")
        end

        A_Admin.SetPetBattleState(Enum.PetbattleState.WaitingPreBattle)
        PetBattleFrame_Display(PetBattleFrame)
        if PetBattleFrame:IsShown() ~= true then
            error("PetBattleFrame did not show")
        end

        PetBattleFrame_UpdateAssignedUnitFrames(PetBattleFrame)
        local allyName = C_PetBattles.GetName(Enum.BattlePetOwner.Ally, 1)
        if not allyName or PetBattleFrame.ActiveAlly.Name:GetText() ~= allyName then
            error("active ally pet name missing")
        end
        local enemyName = C_PetBattles.GetName(Enum.BattlePetOwner.Enemy, 1)
        if not enemyName or PetBattleFrame.ActiveEnemy.Name:GetText() ~= enemyName then
            error("active enemy pet name missing")
        end

        PetBattleFrame_UpdateAllActionButtons(PetBattleFrame)
        if #PetBattleFrame.BottomFrame.abilityButtons < 2 then
            error("ability buttons were not created")
        end
        PetBattleAbilityButton_OnClick(PetBattleFrame.BottomFrame.abilityButtons[2])
        local actionType, actionIndex = C_PetBattles.GetSelectedAction()
        if actionType ~= Enum.BattlePetAction.Ability or actionIndex ~= 2 then
            error("ability click did not select battle action")
        end

        PetBattleCatchButton_OnClick(PetBattleFrame.BottomFrame.CatchButton)
        actionType = C_PetBattles.GetSelectedAction()
        if actionType ~= Enum.BattlePetAction.Trap then
            error("catch button did not select trap action")
        end
        "#,
    )
    .expect("Mists pet journal/battle pet probe should run");

    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "Mists pet journal/battle pet probe emitted Lua errors: {errors:#?}"
    );
}

/// Accuracy and damage of Scratch in 5.5.4 are not the numbers of Retail (100 and 20).
#[test]
fn the_ability_text_has_the_numbers_of_mists() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        local _, name, _, _, text = C_PetBattles.GetAbilityInfoByID(119)
        assert(name == 'Scratch' and text:find('StandardDamage', 1, true))
        assert(C_PetBattles.GetAbilityEffectInfo(119, 1, 1, 'accuracy') == 95)
        assert(C_PetBattles.GetAbilityEffectInfo(119, 1, 1, 'points') == 22)
        local info = SharedPetBattleAbilityTooltip_GetInfoTable()
        assert(SharedPetAbilityTooltip_ParseText(info, '[points(1,1,119)]') == '22')
        "#,
    )
    .unwrap();
}
