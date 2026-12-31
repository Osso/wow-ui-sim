//! Character name checks of the create screen.
//! Spec: `docs/specs/character-name-validation.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn create_screen() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("lua env");
    env.set_screen_mode(ScreenKind::CharacterCreate);
    env
}

/// `valid` or the returned global string key, for a Lua argument list.
fn verdict(env: &WowLuaEnv, member: &str, arguments: &str) -> String {
    env.eval(&format!(
        "local valid, reason = C_CharacterCreation.{member}({arguments}) \
         assert(valid == (reason == nil)) \
         return reason or 'valid'"
    ))
    .unwrap_or_else(|error| panic!("{member}({arguments}): {error}"))
}

fn check_names(env: &WowLuaEnv, cases: &[(&str, &str)]) {
    for (name, expected) in cases {
        let actual = verdict(env, "IsCharacterNameValid", &format!("\"{name}\""));
        assert_eq!(actual, *expected, "name {name:?}");
    }
}

#[test]
fn character_name_validator_answers_latin_names() {
    check_names(
        &create_screen(),
        &[
            ("Arthas", "valid"),
            ("Ärthàs", "valid"),
            ("", "CHAR_NAME_NO_NAME"),
            ("A", "CHAR_NAME_TOO_SHORT"),
            ("Aaab", "CHAR_NAME_THREE_CONSECUTIVE"),
            ("Bob1", "CHAR_NAME_INVALID_CHARACTER"),
            ("Bo b", "CHAR_NAME_INVALID_CHARACTER"),
            ("Bo'b", "CHAR_NAME_INVALID_CHARACTER"),
            ("Abcdefghijkl", "valid"),
            ("Abcdefghijklm", "CHAR_NAME_TOO_LONG"),
        ],
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn guild_name_validator_permits_words_of_up_to_24_letters() {
    let env = create_screen();
    for (name, expected) in [
        ("Knights of the Table", "valid"),
        ("Abcdefghijklmnopqrstuvwx", "valid"),
        ("Abcdefghijklmnopqrstuvwxy", "CHAR_NAME_TOO_LONG"),
        ("", "CHAR_NAME_NO_NAME"),
        ("A", "CHAR_NAME_TOO_SHORT"),
        ("Knightsss", "CHAR_NAME_THREE_CONSECUTIVE"),
        ("Knights 7", "CHAR_NAME_INVALID_CHARACTER"),
        (" Knights", "CHAR_NAME_INVALID_SPACE"),
        ("Knights  Table", "CHAR_NAME_CONSECUTIVE_SPACES"),
    ] {
        let actual = verdict(&env, "IsGuildNameValid", &format!("\"{name}\""));
        assert_eq!(actual, expected, "guild name {name:?}");
    }
}

#[test]
fn character_name_validator_reports_the_first_failure() {
    check_names(
        &create_screen(),
        &[
            ("\\255", "CHAR_NAME_FAILURE"),
            ("1aaa", "CHAR_NAME_INVALID_CHARACTER"),
            ("Aaa1", "CHAR_NAME_THREE_CONSECUTIVE"),
            ("Ab1aaa", "CHAR_NAME_INVALID_CHARACTER"),
            ("A1", "CHAR_NAME_INVALID_CHARACTER"),
            ("Abб1", "CHAR_NAME_MIXED_LANGUAGES"),
            ("Abcdefghijaaa", "CHAR_NAME_THREE_CONSECUTIVE"),
        ],
    );
    let env = create_screen();
    let number = verdict(&env, "IsCharacterNameValid", "12");
    assert_eq!(number, "CHAR_NAME_INVALID_CHARACTER");
}

#[test]
fn character_name_validator_applies_the_limits_of_each_script() {
    let env = create_screen();
    let single_letter = if cfg!(feature = "client-wowforever") {
        "valid"
    } else {
        "CHAR_NAME_TOO_SHORT"
    };
    check_names(
        &env,
        &[
            ("Я", "CHAR_NAME_TOO_SHORT"),
            ("АбАбАбАбАбАб", "valid"),
            ("АбАбАбАбАбАбА", "CHAR_NAME_TOO_LONG"),
            ("가", single_letter),
            ("가나가나가나가나", "valid"),
            ("가나가나가나가나가", "CHAR_NAME_TOO_LONG"),
            ("中", single_letter),
            ("中文中文中文", "valid"),
            ("中文中文中文中", "CHAR_NAME_TOO_LONG"),
            ("中ㄅ", "CHAR_NAME_INVALID_CHARACTER"),
            ("中A", "CHAR_NAME_MIXED_LANGUAGES"),
        ],
    );
}

#[test]
fn character_name_validator_places_cyrillic_signs() {
    check_names(
        &create_screen(),
        &[
            ("Ань", "valid"),
            (
                "Ьан",
                "CHAR_NAME_RUSSIAN_SILENT_CHARACTER_AT_BEGINNING_OR_END",
            ),
            (
                "Анъ",
                "CHAR_NAME_RUSSIAN_SILENT_CHARACTER_AT_BEGINNING_OR_END",
            ),
            ("Аньъа", "CHAR_NAME_RUSSIAN_CONSECUTIVE_SILENT_CHARACTERS"),
        ],
    );
}

#[test]
fn character_name_validator_uses_the_supplied_data_lists() {
    use wow_ui_sim::c_api::c_character_creation_naming::NameListMatch;

    let env = create_screen();
    env.state()
        .borrow_mut()
        .character_create_name_validation
        .extend(
            [
                ("Badword", NameListMatch::Profane),
                ("Jaina", NameListMatch::Reserved),
                ("A", NameListMatch::Profane),
                ("Abcdefghijklm", NameListMatch::Reserved),
            ]
            .map(|(name, list)| (name.to_owned(), list)),
        );
    check_names(
        &env,
        &[
            ("Badword", "CHAR_NAME_PROFANE"),
            ("Jaina", "CHAR_NAME_RESERVED"),
            // The length minimum comes before the lists, the maximum after.
            ("A", "CHAR_NAME_TOO_SHORT"),
            ("Abcdefghijklm", "CHAR_NAME_RESERVED"),
        ],
    );
}

#[test]
fn character_name_validator_requires_a_string() {
    let env = create_screen();
    for arguments in ["", "nil", "{}", "true"] {
        let error = env
            .exec(&format!(
                "C_CharacterCreation.IsCharacterNameValid({arguments})"
            ))
            .expect_err(arguments);
        let usage = "Usage: local valid, reason = C_CharacterCreation.IsCharacterNameValid(name)";
        assert!(error.to_string().contains(usage), "{error}");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_has_no_full_name_validator() {
    let env = create_screen();
    let absent: bool = env
        .eval("return C_CharacterCreation.IsFullNameValid == nil")
        .unwrap();
    assert!(absent);
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn check_full_names(env: &WowLuaEnv, cases: &[(&str, &str, &str)]) {
    for (name, surname, expected) in cases {
        let arguments = format!("'{name}', '{surname}'");
        let actual = verdict(env, "IsFullNameValid", &arguments);
        assert_eq!(actual, *expected, "{arguments}");
    }
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn full_name_validator_requires_a_surname_argument() {
    let env = create_screen();
    let error = env
        .exec("C_CharacterCreation.IsFullNameValid('Arthas')")
        .expect_err("surname is required");
    let usage = "Usage: local valid, reason = C_CharacterCreation.IsFullNameValid(name, surname)";
    assert!(error.to_string().contains(usage), "{error}");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_full_name_validator_checks_the_name_only() {
    check_full_names(
        &create_screen(),
        &[
            ("Arthas", "", "valid"),
            ("Arthas", "123", "valid"),
            ("A", "Menethil", "CHAR_NAME_TOO_SHORT"),
        ],
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_full_name_validator_checks_name_surname_and_both() {
    check_full_names(
        &create_screen(),
        &[
            ("Arthas", "Menethil", "valid"),
            ("A", "M1", "CHAR_NAME_TOO_SHORT"),
            ("Arthas", "", "CHAR_NAME_NO_NAME"),
            ("Arthas", "M1", "CHAR_NAME_INVALID_CHARACTER"),
            ("Arthas", "Артас", "CHAR_NAME_MIXED_LANGUAGES"),
            // No three-letter check and double limits for the joined name.
            ("Anaa", "Aron", "valid"),
            ("Abcdefghijkl", "Abcdefghijkl", "valid"),
        ],
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_joined_name_has_one_leading_capital() {
    use wow_ui_sim::c_api::c_character_creation_naming::NameListMatch;

    let env = create_screen();
    env.state()
        .borrow_mut()
        .character_create_name_validation
        .insert("Arthasmenethil".to_owned(), NameListMatch::Reserved);
    check_full_names(&env, &[("ARTHAS", "MENETHIL", "CHAR_NAME_RESERVED")]);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod availability {
    use super::create_screen;
    use wow_ui_sim::lua_api::WowLuaEnv;
    use wow_ui_sim::startup::process_pending_timers;

    fn watch_results() -> WowLuaEnv {
        let env = create_screen();
        env.exec(
            "Results = {} \
             local frame = CreateFrame('Frame') \
             frame:RegisterEvent('CHECK_CHARACTER_NAME_AVAILABILITY_RESULT') \
             frame:SetScript('OnEvent', function(_, _, ...) \
                 local ok, name, reason = ... \
                 table.insert(Results, table.concat({ \
                     tostring(ok), name, reason, select('#', ...) }, ' ')) \
             end)",
        )
        .unwrap();
        env
    }

    /// Retail ignores the surname that PTR and Forever require.
    fn request(env: &WowLuaEnv, name: &str) {
        let returned: i32 = env
            .eval(&format!(
                "return select('#', \
                 C_CharacterCreation.RequestCheckNameAvailability('{name}', 'Surname'))"
            ))
            .unwrap();
        assert_eq!(returned, 0);
    }

    fn results(env: &WowLuaEnv) -> String {
        env.eval("return table.concat(Results, ';')").unwrap()
    }

    #[test]
    fn availability_result_arrives_later_with_the_name_as_given() {
        let env = watch_results();
        request(&env, "lightBRINGER");
        assert_eq!(results(&env), "");
        process_pending_timers(&env);
        assert_eq!(
            results(&env),
            "false lightBRINGER CHAR_CREATE_NAME_IN_USE 3"
        );
    }

    #[test]
    fn newer_availability_request_replaces_the_open_one() {
        let env = watch_results();
        request(&env, "Lightbringer");
        request(&env, "Arianna");
        process_pending_timers(&env);
        assert_eq!(results(&env), "true Arianna CHAR_NAME_SUCCESS 3");
    }

    #[test]
    fn availability_request_without_a_connection_gives_no_result() {
        let env = watch_results();
        env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Login);
        request(&env, "Arianna");
        process_pending_timers(&env);
        assert_eq!(results(&env), "");
    }

    #[test]
    fn availability_request_requires_its_arguments() {
        let env = create_screen();
        let (arguments, usage) = if cfg!(feature = "client-retail") {
            ("", "RequestCheckNameAvailability(name)")
        } else {
            ("'Arianna'", "RequestCheckNameAvailability(name, surname)")
        };
        let error = env
            .exec(&format!(
                "C_CharacterCreation.RequestCheckNameAvailability({arguments})"
            ))
            .expect_err("missing argument");
        assert!(error.to_string().contains(usage), "{error}");
    }
}
