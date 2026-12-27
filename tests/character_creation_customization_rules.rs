//! Which customization options and choices the client catalog offers (clean-room answer 351).
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::collections::{BTreeMap, BTreeSet};
use wow_ui_sim::lua_api::WowLuaEnv;

const HUMAN: i64 = 1;
const WARRIOR: i64 = 1;
const DEATH_KNIGHT: i64 = 6;
/// Human male options and choices.
const FACE: u32 = 10;
const FACE_FOR_DEATH_KNIGHT_SKIN: u32 = 20;
const OTHER_FACE: u32 = 21;

const HELPERS: &str = r#"
    function FindOption(id)
        for _, category in ipairs(C_CharacterCreation.GetAvailableCustomizations()) do
            for _, option in ipairs(category.options) do
                if option.id == id then return option, category end
            end
        end
    end
    function FindChoice(optionID, choiceID)
        local option = FindOption(optionID)
        for _, choice in ipairs(option and option.choices or {}) do
            if choice.id == choiceID then return choice end
        end
    end
    function Selected(optionID)
        local option = FindOption(optionID)
        return option.choices[option.currentChoiceIndex].id
    end
"#;

fn env_for(race: i64, class: i64, selection: &[(u32, u32)]) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.character_create_selected_race_id = race;
        sim.character_create_selected_sex = 0;
        sim.character_create_selected_class_id = class;
        let selection = BTreeMap::from_iter(selection.iter().copied());
        sim.customization_selections.insert((race, 0), selection);
    }
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn choices_of_another_class_are_hidden() {
    let env = env_for(HUMAN, WARRIOR, &[(FACE, FACE_FOR_DEATH_KNIGHT_SKIN)]);
    env.exec(
        r#"
        assert(#FindOption(463).choices == 19 and not FindChoice(463, 4534), "eyes")
        assert(FindChoice(9, 1) and not FindChoice(9, 13), "skin")
        "#,
    )
    .unwrap();
}

#[test]
fn an_option_with_one_listed_choice_is_not_offered() {
    // The Death Knight has only the eye color 4534.
    let env = env_for(HUMAN, DEATH_KNIGHT, &[(FACE, FACE_FOR_DEATH_KNIGHT_SKIN)]);
    env.exec("assert(FindOption(463) == nil); assert(FindChoice(9, 13).ineligibleChoice == false)")
        .unwrap();
    let eyes = env.state().borrow().customization_selections[&(HUMAN, 0)][&463];
    assert_eq!(eyes, 4534);
}

#[test]
fn a_class_change_replaces_a_choice_that_is_no_longer_valid() {
    let env = env_for(HUMAN, DEATH_KNIGHT, &[(463, 4534)]);
    env.exec("FindOption(10)").unwrap();
    env.state().borrow_mut().character_create_selected_class_id = WARRIOR;
    env.exec("local eyes = Selected(463); assert(eyes >= 4126 and eyes <= 4144)")
        .unwrap();
}

#[test]
fn a_choice_that_needs_another_choice_is_shown_as_ineligible() {
    let env = env_for(HUMAN, DEATH_KNIGHT, &[(FACE, OTHER_FACE)]);
    env.exec(
        r#"
        local skin = FindChoice(9, 13)
        assert(skin.ineligibleChoice == true and skin.isLocked == false and skin.lockedText == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn categories_and_options_are_numbered_in_client_order() {
    let env = env_for(HUMAN, WARRIOR, &[]);
    let options: String = env
        .eval(
            r#"
            local ids = {}
            for i, category in ipairs(C_CharacterCreation.GetAvailableCustomizations()) do
                assert(category.orderIndex == i and #category.options > 0)
                for j, option in ipairs(category.options) do
                    assert(option.orderIndex == j and #option.choices >= 2)
                    if option.id ~= 889 then table.insert(ids, option.id) end
                end
            end
            return table.concat(ids, " ")
            "#,
        )
        .unwrap();
    // Option 889 depends on the random beard. Forever has only one choice of ears (8789).
    let expected = if cfg!(feature = "client-wowforever") {
        "9 10 11 12 463 890 525 9494"
    } else {
        "9 10 525 11 12 888 13 890 463 6338 8789"
    };
    assert_eq!(options, expected);
}

#[test]
fn the_first_selection_is_random_and_then_kept_for_each_sex() {
    let env = env_for(HUMAN, WARRIOR, &[]);
    env.exec("Male = Selected(10); assert(Selected(10) == Male)")
        .unwrap();
    env.state().borrow_mut().character_create_selected_sex = 1;
    env.exec("assert(FindOption(10) == nil and Selected(15))")
        .unwrap();
    env.state().borrow_mut().character_create_selected_sex = 0;
    env.exec("assert(Selected(10) == Male)").unwrap();

    let faces: BTreeSet<i32> = (0..20)
        .map(|_| {
            env.state().borrow_mut().customization_selections.clear();
            env.eval("return Selected(10)").unwrap()
        })
        .collect();
    assert!(faces.len() > 1, "20 first selections gave only {faces:?}");
}

#[test]
fn the_archive_cvar_selects_between_two_sets_of_choices() {
    const UNDEAD: i64 = 5;
    const BONY: (u32, u32) = (567, 6527);
    let env = env_for(UNDEAD, WARRIOR, &[BONY]);
    env.exec("assert(FindChoice(58, 913).ineligibleChoice == false)")
        .unwrap();
    env.state().borrow().cvars.set("overrideArchive", "1");
    env.exec("assert(FindChoice(58, 913) == nil)").unwrap();
}

#[cfg(feature = "client-retail")]
mod retail {
    use super::*;

    /// A mount model: its quest rewards are the locked choices of the client data.
    const DRAKE: i64 = 71;
    const DRAKE_LOOK: &[(u32, u32)] = &[(2044, 30695), (1609, 19598)];
    const HEAVY_SCALES_QUEST: i32 = 69348;

    #[test]
    fn a_failed_option_requirement_hides_the_option() {
        const UNDEAD: i64 = 5;
        // "Eyesight" needs an eye color that a Death Knight does not have.
        let env = env_for(UNDEAD, WARRIOR, &[]);
        env.exec("assert(FindOption(6346))").unwrap();
        env.state().borrow_mut().character_create_selected_class_id = DEATH_KNIGHT;
        env.exec("assert(FindOption(6346) == nil)").unwrap();
    }

    #[test]
    fn a_choice_with_the_never_random_flag_is_not_selected_first() {
        let env = env_for(HUMAN, WARRIOR, &[]);
        env.exec("assert(#FindOption(6338).choices == 4 and Selected(6338) == 45086)")
            .unwrap();
    }

    #[test]
    fn a_locked_choice_is_shown_with_its_source() {
        let env = env_for(DRAKE, WARRIOR, DRAKE_LOOK);
        env.exec(
            r#"
            local heavy = FindChoice(1610, 19596)
            assert(heavy.isLocked == true and heavy.ineligibleChoice == true)
            assert(heavy.lockedText == "Dungeon Reward" and heavy.isNew == false)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn an_unlocked_choice_is_new_until_it_is_seen() {
        let env = env_for(DRAKE, WARRIOR, DRAKE_LOOK);
        env.exec("assert(FindOption(1610).hasNewChoices == false)")
            .unwrap();
        env.state()
            .borrow_mut()
            .quest_log_entries
            .completed_quest_ids
            .insert(HEAVY_SCALES_QUEST);
        env.exec(
            r#"
            local heavy = FindChoice(1610, 19596)
            assert(heavy.isLocked == false and heavy.lockedText == nil and heavy.isNew == true)
            local option, category = FindOption(1610)
            assert(option.hasNewChoices == true and category.hasNewChoices == true)
            C_CharacterCreation.SaveSeenChoices()
            option, category = FindOption(1610)
            assert(FindChoice(1610, 19596).isNew == false)
            assert(option.hasNewChoices == false and category.hasNewChoices == false)
            "#,
        )
        .unwrap();
    }
}
