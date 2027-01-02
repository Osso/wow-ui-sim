#![cfg(feature = "client-wowforever")]

use wow_ui_sim::c_api::c_character_creation_customizations::{
    Category, Choice, OptionRecord, PublishedValue,
};
use wow_ui_sim::lua_api::WowLuaEnv;

fn new_choice(id: f64) -> Choice {
    Choice {
        fields: vec![
            ("id".into(), PublishedValue::Number(id)),
            ("isNew".into(), PublishedValue::Boolean(true)),
        ],
    }
}

/// The client catalog marks no choice as new, so the host supplies new choices.
fn category_with_new_choices() -> Category {
    let mut category = Category::new(100);
    category.options = vec![OptionRecord {
        fields: vec![("id".into(), PublishedValue::Number(5.0))],
        choices: vec![new_choice(1.0), new_choice(2.0)],
        ..Default::default()
    }];
    category
}

#[test]
fn only_marked_and_saved_choices_are_no_longer_new() {
    let env = WowLuaEnv::new().expect("create Forever environment");
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::CharacterCreate);
    env.state().borrow_mut().character_customizations = Some(vec![category_with_new_choices()]);
    env.exec(
        r#"
        local function assertNew(expected)
            local choices = C_CharacterCreation.GetAvailableCustomizations()[1].options[1].choices
            assert(#choices == 2 and choices[1].id == 1 and choices[2].id == 2)
            assert(choices[1].isNew == expected and choices[2].isNew == expected)
        end
        assertNew(true)
        C_CharacterCreation.SaveSeenChoices()
        assertNew(true)
        assert(select('#', C_CharacterCreation.MarkCustomizationOptionAsSeen(5)) == 0)
        assertNew(true)
        assert(select('#', C_CharacterCreation.SaveSeenChoices()) == 0)
        assertNew(false)
        "#,
    )
    .expect("a choice is seen after Mark and Save");
}
