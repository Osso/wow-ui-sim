//! The record of a spell comes from the table of the client. See
//! `docs/specs/client-spell-table.md`.

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::spells::get_spell;

/// Clients with spell ranks that the trainer teaches.
const HAS_RANKS: bool = cfg!(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
));

#[test]
fn a_class_spell_has_the_school_and_the_first_target_of_the_client() {
    for (id, name, school, target) in [
        (133, "Fireball", 4, 6),
        (642, "Divine Shield", 2, 1),
        (430, "Drink", 1, 1),
    ] {
        let spell = get_spell(id).expect(name);
        assert_eq!(spell.name, name);
        assert_eq!(spell.school_mask, school, "{name}");
        assert_eq!(spell.implicit_target, target, "{name}");
    }
}

#[test]
fn the_subtext_is_the_rank_only_where_the_client_has_ranks() {
    for (id, rank) in [(133, "Rank 1"), (2575, "Apprentice"), (2576, "Journeyman")] {
        let expected = if HAS_RANKS { rank } else { "" };
        assert_eq!(get_spell(id).unwrap().subtext, expected, "spell {id}");
    }
}

/// 35395 is Crusader Strike, 395296 Ebon Might.
#[test]
fn a_spell_that_only_another_client_has_gives_no_record() {
    let no_crusader_strike = cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ));
    let is_retail = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    assert_eq!(get_spell(35395).is_none(), no_crusader_strike);
    assert_eq!(get_spell(395296).is_some(), is_retail);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_of_the_client_has_the_subtext_and_the_target_of_its_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Spell.GetSpellSubtext(81) == "Passive")
        assert(C_Spell.GetSpellSubtext(361178) == "Bronze")
        assert(C_Spell.IsSelfBuff(430), "Drink")
        assert(C_Spell.IsSpellHarmful(20271) and not C_Spell.IsSelfBuff(20271), "Judgment")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_without_a_value_has_an_empty_text() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', C_Spell.GetSpellSubtext(430)) == 1)
        assert(C_Spell.GetSpellSubtext(430) == "")
        assert(select('#', C_Spell.GetSpellSubtext(999999999)) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_host_mask_is_before_the_passive_attribute_of_the_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Spell.IsSpellPassive(81) and C_Spell.IsSpellPassive(196))
        assert(not C_Spell.IsSpellPassive(116) and not C_Spell.IsSpellPassive(999999999))
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .spell_passive_attribute_masks
        .extend([(81, 0), (116, 64)]);
    env.exec("assert(not C_Spell.IsSpellPassive(81) and C_Spell.IsSpellPassive(116))")
        .unwrap();
}
