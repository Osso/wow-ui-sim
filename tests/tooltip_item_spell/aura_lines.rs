use super::*;

/// (spell, aura text) with the amounts of the tables of the client.
const AURA_TEXTS: &[(u32, &str)] = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    &[
        (465, "Damage taken reduced by 3%."),
        (32223, "Mounted speed increased by 20%."),
        (21562, "Stamina increased by 5%."),
    ]
} else if cfg!(feature = "client-mists") {
    &[
        (21562, "Increases Stamina by 10%."),
        (6673, "Attack power increased by 10%."),
    ]
} else if cfg!(feature = "client-wowforever") {
    &[
        (465, "Increases armor by 55."),
        (21562, "Increases Stamina by 56."),
    ]
} else {
    &[
        (465, "Increases armor by 55."),
        (21562, "Increases Stamina by 43."),
    ]
};

/// The text behind the name of the only buff.
fn aura_text(env: &WowLuaEnv, spell: u32) -> String {
    env.eval(&format!(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff({spell}, "Aura", 136243, 0, 0)
        local lines = C_TooltipInfo.GetUnitAura("player", 1, "HELPFUL").lines
        assert(lines[1].leftText == "Aura")
        return lines[2] and lines[2].leftText or ""
        "#
    ))
    .unwrap()
}

#[test]
fn an_aura_shows_its_aura_text() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    for (spell, expected) in AURA_TEXTS {
        assert_eq!(aura_text(&env, *spell), *expected, "{spell}");
    }
}

/// Flash of Light has a description, but its aura has no text. 99999999 is no spell.
#[test]
fn an_aura_without_a_text_does_not_show_the_text_of_the_spell() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    for spell in [19750, 99999999] {
        assert_eq!(aura_text(&env, spell), "", "{spell}");
    }
}
