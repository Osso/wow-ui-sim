use super::super::tests::{aura, own_aura};
use super::super::{ShownAura, resolve_text, resolve_tooltip_description};
use super::*;
use crate::c_api::spell_tooltip::SpellTooltipInput;
use crate::lua_api::state::SimState;

/// Not a spell of a client.
const UNKNOWN: u32 = 4_000_001;
const FIREBALL: u32 = 133;

fn check(reader: &Reader, cases: &[(&str, &str)]) {
    for (text, want) in cases {
        assert_eq!(resolve_text(reader, UNKNOWN, text), *want, "{text}");
    }
}

fn describe(sim: &mut SimState, spell_id: u32, text: &str) {
    let input = SpellTooltipInput {
        description: Some(text.to_owned()),
        ..Default::default()
    };
    sim.spell_tooltip_inputs.insert(spell_id, input);
}

#[test]
fn the_longest_name_counts_and_an_unknown_one_stays() {
    let mut sim = SimState::default();
    sim.player.class_index = 2;
    sim.player.active_spec_index = 1;
    // Forever has one specialization for each class, with the name of the class.
    let specialization = if cfg!(feature = "client-wowforever") {
        "a Paladin b"
    } else {
        "a Holy b"
    };
    check(
        &Reader::new(&sim),
        &[
            ("a $@class b", "a Paladin b"),
            ("a $@classspec b", specialization),
            ("a $@classy b", "a Paladiny b"),
            ("a $@auradesc12 b", "a $@auradesc12 b"),
            ("a $@Class b", "a $@Class b"),
            ("a $@null b", "a  b"),
            ("a$@traitentryrank12 $@cdataelem3", "a0 0"),
        ],
    );
}

#[test]
fn a_name_and_an_icon_are_marks() {
    let sim = SimState::default();
    let icon = get_spell_icon(FIREBALL).expect("icon");
    check(
        &Reader::new(&sim),
        &[
            ("$@spellname133.", "|cffffffffFireball|r."),
            ("$@spellname4000001.", "."),
            ("$@spellicon4000001.", "|T136243:24|t."),
            ("$@spellicon133.", &format!("|T{icon}:24|t.")),
        ],
    );
}

/// The forms of answer 376, A3 to A5.
#[test]
fn a_switch_shows_the_text_of_its_number() {
    let sim = SimState::default();
    check(
        &Reader::new(&sim),
        &[
            ("have $@switch<1>[a][an increased] chance", "have a chance"),
            ("$@switch<${1}>[${50/100}.1][${50/100}.2] sec.", "0.5 sec."),
            ("$@switch<${$@cdataelem615+1}>[a][b] c", "a c"),
            (
                "$@switch<$@adataelem1==1>[Guppy][Minnow] c",
                "[Guppy][Minnow] c",
            ),
            ("$@switch<0x2>[a][b[c]] d", "b[c] d"),
            ("$@switch<2x>[a][b] [c]", "b [c]"),
            ("$@switch<3>[a][b] c", " c"),
            ("$@switch<17>[a][b] c", "[a][b] c"),
            ("$@switch<-1>[a] c", "[a] c"),
            ("$@switch[a] c", "[a] c"),
            ("x $@switch<1[a] c", "x "),
            ("$@switch<1> c", " c"),
            ("x $@switch<1>[a][b c", "x "),
            ("$@switch<2>[a][$@switch<1>[b][c]] d", "b d"),
            ("$@rankswitch[a][b] $@rank", "a 1"),
        ],
    );
}

#[test]
fn a_text_of_another_spell_has_its_own_spell_and_rank() {
    let sim = SimState::default();
    let reader = Reader::new(&sim);
    let own = resolve_text(&reader, FIREBALL, "$@spelldesc133");
    assert_eq!(own, "", "the reference to itself");
    let other = resolve_text(&reader, UNKNOWN, "a $@spelldesc133 b");
    let fireball = super::super::resolve_spell_description(&sim, FIREBALL);
    assert_eq!(other, format!("a {fireball} b"));
    let deepest = Reader {
        depth: MAX_DEPTH,
        ..reader
    };
    check(&deepest, &[("a $@spelldesc133 b", "a  b")]);
    check(&reader, &[("a $@spelldesc4000002[2] b", "a  b")]);
    assert_eq!(rank_argument("[2] b"), (2, 3));
    assert_eq!(rank_argument("[b]"), (1, 0));
}

#[test]
fn the_caster_and_the_aura_are_known_only_in_the_text_of_an_aura() {
    let mut sim = SimState::default();
    sim.player.buffs = vec![aura(498)];
    let shown = Reader {
        aura: Some(own_aura(77)),
        ..Reader::new(&sim)
    };
    check(&shown, &[("$@auracaster acts", "Caster acts")]);
    check(&Reader::new(&sim), &[("$@auracaster acts", " acts")]);
    assert_eq!(aura_of(&shown, 498).expect("aura").caster_name, "Caster");
    let foreign = Reader {
        aura: Some(ShownAura {
            caster: "target",
            ..own_aura(77)
        }),
        ..shown
    };
    assert!(aura_of(&foreign, 498).is_none(), "another caster");
    assert!(aura_of(&shown, 499).is_none());
}

/// `$@spelltooltip` adds no text, and only the tooltip of a spell adds the other tooltip.
#[test]
fn a_tooltip_reference_goes_to_the_tooltip() {
    let sim = SimState::default();
    let added = std::cell::RefCell::default();
    let reader = Reader {
        added_tooltips: Some(&added),
        ..Reader::new(&sim)
    };
    check(
        &reader,
        &[("a $@spelltooltip133 $@spelltooltip4000001 b", "a   b")],
    );
    assert_eq!(added.take(), [FIREBALL]);
    let mut sim = SimState::default();
    describe(&mut sim, UNKNOWN, "given text");
    let given = resolve_tooltip_description(&sim, UNKNOWN, false);
    assert_eq!(
        (given.text.as_str(), given.added_spells.len()),
        ("given text", 0)
    );
}

#[test]
fn the_versatility_is_a_percentage_in_a_text_and_a_fraction_in_an_expression() {
    let mut sim = SimState::default();
    sim.player.level = 90;
    let rows = match ACTIVE {
        ClientProfile::Retail => [(0, "0", "0"), (108, "2", "1"), (189, "3.5", "1.75")],
        ClientProfile::Ptr => [
            (0, "0.00", "0.00"),
            (108, "2.00", "1.00"),
            (189, "3.50", "1.75"),
        ],
        ClientProfile::WowForever => [
            (0, "0.00", "0.00"),
            (20, "2.00", "2.00"),
            (35, "3.50", "3.50"),
        ],
        _ => [
            (0, "0.00", "0.00"),
            (410, "2.00", "1.00"),
            (717, "3.50", "1.75"),
        ],
    };
    for ((rating, percent, reduction), amount) in rows.into_iter().zip(["200", "204", "207"]) {
        sim.player.stats.versatility_rating = rating;
        check(
            &Reader::new(&sim),
            &[
                ("$@versadmg", percent),
                ("$@versadmgred", reduction),
                ("${200*(1+$@versadmg)}", amount),
            ],
        );
    }
}

#[test]
fn the_range_of_a_text_is_the_largest_one_for_a_hostile_target() {
    let sim = SimState::default();
    // Charge has 8 to 25 yards, and no client has the other spell.
    check(
        &Reader::new(&sim),
        &[
            ("$100r $100R1 yds", "25 25 yds"),
            ("${$100r+1}", "26"),
            ("$r", "0"),
        ],
    );
}

#[test]
fn a_currency_is_the_amount_of_the_player() {
    let sim = SimState::default();
    check(&Reader::new(&sim), &[("$@currency999999 left", "0 left")]);
}

#[test]
fn an_expandable_text_shows_its_first_part_while_the_key_is_held() {
    let mut sim = SimState::default();
    let texts = ["a $@expandkey[more][less] b", "a $@expandkey[more] b"];
    let [released, held] = match ACTIVE {
        ClientProfile::WowForever => {
            let hint = "\n|cffBCBCBCHold SHIFT for additional info.|r";
            [
                [format!("a less b{hint}"), format!("a  b{hint}")],
                ["a more b"; 2].map(String::from),
            ]
        }
        ClientProfile::Ptr => [
            ["a less b", "a  b"].map(String::from),
            ["a more b"; 2].map(String::from),
        ],
        _ => [texts.map(String::from), texts.map(String::from)],
    };
    // Another key does not count.
    sim.modifier_keys.control = true;
    for (shift, wanted) in [(false, released), (true, held)] {
        sim.modifier_keys.shift = shift;
        for (text, want) in texts.iter().zip(&wanted) {
            check(&Reader::new(&sim), &[(text, want)]);
        }
    }
    // The gamepad style of the interface always shows the first part. PTR has no such style.
    if ACTIVE == ClientProfile::WowForever {
        sim.modifier_keys.shift = false;
        sim.cvars.set(STYLE_CVAR, "1");
        check(&Reader::new(&sim), &[(texts[0], "a more b")]);
    }
}
