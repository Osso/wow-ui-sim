use super::super::{resolve_text, resolve_tooltip_description};
use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use crate::lua_api::state::SimState;

/// Not a spell of a client.
const UNKNOWN: u32 = 4_000_001;
/// A text that fails in the client.
/// `$@speldesc212421` on Retail and PTR, not in the tables of the other clients.
#[cfg(feature = "retail-12-1-5")]
const MISSPELLED: u32 = 221595;
/// `$@22842`.
#[cfg(feature = "client-mists")]
const MISSPELLED: u32 = 122307;
/// The variable `$<percent>` is not defined.
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
))]
const MISSPELLED: u32 = 1329;
/// Three variables without a definition.
#[cfg(feature = "client-wrath")]
const MISSPELLED: u32 = 66109;
/// The texts of the client that have a value in the client and none here, for the default player. A smaller number
/// is progress: write it here. A larger one is a new gap.
const GAPS: usize = match ACTIVE {
    ClientProfile::Retail => 125,
    ClientProfile::Ptr => 125,
    ClientProfile::WowForever => 42,
    ClientProfile::Mists
    | ClientProfile::Wrath
    | ClientProfile::Era
    | ClientProfile::Anniversary => 0,
};

/// The text, whether it fails in the client, and whether it has a gap.
fn read(sim: &SimState, spell_id: u32, text: &str) -> (String, bool, bool) {
    let failures = Failures::default();
    let reader = Reader {
        failures: Some(&failures),
        ..Reader::new(sim)
    };
    let shown = resolve_text(&reader, spell_id, text);
    (shown, failures.client.get(), failures.simulator.get())
}

#[test]
fn a_token_that_fails_in_the_client_stays_and_is_reported() {
    let sim = SimState::default();
    for (text, shown, fails) in [
        ("a $@speldesc12 b", "a $@speldesc12 b", true),
        ("a $#<none> b", "a $<none> b", true),
        ("$#<<>>s1 b", "$<<>>s1 b", true),
        // The examples of answer 389.
        ("A $#{$<x>*2} B", "A $<x>*2${$<x>*2} B", true),
        ("$#{$<x>}.2", "$<x>${$<x>}.2", true),
        ("$?a1[$@foo1][b] c", "b c", false),
        ("$?!a1[$@foo1][b] c", "$@foo1 c", true),
        // No pair of brackets, and names whose text is empty.
        ("$?c1 c", "c1 c", false),
        ("$@null$@spelldesc4000002 c", " c", false),
    ] {
        let (text_shown, has_failed, has_gap) = read(&sim, UNKNOWN, text);
        assert_eq!((text_shown.as_str(), has_failed), (shown, fails), "{text}");
        assert!(!has_gap, "{text}");
    }
}

#[test]
fn a_token_that_only_the_simulator_cannot_read_is_a_gap() {
    let sim = SimState::default();
    for text in [
        "a $@versadmgred b",
        "a $<none> b",
        "a ${$<none>+1} b",
        "a $e1 b",
    ] {
        let (_, has_failed, has_gap) = read(&sim, UNKNOWN, text);
        assert_eq!((has_failed, has_gap), (false, true), "{text}");
    }
}

/// A text that contains the one of another spell has the gaps of the other text, but not its failures (answer 383, d).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_contained_text_gives_its_gaps_and_not_its_failures() {
    let sim = SimState::default();
    // `$<damageValue>`, and `$@speldesc212421`.
    for (spell, has_gap) in [(1232259, true), (MISSPELLED, false)] {
        let text = format!("$@spelldesc{spell}");
        let (_, has_failed, found) = read(&sim, UNKNOWN, &text);
        assert_eq!((has_failed, found), (false, has_gap), "{text}");
    }
}

/// The getter has no text on Retail, PTR and Forever; the tooltip and the classic clients keep the raw token.
#[test]
fn a_getter_has_no_text_after_a_failure() {
    let env = WowLuaEnv::new().unwrap();
    assert!(crate::spell_lookup::spell_exists(MISSPELLED));
    let raw = {
        let sim = env.state().borrow();
        resolve_tooltip_description(&sim, MISSPELLED, false)
    };
    assert!(raw.has_failed && raw.text.contains('$'), "{}", raw.text);
    #[cfg(feature = "retail-12-1-5")]
    assert_eq!(raw.text, "$@speldesc212421");
    let code = format!("return select('#', C_Spell.GetSpellDescription({MISSPELLED}))");
    let count: f64 = env.eval(&code).unwrap();
    if ACTIVE.is_classic() {
        assert_eq!(count, 1.0);
        let code = format!("return C_Spell.GetSpellDescription({MISSPELLED})");
        assert_eq!(env.eval::<String>(&code).unwrap(), raw.text);
    } else {
        assert_eq!(count, 0.0);
        let code = "local item = ItemLocation and ItemLocation:CreateFromEquipmentSlot(1)";
        let call = format!("C_Spell.GetSpellDescriptionForItemLocation({MISSPELLED}, item)");
        let count: f64 = env
            .eval(&format!("{code} return select('#', {call})"))
            .unwrap();
        assert_eq!(count, 0.0);
    }
}

/// VERIFIED (answer 383, d): the raw token is in the outer text, and the outer text does not fail.
#[test]
fn a_failure_in_the_text_of_another_spell_stays_there() {
    let sim = SimState::default();
    let inner = resolve_tooltip_description(&sim, MISSPELLED, false).text;
    let (shown, has_failed, has_gap) = read(&sim, UNKNOWN, &format!("a $@spelldesc{MISSPELLED} b"));
    assert_eq!(shown, format!("a {inner} b"));
    assert!(!has_failed && !has_gap);
}

#[test]
fn the_number_of_the_gaps_does_not_grow() {
    let sim = SimState::default();
    let (mut texts, mut failed, mut gaps) = (0, Vec::new(), Vec::new());
    for id in (1..2_000_000).filter(|id| crate::spell_lookup::spell_exists(*id)) {
        let failures = Failures::default();
        let reader = Reader {
            failures: Some(&failures),
            ..Reader::new(&sim)
        };
        if super::super::spell_description(&reader, id).is_none() {
            continue;
        }
        texts += 1;
        if failures.client.get() {
            failed.push(id);
        }
        if failures.simulator.get() {
            gaps.push(id);
        }
    }
    assert!(texts > 1000, "{texts}");
    assert_eq!(
        gaps.len(),
        GAPS,
        "{texts} texts, {} failed: {failed:?}, gaps: {gaps:?}",
        failed.len()
    );
}
