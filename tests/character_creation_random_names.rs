//! Random names of Retail, PTR and Forever (answer 357).
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use std::collections::{BTreeMap, HashSet};
use wow_ui_sim::c_api::c_character_creation_naming::NameListMatch;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[cfg(not(feature = "client-wowforever"))]
const NAMES: &str = include_str!("../data/blizzard/db2/retail-12.1.5.70961/character-names.json");
#[cfg(feature = "client-wowforever")]
const NAMES: &str =
    include_str!("../data/blizzard/db2/wowforever-1.60.1.71139/character-names.json");

const HUMAN: i64 = 1;
const GNOME: i64 = 7;

type NameRows = BTreeMap<String, BTreeMap<i64, [Vec<String>; 2]>>;

/// The rows of one name type for male characters of a race.
fn male_rows(kind: &str, race: i64) -> Vec<String> {
    let rows: NameRows = serde_json::from_str(NAMES).unwrap();
    let sexes = rows[kind].get(&race);
    sexes.map(|sexes| sexes[0].clone()).unwrap_or_default()
}

fn pieces(name: &str) -> Vec<String> {
    let letters: Vec<char> = format!("_{}_", name.trim().to_lowercase())
        .chars()
        .collect();
    letters
        .windows(3)
        .map(|piece| piece.iter().collect())
        .collect()
}

fn env_for_male(race: i64) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    {
        let mut sim = env.state().borrow_mut();
        sim.character_create_selected_race_id = race;
        sim.character_create_selected_sex = 0;
    }
    env
}

fn text(env: &WowLuaEnv, code: &str) -> String {
    env.eval(code).unwrap()
}

const FIRST_NAME: &str = "return C_CharacterCreation.GenerateRandomName()";

#[test]
fn a_random_name_has_only_pieces_of_the_name_rows() {
    let env = env_for_male(HUMAN);
    let rows = [male_rows("first", HUMAN), male_rows("surnames", HUMAN)].concat();
    let known: HashSet<String> = rows.iter().flat_map(|name| pieces(name)).collect();
    let mut names = HashSet::new();
    for _ in 0..50 {
        let name = text(&env, FIRST_NAME);
        assert!((4..=10).contains(&name.chars().count()), "{name}");
        assert!(name.chars().next().unwrap().is_uppercase(), "{name}");
        for piece in pieces(&name) {
            assert!(known.contains(&piece), "{name}: {piece}");
        }
        names.insert(name);
    }
    assert!(names.len() > 1, "50 calls gave one name");
}

/// The first piece at each step makes "Agamand" for a Human and "Ben" for a Gnome.
#[test]
fn a_name_that_the_checks_reject_is_never_returned() {
    let env = env_for_male(HUMAN);
    env.exec("math.random = function() return 1 end").unwrap();
    assert_eq!(text(&env, FIRST_NAME), "Agamand");
    env.state()
        .borrow_mut()
        .character_create_name_validation
        .insert("Agamand".into(), NameListMatch::Reserved);
    assert_eq!(text(&env, FIRST_NAME), "");
    env.state().borrow_mut().character_create_selected_race_id = GNOME;
    assert_eq!(text(&env, FIRST_NAME), "", "a name of three letters");
}

#[test]
fn a_race_without_rows_gives_an_empty_name() {
    assert_eq!(text(&env_for_male(9999), FIRST_NAME), "");
}

#[test]
fn a_surname_is_one_row_of_the_table() {
    let env = env_for_male(HUMAN);
    if cfg!(feature = "client-retail") {
        env.exec("assert(C_CharacterCreation.GenerateRandomSurname == nil)")
            .unwrap();
        return;
    }
    let surname = text(&env, "return C_CharacterCreation.GenerateRandomSurname()");
    let rows = male_rows("surnames", HUMAN);
    assert_eq!(rows.is_empty(), cfg!(feature = "client-ptr"));
    assert!(rows.contains(&surname) || (rows.is_empty() && surname.is_empty()));
}

#[test]
fn a_requested_name_comes_in_a_later_event() {
    let env = env_for_male(HUMAN);
    env.exec(
        r#"
        results = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("RANDOM_CHARACTER_NAME_RESULT")
        frame:SetScript("OnEvent", function(_, _, ...)
            results[#results + 1] = { count = select('#', ...), ... }
        end)
        assert(select('#', C_CharacterCreation.RequestRandomName()) == 0)
        assert(#results == 0, "the event came inside the call")
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    let count = if cfg!(feature = "client-retail") {
        2
    } else {
        3
    };
    env.exec(&format!(
        r#"
        assert(#results == 1 and results[1].count == {count}, results[1] and results[1].count)
        assert(results[1][1] == true and #results[1][2] >= 4)
        assert(results[1].count == 2 or results[1][3] == "", "regional names are off")
        "#
    ))
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn a_requested_name_has_a_surname_when_regional_names_are_on() {
    let env = env_for_male(HUMAN);
    env.state()
        .borrow_mut()
        .player
        .regional_unique_names_enabled = true;
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("RANDOM_CHARACTER_NAME_RESULT")
        frame:SetScript("OnEvent", function(_, _, _, _, surname) requested = surname end)
        C_CharacterCreation.RequestRandomName()
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    assert!(male_rows("surnames", HUMAN).contains(&text(&env, "return requested")));
}
