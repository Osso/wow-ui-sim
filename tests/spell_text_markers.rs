//! The generated spell texts mark their amounts as `${14000}`, `${280:360}`, `$#12s` and `$/10;#12s`.
//! No Lua function may return such a mark: each one gives the text to the resolver.

use wow_ui_sim::lua_api::WowLuaEnv;

macro_rules! item_spells {
    ($client:literal) => {
        include_str!(concat!(
            "../data/blizzard/item_effect_texts/",
            $client,
            "-spells.tsv"
        ))
    };
}

#[cfg(feature = "client-retail")]
const ITEM_SPELLS: &str = item_spells!("retail");
#[cfg(feature = "client-ptr")]
const ITEM_SPELLS: &str = item_spells!("ptr");
#[cfg(feature = "client-wowforever")]
const ITEM_SPELLS: &str = item_spells!("wowforever");
#[cfg(feature = "client-mists")]
const ITEM_SPELLS: &str = item_spells!("mists");
#[cfg(feature = "client-wrath")]
const ITEM_SPELLS: &str = item_spells!("wrath");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const ITEM_SPELLS: &str = item_spells!("era");

fn marked_spells() -> Vec<u32> {
    let marked = spells_with(&["${", "$#", ";#"]);
    assert!(!marked.is_empty(), "the file of this client has marks");
    marked
}

/// A line without a tab belongs to the text of the row before it.
fn spells_with(marks: &[&str]) -> Vec<u32> {
    let mut marked: Vec<u32> = Vec::new();
    let mut spell = 0;
    for line in ITEM_SPELLS.lines() {
        if let Some((id, _)) = line.split_once('\t') {
            spell = id.parse().expect("spell ID");
        }
        if marks.iter().any(|mark| line.contains(mark)) {
            marked.push(spell);
        }
    }
    marked.dedup();
    marked
}

/// A mark of the generator, as a Lua pattern.
const MARK: &str = "%$[{#/*]";

/// `call` is a Lua expression of the variable `id`.
fn assert_no_mark(call: &str, ids: &[u32]) {
    assert_absent(MARK, call, ids);
}

fn assert_absent(pattern: &str, call: &str, ids: &[u32]) {
    let env = WowLuaEnv::new().expect("environment");
    let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
    let marked: String = env
        .eval(&format!(
            "local found = {{}} \
             for _, id in ipairs({{{}}}) do \
                 local text = {call} \
                 if text and text:find('{pattern}') then found[#found + 1] = id .. ': ' .. text end \
             end \
             return table.concat(found, '\\n', 1, math.min(#found, 10))",
            ids.join(",")
        ))
        .expect("texts");
    assert_eq!(marked, "", "{call}");
}

#[test]
fn spell_descriptions_have_no_mark() {
    const SPELL_TEXT: &str = "C_Spell.GetSpellDescription(id)";
    let spells = marked_spells();
    assert_absent("%$[#/*]", SPELL_TEXT, &spells);
    // A `${...}` with an undefined variable stays in the text of the client, as in 469059 of Era: VERIFIED on
    // Forever (clean room answer 389), INFERRED on Wrath and Era.
    let failed = spells_with(&["$#{"]);
    let complete: Vec<u32> = spells
        .into_iter()
        .filter(|id| !failed.contains(id))
        .collect();
    assert_no_mark(SPELL_TEXT, &complete);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn recipe_descriptions_have_no_mark() {
    const RECIPE_TEXT: &str = "C_TradeSkillUI.GetRecipeDescription(id)";
    let spells = marked_spells();
    assert_absent("%$[#/*]", RECIPE_TEXT, &spells);
    // The next test has the texts with a failed token: `${` is also a token of the client.
    let complete_text = format!("C_Spell.GetSpellDescription(id) and {RECIPE_TEXT}");
    assert_no_mark(&complete_text, &spells);
}

/// Flanking Strike uses the variables `$<mult>` and `$<damage>`, which it does not define. This getter keeps the raw
/// tokens, and `C_Spell.GetSpellDescription` has no value: VERIFIED on Retail (clean room answer 383), INFERRED on PTR.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn recipe_descriptions_keep_the_tokens_that_fail_in_the_client() {
    let env = WowLuaEnv::new().expect("environment");
    let values: i32 = env
        .eval("select('#', C_Spell.GetSpellDescription(256802))")
        .expect("number of values");
    assert_eq!(values, 0);
    let text: String = env
        .eval("C_TradeSkillUI.GetRecipeDescription(256802)")
        .expect("recipe text");
    for token in ["${$s1*$<mult>} Physical", "deals $<damage> Physical"] {
        assert!(text.contains(token), "{token}: {text}");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn trait_descriptions_have_no_mark() {
    use sim_data::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB};

    let spells = marked_spells();
    let entries: Vec<u32> = TRAIT_ENTRY_DB
        .values()
        .filter(|entry| {
            TRAIT_DEFINITION_DB
                .get(&entry.definition_id)
                .is_some_and(|definition| spells.contains(&definition.spell_id))
        })
        .map(|entry| entry.id)
        .collect();
    assert_no_mark("C_Traits.GetTraitDescription(id, 1)", &entries);
}

/// Entry 137086 has spell 18833 with the text `${94:116}`.
#[cfg(feature = "client-wowforever")]
#[test]
fn trait_descriptions_have_no_mark() {
    assert_no_mark("C_Traits.GetTraitDescription(id, 1)", &[137_086]);
}
