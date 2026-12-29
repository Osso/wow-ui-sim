use super::super::{Reader, resolve_text};
use super::*;
use crate::c_api::spell_tooltip::SpellTooltipInput;
use crate::lua_api::WowLuaEnv;
use crate::lua_api::state::SimState;

const FIREBALL: u32 = 133;
/// Not a spell of a client.
const UNKNOWN: u32 = 4_000_001;
const SHOWN_ROW: &str = r#"
    local function longest(lines)
        local text = ""
        for _, line in ipairs(lines) do
            if line.leftText and #line.leftText > #text then text = line.leftText end
        end
        return text
    end
"#;

fn describe(sim: &mut SimState, spell_id: u32, text: String) {
    let input = SpellTooltipInput {
        description: Some(text),
        ..Default::default()
    };
    sim.spell_tooltip_inputs.insert(spell_id, input);
}

/// A text whose byte number `size` is the first of the two bytes of "é".
fn broken_at(size: usize) -> String {
    "a".repeat(size - 1) + "é and more"
}

/// The length and the last byte of the text that `code` gives for Fireball.
fn length_and_last_byte(env: &WowLuaEnv, text: String, code: &str) -> (i32, i32) {
    describe(&mut env.state().borrow_mut(), FIREBALL, text);
    env.eval(&format!(
        "{SHOWN_ROW} local text = {code} return #text, text:byte(-1)"
    ))
    .unwrap()
}

#[test]
fn the_cut_counts_bytes() {
    for (length, api, tooltip) in [
        (0, 0, 0),
        (1023, 1023, 1023),
        (1024, 1023, 1024),
        (2047, 1023, 2047),
        (2048, 1023, 2047),
    ] {
        let text = "a".repeat(length);
        assert_eq!(cut(&text, API_BYTES).len(), api, "{length}");
        assert_eq!(cut(&text, TOOLTIP_BYTES).len(), tooltip, "{length}");
    }
}

#[test]
fn the_cut_can_break_a_character_and_a_colour_code() {
    assert_eq!(cut("aé", 2), b"a\xC3");
    assert_eq!(cut_characters("aé", 2), ("a", &b"\xC3"[..]));
    assert_eq!(cut_characters("aé", 3), ("aé", &b""[..]));
    assert_eq!(cut_characters("aé", usize::MAX), ("aé", &b""[..]));
    assert_eq!(cut("a|cffff0000b|r", 5), b"a|cff");
}

/// The client cuts the text of the other spell first. The result is the same without that cut.
#[test]
fn an_included_text_is_part_of_the_same_buffer() {
    let mut sim = SimState::default();
    let included = "b".repeat(2050);
    describe(&mut sim, UNKNOWN, included.clone());
    let whole = resolve_text(&Reader::new(&sim), FIREBALL, "a$@spelldesc4000001c");
    let cut_first = format!("a{}c", &included[..TOOLTIP_BYTES]);
    for size in [API_BYTES, TOOLTIP_BYTES] {
        assert_eq!(cut(&whole, size), cut(&cut_first, size));
        assert_eq!(
            cut(&whole, size),
            format!("a{}", &included[1..size]).as_bytes()
        );
    }
}

#[test]
fn get_spell_description_gives_1023_bytes() {
    let env = WowLuaEnv::new().unwrap();
    let code = "C_Spell.GetSpellDescription(133)";
    let a = i32::from(b'a');
    for (length, want) in [(1023, 1023), (1024, 1023), (2048, 1023)] {
        let given = length_and_last_byte(&env, "a".repeat(length), code);
        assert_eq!(given, (want, a), "{length}");
    }
    let given = length_and_last_byte(&env, broken_at(API_BYTES), code);
    assert_eq!(given, (1023, 0xC3));
}

#[test]
fn a_spell_tooltip_gives_2047_bytes() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let code = "longest(C_TooltipInfo.GetSpellByID(133).lines)";
    let a = i32::from(b'a');
    for (length, want) in [(1023, 1023), (1024, 1024), (2048, 2047)] {
        let given = length_and_last_byte(&env, "a".repeat(length), code);
        assert_eq!(given, (want, a), "{length}");
    }
    let given = length_and_last_byte(&env, broken_at(TOOLTIP_BYTES), code);
    assert_eq!(given, (2047, 0xC3));
}

/// A row with a broken character stays: from the spell, and from an addon that adds the text of the API.
/// The stock `TooltipDataHandler.lua` has `SetSpellByID` and adds the rows of the data; it is not loaded here.
#[test]
fn a_tooltip_shows_a_text_with_a_broken_character() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    for (fill, bytes) in [
        (
            "for _, line in ipairs(C_TooltipInfo.GetSpellByID(133).lines) do tip:AddLine(line.leftText) end",
            TOOLTIP_BYTES,
        ),
        (
            "tip:AddLine('title') tip:AddLine(C_Spell.GetSpellDescription(133))",
            API_BYTES,
        ),
    ] {
        describe(&mut env.state().borrow_mut(), FIREBALL, broken_at(bytes));
        let rows: f64 = env
            .eval(&format!(
                "local tip = CreateFrame('GameTooltip', nil, UIParent) \
                 tip:SetOwner(UIParent, 'ANCHOR_NONE') {fill} return tip:NumLines()"
            ))
            .unwrap();
        assert!(rows > 1.0, "{fill}");
        let want = "a".repeat(bytes - 1) + "\u{FFFD}";
        let sim = env.state().borrow();
        let is_shown = sim
            .tooltips
            .values()
            .any(|tooltip| tooltip.lines.iter().any(|line| line.left_text == want));
        assert!(is_shown, "{fill}");
    }
}
