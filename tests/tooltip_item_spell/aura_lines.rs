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

/// The rows of a new buff of `duration` seconds after `elapsed` seconds, joined with `/`.
fn aura_rows(env: &WowLuaEnv, spell: u32, duration: f64, elapsed: f64) -> String {
    env.eval(&format!(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff({spell}, "Aura", 136243, {duration}, 0)
        A_Admin.AdvanceTime({elapsed})
        local rows = {{}}
        for index, line in ipairs(C_TooltipInfo.GetUnitAura("player", 1, "HELPFUL").lines) do
            rows[index] = line.leftText
        end
        return table.concat(rows, "/")
        "#
    ))
    .unwrap()
}

/// 99999999 is no spell, so its aura has no text.
#[test]
fn the_time_that_is_left_is_the_last_row_of_an_aura() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    let counts_full_seconds = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    let after_half_a_second = if counts_full_seconds { 29 } else { 30 };
    for (duration, elapsed, global, count) in [
        (30.0, 0.5, "SPELL_TIME_REMAINING_SEC", after_half_a_second),
        (30.0, 31.0, "SPELL_TIME_REMAINING_SEC", 0),
        (30.0, 20.0, "SPELL_TIME_REMAINING_SEC", 10),
        (120.0, 0.0, "SPELL_TIME_REMAINING_MIN", 2),
        (7200.0, 0.0, "SPELL_TIME_REMAINING_HOURS", 2),
    ] {
        let expected: String = env
            .eval(&format!("return {global}:format({count})"))
            .unwrap();
        let rows = aura_rows(&env, 99999999, duration, elapsed);
        // Forever removes an aura at its end.
        let is_removed = cfg!(feature = "client-wowforever") && elapsed > duration;
        let expected = if is_removed {
            String::new()
        } else {
            format!("Aura/{expected}")
        };
        assert_eq!(rows, expected, "{duration} {elapsed}");
    }
    let (spell, text) = AURA_TEXTS[0];
    let left: String = env
        .eval("return SPELL_TIME_REMAINING_MIN:format(2)")
        .unwrap();
    assert_eq!(
        aura_rows(&env, spell, 120.0, 0.0),
        format!("Aura/{text}/{left}")
    );
    assert_eq!(aura_rows(&env, spell, 0.0, 0.0), format!("Aura/{text}"));
}

#[test]
fn the_dispel_type_stands_on_the_right_of_the_name() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    for (dispel_type, expected) in [(Some("Magic"), "Magic"), (None, "")] {
        env.state().borrow_mut().player.buffs[0].dispel_type = dispel_type.map(str::to_string);
        let right: String = env
            .eval(r#"return C_TooltipInfo.GetUnitAura("player", 1, "HELPFUL").lines[1].rightText or """#)
            .unwrap();
        assert_eq!(right, expected);
    }
}

/// 99999999 is no spell, so its aura has no text.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_caster_stands_before_the_time_when_the_player_wants_it() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    let left: String = env
        .eval("return SPELL_TIME_REMAINING_MIN:format(2)")
        .unwrap();
    assert_eq!(
        aura_rows(&env, 99999999, 120.0, 0.0),
        format!("Aura/{left}")
    );
    env.exec("SetCVar('tooltipShowAuraCasterNames', '1')")
        .unwrap();
    let caster: String = env
        .eval("return AURA_CAST_BY:format((UnitName('player')))")
        .unwrap();
    assert_eq!(
        aura_rows(&env, 99999999, 120.0, 0.0),
        format!("Aura/{caster}/{left}")
    );
    env.exec(
        r#"
        local line = C_TooltipInfo.GetUnitAura("player", 1, "HELPFUL").lines[2]
        assert(line.type == 51 and line.casterGUID == UnitGUID("player"))
        "#,
    )
    .unwrap();
    // A caster that does not exist has no row.
    env.exec("A_Admin.ClearBuffs() A_Admin.AddBuff(99999999, 'Aura', 136243, 0, 0)")
        .unwrap();
    env.state().borrow_mut().player.buffs[0].source_unit = "party4".to_string();
    let rows: i32 = env
        .eval("return #C_TooltipInfo.GetUnitAura('player', 1, 'HELPFUL').lines")
        .unwrap();
    assert_eq!(rows, 1);
}
