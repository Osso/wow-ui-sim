//! The rows of the trainer, craft and trade skill windows anchor their text to
//! the named highlight texture that `ClassTrainerSkillButtonTemplate` declares
//! before its ButtonText.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Load the window's addon, then compare the anchor target of each button text.
fn assert_text_follows_highlight(addon: &str, buttons: &[&str]) {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec(&format!(
        r#"assert(C_AddOns.LoadAddOn("{addon}"), "{addon} loads")"#
    ))
    .unwrap();
    for button in buttons {
        env.exec(&format!(
            r#"
            local button = assert({button}, "{button} exists")
            local point, target, relativePoint, x, y = button:GetFontString():GetPoint(1)
            assert(target == button:GetHighlightTexture(), "{button} text target")
            assert(_G["{button}Highlight"] == target, "{button} highlight name")
            assert(point == "LEFT" and relativePoint == "RIGHT" and x == 2 and y == 1)
            "#
        ))
        .unwrap();
    }
}

#[test]
fn trainer_button_text_follows_the_named_highlight() {
    assert_text_follows_highlight(
        "Blizzard_TrainerUI",
        &["ClassTrainerSkill1", "ClassTrainerCollapseAllButton"],
    );
}

#[test]
fn trade_skill_button_text_follows_the_named_highlight() {
    assert_text_follows_highlight(
        "Blizzard_TradeSkillUI",
        &["TradeSkillSkill1", "TradeSkillCollapseAllButton"],
    );
}

// Wrath has no craft window.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn craft_button_text_follows_the_named_highlight() {
    assert_text_follows_highlight("Blizzard_CraftUI", &["Craft1", "CraftCollapseAllButton"]);
}
