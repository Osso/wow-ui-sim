//! Shared generated-catalog lookup contracts, not original-consumer RED proof.
use std::collections::BTreeSet;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::spell_lookup::spell_exists;
use wow_ui_sim::traits;

/// The spells of the trait definitions that the client does not have.
fn dangling_trait_spells() -> BTreeSet<u32> {
    traits::TRAIT_DEFINITION_DB
        .values()
        .flat_map(|definition| {
            [
                definition.spell_id,
                definition.overrides_spell_id,
                definition.visible_spell_id,
            ]
        })
        .filter(|&id| id != 0 && !spell_exists(id))
        .collect()
}

/// KNOWN FAULT: Mists, Wrath, Era and Anniversary use the trait table of Retail, with 5,607 spells.
/// These clients have few of them, so their counts below pin that fault and not native data.
const DANGLING_COUNT: usize = if cfg!(feature = "client-mists") {
    5206
} else if cfg!(feature = "client-wrath") {
    5367
} else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    5479
} else {
    184
};

#[test]
fn dangling_70391_trait_spells_return_nil_info_and_no_texture() {
    let missing = dangling_trait_spells();
    // Concrete export census prevents an empty/vacuous unknown-lookup test.
    if cfg!(feature = "client-wowforever") {
        // camelot-traits-provenance.json: no SpellName or SpellMisc rows for these IDs.
        assert_eq!(
            missing,
            BTreeSet::from([20234, 22571, 407669, 426158, 1309389, 1310310, 1322612])
        );
    } else {
        assert_eq!(missing.len(), DANGLING_COUNT);
        assert!(missing.contains(&316099));
    }
    let env = WowLuaEnv::new().unwrap();
    for id in missing {
        env.exec(&format!(
            "assert(C_Spell.GetSpellInfo({id}) == nil); assert(select('#', C_Spell.GetSpellTexture({id})) == 0)"
        ))
        .unwrap_or_else(|error| panic!("dangling trait spell {id}: {error}"));
    }
}

#[test]
fn same_build_trait_definitions_retain_missing_and_revised_spell_ids() {
    let env = WowLuaEnv::new().unwrap();
    if cfg!(feature = "client-wowforever") {
        env.exec(r#"
            for _,row in ipairs({{134244,22571},{137633,20234}}) do
                local missing=C_Traits.GetDefinitionInfo(row[1]); assert(missing.spellID==row[2]); assert(C_Spell.GetSpellInfo(row[2])==nil); assert(select('#', C_Spell.GetSpellDescription(row[2]))==0)
            end
            for _,row in ipairs({{134816,5923},{134817,1224553}}) do
                local definition=C_Traits.GetDefinitionInfo(row[1]); assert(definition.spellID==row[2]); local spell=C_Spell.GetSpellInfo(row[2]); assert(spell and spell.spellID==row[2])
            end
        "#).unwrap();
        return;
    }
    env.exec(
        r#"
        local missing = C_Traits.GetDefinitionInfo(121056)
        assert(missing.spellID == 316099)
        assert(C_Spell.GetSpellInfo(missing.spellID) == nil)
        assert(select('#', C_Spell.GetSpellDescription(missing.spellID)) == 0)
        local revised = C_Traits.GetDefinitionInfo(108697)
        assert(revised.spellID == 1252217)
        "#,
    )
    .unwrap();
    // Only Retail and PTR have this spell.
    let spell_id: Option<i32> = env
        .eval("local spell = C_Spell.GetSpellInfo(1252217) return spell and spell.spellID")
        .unwrap();
    let has_spell = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    assert_eq!(spell_id, has_spell.then_some(1252217));
}
