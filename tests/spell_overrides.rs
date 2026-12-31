//! The spell that replaces another one, from a talent or supplied. See
//! `docs/specs/spell-overrides.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(lua: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(lua).expect("spell overrides");
}

/// Sentinel, node 81497 of the Protection tree, replaces Avenging Wrath.
#[cfg(not(feature = "client-wowforever"))]
const SENTINEL: &str = r#"
    BASE, SENTINEL, NODE = 31884, 389539, 81497
    A_Admin.LearnSpell(BASE)
    A_Admin.SetActionSlot(1, BASE)
    function commit(rank)
        A_Admin.SetTalentRank(NODE, rank)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
    end
    function slotSpell()
        local kind, spell = GetActionInfo(1)
        assert(kind == "spell")
        return spell
    end
    function check(spell)
        assert(C_Spell.GetOverrideSpell(BASE) == spell, "GetOverrideSpell")
        assert(C_SpellBook.FindSpellOverrideByID(BASE) == spell, "FindSpellOverrideByID")
        assert(slotSpell() == spell, "GetActionInfo")
        assert(GetActionTexture(1) == C_Spell.GetSpellTexture(spell), "GetActionTexture")
        assert(C_Spell.GetSpellIDForSpellIdentifier("Avenging Wrath") == spell, "name")
    end
"#;

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_committed_talent_replaces_its_base_spell_until_it_is_removed() {
    run(&format!(
        r#"{SENTINEL}
        check(BASE)
        A_Admin.SetTalentRank(NODE, 1)
        check(BASE) -- staged only
        commit(1)
        check(SENTINEL)
        local slot = C_SpellBook.FindSpellBookSlotForSpell(BASE)
        if slot then
            local item = C_SpellBook.GetSpellBookItemInfo(slot, Enum.SpellBookSpellBank.Player)
            assert(item.actionID == BASE and item.spellID == SENTINEL and item.name == "Sentinel")
        end
        for _, base in ipairs({{ C_SpellBook.FindBaseSpellByID, C_Spell.GetBaseSpell }}) do
            assert(base(SENTINEL) == BASE and base(BASE) == BASE)
        end
        assert(C_Spell.GetSpellIDForSpellIdentifier(BASE) == BASE, "an ID stays")
        commit(0)
        check(BASE)
        assert(C_SpellBook.FindBaseSpellByID(SENTINEL) == SENTINEL)
        "#
    ));
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_talent_replaces_a_known_base_only_and_only_for_its_specialization() {
    run(r#"
        local BASE, SENTINEL = 31884, 389539
        if C_SpellBook.IsSpellKnown(BASE) then A_Admin.UnlearnSpell(BASE) end
        assert(not C_SpellBook.IsSpellKnown(BASE), "the fixture needs an unknown base")
        A_Admin.SetTalentRank(81497, 1)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        assert(C_Spell.GetOverrideSpell(BASE) == BASE)
        assert(C_Spell.GetOverrideSpell(BASE, 0, false) == SENTINEL)
        assert(C_Spell.GetOverrideSpell(BASE, 66, false) == SENTINEL)
        assert(C_Spell.GetOverrideSpell(BASE, 65, false) == BASE)
        assert(C_Spell.GetOverrideSpell(BASE, 0, false, SENTINEL) == BASE)
    "#);
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_slot_has_the_cooldown_and_the_tooltip_of_the_replacing_spell() {
    run(&format!(
        r#"{SENTINEL}
        A_Admin.SetSpellCooldown(BASE, 7)
        A_Admin.SetSpellCooldown(SENTINEL, 90)
        assert(C_ActionBar.GetActionCooldown(1).duration == 7)
        commit(1)
        assert(C_ActionBar.GetActionCooldown(1).duration == 90)
        assert(C_TooltipInfo.GetAction(1).lines[1].leftText == "Sentinel")
        commit(0)
        assert(C_TooltipInfo.GetAction(1).lines[1].leftText == "Avenging Wrath")
        "#
    ));
}

/// Flash of Light, Fireball and Corruption: a supplied override needs no known spell.
#[test]
fn supplied_overrides_are_followed_to_the_last_one() {
    run(r#"
        local get = C_Spell.GetOverrideSpell
        A_Admin.SetSpellOverride(19750, 133)
        A_Admin.SetSpellOverride(133, 172)
        assert(get(19750) == 172 and C_SpellBook.FindSpellOverrideByID(19750) == 172)
        assert(C_SpellBook.FindBaseSpellByID(172) == 19750)
        assert(get(19750, 0, true, 172) == 133)
        A_Admin.SetSpellOverride(172, 19750)
        assert(get(19750) == 19750, "a ring gives the original spell")
        A_Admin.SetSpellOverride(19750, nil)
        assert(get(19750) == 19750 and get(133) == 19750)
        assert(not pcall(A_Admin.SetSpellOverride, 133, 133))
    "#);
}
