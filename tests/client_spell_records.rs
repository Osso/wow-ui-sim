//! The subtext, the first target and the passive attribute of a spell come from the table of the
//! client. The simulator had no record of these spells. See `docs/specs/client-spell-table.md`.
#![cfg(any(feature = "client-retail", feature = "client-ptr"))]

use wow_ui_sim::lua_api::WowLuaEnv;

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
