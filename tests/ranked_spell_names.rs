//! A spell name selects the highest known rank in the casts, the macro action and the
//! spell queries. See `docs/specs/spell-cast-times.md`.
#![cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

const RANK_1: u32 = 19750;
const RANK_2: u32 = 19939;

/// A level 30 paladin with Flash of Light Rank 1 and 2. Rank 3 needs level 34.
fn paladin() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(
        r#"
        A_Admin.SetPlayerClass(2)
        A_Admin.SetPlayerLevel(30)
        A_Admin.LearnSpell(19939)
        A_Admin.LearnSpell(19750)
        A_Admin.SetPlayerPower(10000, 10000, 0)
        A_Admin.SetManualClock(1000)
        "#,
    )
    .expect("paladin setup");
    env
}

fn cast(env: &WowLuaEnv, text: &str) -> Option<u32> {
    env.exec(&format!(r#"CastSpellByName("{text}")"#))
        .expect("CastSpellByName");
    let state = env.state().borrow();
    state.casting.as_ref().map(|cast| cast.spell_id)
}

#[test]
fn a_name_casts_the_highest_known_rank() {
    assert_eq!(cast(&paladin(), "Flash of Light"), Some(RANK_2));
}

/// The Forever tables have rows for each rank of the spell book.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_higher_rank_has_its_own_cost_and_cast_time() {
    paladin()
        .exec(&format!(
            r#"
            local cost = assert(C_Spell.GetSpellPowerCost({RANK_2}))[1]
            assert(cost.cost == 50, cost.cost)
            assert(C_Spell.GetSpellPowerCost({RANK_1})[1].cost == 35)
            local info = C_Spell.GetSpellInfo({RANK_2})
            assert(info.castTime == 1500, info.castTime)
            "#
        ))
        .expect("rank 2 of Flash of Light");
}

#[test]
fn a_name_with_a_lower_rank_casts_that_rank() {
    assert_eq!(cast(&paladin(), "Flash of Light(Rank 1)"), Some(RANK_1));
}

#[test]
fn a_rank_that_is_not_known_casts_nothing() {
    assert_eq!(cast(&paladin(), "Flash of Light(Rank 3)"), None);
}

#[test]
fn a_macro_action_shows_the_rank_that_it_casts() {
    let env = paladin();
    env.exec(
        r##"
        local body = "#showtooltip Flash of Light\n/cast Flash of Light"
        A_Admin.SetMacroActionSlot(201, CreateMacro("Heal", 134400, body, false))
        "##,
    )
    .expect("macro");
    // The data of a Forever macro slot has the macro index as its ID (answer 241 section 5),
    // so `GetActionInfo` names the spell there.
    let shown = if cfg!(feature = "client-wowforever") {
        "select(2, GetActionInfo(201))"
    } else {
        "C_TooltipInfo.GetAction(201).id"
    };
    env.exec(&format!("assert({shown} == {RANK_2}, {shown})"))
        .expect("macro rank");
}

#[test]
fn usability_by_name_needs_a_known_rank() {
    paladin()
        .exec(
            r#"
            assert(C_Spell.IsSpellUsable("Flash of Light"))
            assert(C_Spell.IsSpellUsable("Flash of Light(Rank 1)"))
            assert(not C_Spell.IsSpellUsable("Flash of Light(Rank 3)"))
            "#,
        )
        .expect("usability by name");
}

#[test]
fn cooldown_by_name_reads_the_highest_known_rank() {
    let env = paladin();
    env.state().borrow_mut().spell_cooldowns.insert(
        RANK_2,
        SpellCooldownState {
            start: 1000.0,
            duration: 8.0,
        },
    );
    env.exec(
        r#"
        assert(select(2, GetSpellCooldown("Flash of Light")) == 8)
        assert(select(2, GetSpellCooldown("Flash of Light(Rank 1)")) == 0)
        assert(C_Spell.GetSpellCooldown("Flash of Light").duration == 8)
        "#,
    )
    .expect("cooldown by name");
}

#[test]
fn spell_info_by_name_reads_the_highest_known_rank() {
    paladin()
        .exec(&format!(
            r#"
            assert(C_Spell.GetSpellInfo("Flash of Light").spellID == {RANK_2})
            assert(C_Spell.GetSpellInfo("flash of light(Rank 1)").spellID == {RANK_1})
            assert(C_Spell.GetSpellTexture("Flash of Light") == C_Spell.GetSpellTexture({RANK_2}))
            "#
        ))
        .expect("spell info by name");
}

/// The globals of Era and Anniversary. Forever does not have them.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_classic_globals_follow_the_same_name_rule() {
    paladin()
        .exec(&format!(
            r#"
            assert(select(7, GetSpellInfo("Flash of Light")) == {RANK_2})
            assert(select(7, GetSpellInfo("Flash of Light(Rank 1)")) == {RANK_1})
            assert(select(7, GetSpellInfo("Blacksmithing")) == 2018)
            assert(GetSpellInfo("Flash of Light(Rank 3)") == nil)
            assert(GetSpellInfo("Frostbolt") == nil)
            assert(GetSpellTexture("Flash of Light") == GetSpellTexture({RANK_2}))
            assert(GetSpellTexture("Frostbolt") == nil)
            assert(IsUsableSpell("Flash of Light"))
            assert(IsUsableSpell("Flash of Light(Rank 1)"))
            assert(not IsUsableSpell("Flash of Light(Rank 3)"))
            "#
        ))
        .expect("spell globals by name");
}

#[test]
fn a_name_that_the_player_does_not_know_gives_nil() {
    paladin()
        .exec(
            r#"
            assert(C_Spell.GetSpellInfo("Flash of Light(Rank 3)") == nil)
            assert(C_Spell.GetSpellInfo("Frostbolt") == nil)
            assert(C_Spell.GetSpellTexture("Frostbolt") == nil)
            -- An ID still gives the record of a spell that is not known.
            assert(C_Spell.GetSpellInfo(19940).spellID == 19940)
            assert(C_Spell.GetSpellInfo(116) ~= nil)
            "#,
        )
        .expect("unknown names");
}

/// 2575 is Mining and 2018 Blacksmithing, the profession lines of the book. Growl is a row
/// that the host gives to the pet book.
#[test]
fn a_query_by_name_finds_the_profession_and_pet_spells_of_the_books() {
    let env = paladin();
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    env.exec(
        r#"
        A_Admin.SetPetSpells('[{"spellId": 2649, "name": "Growl", "subtext": "Rank 1", "icon": 132270}]')
        assert(C_Spell.GetSpellInfo("Mining").spellID == 2575)
        assert(C_Spell.GetSpellInfo("Blacksmithing").spellID == 2018)
        assert(C_Spell.GetSpellInfo("Growl(Rank 1)").spellID == 2649)
        assert(C_Spell.GetSpellIDForSpellIdentifier("growl") == 2649)
        assert(C_Spell.GetSpellInfo("Growl(Rank 2)") == nil)
        "#,
    )
    .expect("book names");
    // The player does not cast a pet spell by its name.
    assert_ne!(cast(&env, "Growl"), Some(2649));
}

/// 14916 is Growl Rank 2, a spell of the `Pet - Generic` line.
#[test]
fn a_pet_ability_has_a_record_by_id_and_no_book_of_the_player_has_it() {
    let env = paladin();
    env.exec(
        r#"
        assert(C_Spell.GetSpellInfo(14916).name == "Growl")
        assert(C_Spell.GetSpellSubtext(14916) == "Rank 2")
        assert(not IsSpellKnown(14916))
        assert(C_Spell.GetSpellInfo("Growl") == nil)
        "#,
    )
    .expect("pet ability record");
}
