//! Which customization options and choices the client catalog offers (clean-room answer 351).
#![cfg(modern_retail_api)]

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
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::CharacterCreate);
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
    // Categories sort first (answer 351 c): Face 1, Mirror 2 (Ears, 8789), Accessories 3.
    // Option 889 depends on the random beard. Forever has only one choice of ears (8789).
    let expected = if cfg!(feature = "client-wowforever") {
        "9 10 11 12 463 890 525 9494"
    } else {
        "9 10 525 11 12 888 13 8789 890 463 6338"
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

// The CVar list of Forever has no `overrideArchive`.
#[cfg(not(feature = "client-wowforever"))]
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

const EYES: u32 = 463;

#[test]
fn a_set_choice_is_selected_and_the_functions_return_nothing() {
    let env = env_for(HUMAN, WARRIOR, &[(FACE, FACE_FOR_DEATH_KNIGHT_SKIN)]);
    env.exec(
        r#"
        local api = C_CharacterCreation
        assert(select('#', api.SetCustomizationChoice(463, 4129)) == 0 and Selected(463) == 4129)
        api.SetCustomizationChoice("463", 4130.9)
        assert(Selected(463) == 4130, "a fraction is cut")
        api.SetCustomizationChoice(463, 99999999)
        api.SetCustomizationChoice(-1, 4129)
        assert(Selected(463) == 4130, "an unknown ID writes nothing")
        assert(select('#', api.PreviewCustomizationChoice(463, 4129)) == 0)
        assert(select('#', api.ClearPreviewChoices()) == 0)
        assert(select('#', api.RandomizeCharCustomization()) == 0)
        local ok, message = pcall(api.SetCustomizationChoice, 463)
        assert(not ok)
        assert(message:find("Usage: C_CharacterCreation.SetCustomizationChoice(", 1, true), message)
        "#,
    )
    .unwrap();
}

#[test]
fn a_choice_with_a_required_choice_selects_the_required_one() {
    let env = env_for(HUMAN, DEATH_KNIGHT, &[(FACE, OTHER_FACE)]);
    env.exec(
        r#"
        C_CharacterCreation.SetCustomizationChoice(9, 13)
        local face = Selected(10)
        assert(Selected(9) == 13 and (face == 20 or face == 22 or face == 31), face)
        "#,
    )
    .unwrap();
}

/// Warrior with a known face, eye color and face shape.
fn preview_env() -> WowLuaEnv {
    let look = [
        (FACE, FACE_FOR_DEATH_KNIGHT_SKIN),
        (EYES, 4134),
        (525, 5056),
    ];
    env_for(HUMAN, WARRIOR, &look)
}

#[test]
fn previews_do_not_add_up_and_clear_restores_the_look() {
    preview_env()
        .exec(
            r#"
            local api = C_CharacterCreation
            api.PreviewCustomizationChoice(463, 4129)
            assert(Selected(463) == 4129)
            api.PreviewCustomizationChoice(525, 5057)
            assert(Selected(463) == 4134 and Selected(525) == 5057)
            api.ClearPreviewChoices(false)
            assert(Selected(463) == 4134 and Selected(525) == 5056)
            "#,
        )
        .unwrap();
}

/// Skin 13 of a death knight requires face 20, 22 or 31 (answer 518).
#[test]
fn a_preview_of_a_required_option_goes_on_from_the_preview_before_it() {
    let look = [(9, 13), (FACE, FACE_FOR_DEATH_KNIGHT_SKIN), (525, 5056)];
    env_for(HUMAN, DEATH_KNIGHT, &look)
        .exec(
            r#"
            local api = C_CharacterCreation
            api.PreviewCustomizationChoice(525, 5057)
            api.PreviewCustomizationChoice(10, 21)
            assert(Selected(525) == 5057 and Selected(10) == 21, "face 21 is not on the list")
            api.ClearPreviewChoices(false)
            assert(Selected(525) == 5056 and Selected(10) == 20 and Selected(9) == 13)

            api.PreviewCustomizationChoice(525, 5057)
            api.PreviewCustomizationChoice(10, 22)
            assert(Selected(525) == 5056 and Selected(10) == 22, "face 22 is on the list")
            "#,
        )
        .unwrap();
}

/// Sideburns 9914 and 9929 require a beard; beard 80 is only on the list of 9914.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_linked_preview_reads_the_snapshot_and_not_the_new_or_the_live_choice() {
    env_for(HUMAN, WARRIOR, &[(13, 78), (889, 9913), (525, 5056)])
        .exec(
            r#"
            C_CharacterCreation.PreviewCustomizationChoice(525, 5057)
            C_CharacterCreation.PreviewCustomizationChoice(889, 9914)
            assert(Selected(525) == 5056, "the requirement of the new choice does not count")
            "#,
        )
        .unwrap();
    // A restore would select 9913 or 9914 by chance, so repeat it.
    env_for(HUMAN, WARRIOR, &[(13, 76), (889, 9929)])
        .exec(
            r#"
            for _ = 1, 20 do
                C_CharacterCreation.PreviewCustomizationChoice(889, 9913)
                C_CharacterCreation.PreviewCustomizationChoice(13, 80)
                assert(Selected(889) == 9913 and Selected(13) == 80)
                C_CharacterCreation.ClearPreviewChoices(false)
                assert(Selected(889) == 9929 and Selected(13) == 76)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn a_set_choice_makes_the_preview_of_another_option_permanent() {
    preview_env()
        .exec(
            r#"
            local api = C_CharacterCreation
            api.PreviewCustomizationChoice(463, 4129)
            api.SetCustomizationChoice(525, 5057)
            api.ClearPreviewChoices(false)
            assert(Selected(463) == 4129 and Selected(525) == 5057)
            "#,
        )
        .unwrap();
}

#[test]
fn a_random_look_does_not_drop_the_preview_snapshot() {
    preview_env()
        .exec(
            r#"
            local api = C_CharacterCreation
            api.PreviewCustomizationChoice(525, 5057)
            api.RandomizeCharCustomization()
            api.ClearPreviewChoices(false)
            assert(Selected(10) == 20 and Selected(463) == 4134 and Selected(525) == 5056)
            "#,
        )
        .unwrap();
}

/// INFERRED: answer 356 does not say what the client does with a preview of another race or sex.
#[test]
fn clear_after_a_race_or_sex_change_restores_only_the_old_look() {
    const DWARF: i64 = 3;
    for (race, sex) in [(HUMAN, 1), (DWARF, 0)] {
        let env = preview_env();
        env.exec("C_CharacterCreation.PreviewCustomizationChoice(10, 21)")
            .unwrap();
        select(&env, race, sex);
        env.exec("C_CharacterCreation.GetAvailableCustomizations()")
            .unwrap();
        let new_look = env.state().borrow().customization_selections[&(race, sex)].clone();
        assert!(!new_look.is_empty());
        env.exec("C_CharacterCreation.ClearPreviewChoices(false)")
            .unwrap();
        env.exec("C_CharacterCreation.GetAvailableCustomizations()")
            .unwrap();
        assert_eq!(
            env.state().borrow().customization_selections[&(race, sex)],
            new_look
        );
        select(&env, HUMAN, 0);
        env.exec("assert(Selected(10) == 20)").unwrap();
    }
}

fn select(env: &WowLuaEnv, race: i64, sex: i64) {
    let mut sim = env.state().borrow_mut();
    sim.character_create_selected_race_id = race;
    sim.character_create_selected_sex = sex;
}

#[test]
fn randomize_rolls_only_valid_choices() {
    preview_env()
        .exec(
            r#"
            local faces, count = {}, 0
            for _ = 1, 30 do
                C_CharacterCreation.RandomizeCharCustomization()
                local face = Selected(10)
                if not faces[face] then faces[face] = true; count = count + 1 end
                local eyes = Selected(463)
                assert(eyes >= 4126 and eyes <= 4144, eyes)
                assert(FindOption(9).currentChoiceIndex)
            end
            assert(count > 1, "30 rolls gave one face")
            "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
mod retail {
    use super::*;

    /// Skin 3 needs a face from 20 to 31; face 15416 needs another skin.
    #[test]
    fn a_choice_of_the_player_returns_when_it_is_valid_again() {
        let env = env_for(HUMAN, WARRIOR, &[(FACE, FACE_FOR_DEATH_KNIGHT_SKIN)]);
        env.exec(
            r#"
            local api = C_CharacterCreation
            api.SetCustomizationChoice(9, 3)
            api.SetCustomizationChoice(10, 15416)
            assert(Selected(9) ~= 3)
            api.SetCustomizationChoice(10, 20)
            assert(Selected(9) == 3)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn clear_with_the_saved_choices_forgets_the_choice_of_the_player() {
        let env = env_for(HUMAN, WARRIOR, &[(FACE, FACE_FOR_DEATH_KNIGHT_SKIN)]);
        env.exec(
            r#"
            local api = C_CharacterCreation
            local function skinAfterFaceChange()
                api.SetCustomizationChoice(10, 20)
                api.SetCustomizationChoice(9, 3)
                api.SetCustomizationChoice(10, 15416)
                api.ClearPreviewChoices(true)
                api.SetCustomizationChoice(10, 20)
                return Selected(9)
            end
            local other = false
            for _ = 1, 30 do other = other or skinAfterFaceChange() ~= 3 end
            assert(other, "skin 3 was still known")
            "#,
        )
        .unwrap();
    }

    #[test]
    fn randomize_leaves_out_choices_with_the_never_random_flag() {
        let env = env_for(HUMAN, WARRIOR, &[]);
        env.exec(
            r#"
            for _ = 1, 30 do
                C_CharacterCreation.RandomizeCharCustomization()
                assert(Selected(6338) == 45086)
            end
            "#,
        )
        .unwrap();
    }

    /// The circlet of a Draenei is a checkbox that hair style 1913 does not permit.
    #[test]
    fn a_checked_box_is_checked_again_when_it_is_valid() {
        const DRAENEI: i64 = 11;
        let env = env_for(DRAENEI, WARRIOR, &[(130, 1910), (703, 7801)]);
        env.exec(
            r#"
            local api = C_CharacterCreation
            api.SetCustomizationChoice(703, 7802)
            assert(Selected(703) == 7802)
            api.SetCustomizationChoice(130, 1913)
            api.SetCustomizationChoice(130, 1910)
            assert(Selected(703) == 7802)
            "#,
        )
        .unwrap();
    }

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
            C_CharacterCreation.MarkCustomizationChoiceAsSeen(19596)
            assert(FindChoice(1610, 19596).isNew == true)
            C_CharacterCreation.SaveSeenChoices()
            option, category = FindOption(1610)
            assert(FindChoice(1610, 19596).isNew == false)
            assert(option.hasNewChoices == false and category.hasNewChoices == false)
            "#,
        )
        .unwrap();
    }
}
