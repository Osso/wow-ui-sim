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

/// Righteous Judgment, node 93523 of the Holy tree, replaces Consecration, a spell of the class.
#[cfg(not(feature = "client-wowforever"))]
const TALENT_SCRIPT: &str = r#"
    BASE, TALENT, NODE = 26573, 414113, 93523
    A_Admin.SetSpec(1)
    A_Admin.ResetTalents()
    A_Admin.SetActionSlot(1, BASE)
    BASE_TEXTURE = GetActionTexture(1)
    A_Admin.SetActionSlot(2, TALENT)
    TALENT_TEXTURE = GetActionTexture(2)
    assert(BASE_TEXTURE ~= TALENT_TEXTURE)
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
        local texture = spell == BASE and BASE_TEXTURE or TALENT_TEXTURE
        assert(GetActionTexture(1) == texture, "GetActionTexture")
        assert(C_Spell.GetSpellIDForSpellIdentifier("Consecration") == spell, "name")
    end
"#;

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_committed_talent_replaces_its_base_spell_until_it_is_removed() {
    run(&format!(
        r#"{TALENT_SCRIPT}
        check(BASE)
        A_Admin.SetTalentRank(NODE, 1)
        check(BASE) -- staged only
        commit(1)
        check(TALENT)
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(BASE)
        local item = C_SpellBook.GetSpellBookItemInfo(slot, bank)
        assert(item.actionID == BASE and item.spellID == TALENT and item.name == "Righteous Judgment")
        for _, base in ipairs({{ C_SpellBook.FindBaseSpellByID, C_Spell.GetBaseSpell }}) do
            assert(base(TALENT) == BASE and base(BASE) == BASE)
        end
        assert(C_Spell.GetSpellIDForSpellIdentifier(BASE) == BASE, "an ID stays")
        commit(0)
        check(BASE)
        assert(C_SpellBook.FindBaseSpellByID(TALENT) == TALENT)
        "#
    ));
}

/// Node 81497 of the Protection tree replaces Avenging Wrath, which is itself a talent: a player
/// without it does not know it.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_talent_replaces_a_known_base_only_and_only_for_its_specialization() {
    run(r#"
        local get, BASE, TALENT = C_Spell.GetOverrideSpell, 31884, 389539
        local PROTECTION, RETRIBUTION = 66, 70
        A_Admin.ResetTalents()
        A_Admin.SetTalentRank(81497, 1)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        assert(not C_SpellBook.IsSpellKnown(BASE), "the fixture needs an unknown base")
        assert(get(BASE) == BASE and get(BASE, 0, false) == TALENT)
        A_Admin.LearnSpell(BASE)
        assert(get(BASE) == TALENT and get(BASE, PROTECTION) == TALENT)
        assert(get(BASE, RETRIBUTION) == BASE and get(BASE, 0, true, TALENT) == BASE)
    "#);
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_slot_has_the_cooldown_and_the_tooltip_of_the_replacing_spell() {
    run(&format!(
        r#"{TALENT_SCRIPT}
        A_Admin.SetSpellCooldown(BASE, 7)
        A_Admin.SetSpellCooldown(TALENT, 90)
        assert(C_ActionBar.GetActionCooldown(1).duration == 7)
        commit(1)
        assert(C_ActionBar.GetActionCooldown(1).duration == 90)
        assert(C_TooltipInfo.GetAction(1).lines[1].leftText == "Righteous Judgment")
        commit(0)
        assert(C_TooltipInfo.GetAction(1).lines[1].leftText == "Consecration")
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
        assert(C_SpellBook.FindBaseSpellByID(172) == 133, "one step")
        assert(get(19750, 0, true, 172) == 133)
        A_Admin.SetSpellOverride(172, 19750)
        assert(get(19750) == 19750, "a ring gives the original spell")
        A_Admin.SetSpellOverride(19750, nil)
        assert(get(19750) == 19750 and get(133) == 19750)
        assert(not pcall(A_Admin.SetSpellOverride, 133, 133))
    "#);
}

/// Eternal Flame of the hero tree Herald of the Sun, node 95095, replaces Word of Glory. Node 99839
/// is the choice of the hero tree of a Holy Paladin.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_staged_hero_tree_changes_no_override_before_the_commit() {
    run(r#"
        local BASE, TALENT, CHOICE, HERALD, LIGHTSMITH = 85673, 156322, 99839, 123362, 123359
        A_Admin.SetPlayerLevel(GetMaxPlayerLevel())
        local function commit()
            assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        end
        A_Admin.SetSpec(1)
        A_Admin.LearnSpell(BASE)
        A_Admin.SetTalentSelection(CHOICE, HERALD)
        A_Admin.SetTalentRank(95095, 1)
        commit()
        assert(C_Spell.GetOverrideSpell(BASE) == TALENT, "committed")
        A_Admin.SetTalentSelection(CHOICE, LIGHTSMITH)
        assert(C_Spell.GetOverrideSpell(BASE) == TALENT, "staged only")
        commit()
        assert(C_Spell.GetOverrideSpell(BASE) == BASE, "other hero tree")
    "#);
}

/// Hammer of Justice, replaced by Flash of Light.
#[test]
fn the_slot_has_the_cast_and_the_use_of_the_replacing_spell() {
    run(r#"
        local BASE, OTHER, REAGENT = 853, 19750, 19751
        A_Admin.LearnSpell(BASE)
        A_Admin.SetActionSlot(1, BASE)
        A_Admin.SetSpellReagent(BASE, REAGENT, 1)
        assert(not C_ActionBar.IsUsableAction(1), "reagent of the base")
        A_Admin.SetSpellOverride(BASE, OTHER)
        assert(C_ActionBar.IsUsableAction(1), "the replacing spell needs no reagent")
        assert(not C_ActionBar.IsCurrentAction(1))
        UseAction(1)
        assert(C_Spell.IsCurrentSpell(OTHER) and not C_Spell.IsCurrentSpell(BASE), "cast")
        assert(C_ActionBar.IsCurrentAction(1), "current action")
    "#);
}

/// The order of the queues: clean room answer 547.
#[test]
fn an_override_sends_its_events_once_when_it_starts_and_when_it_ends() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("A_Admin.SetSpellOverride(172, 116)").unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        SEEN = {}
        local frame = CreateFrame("Frame")
        for _, event in ipairs({
            "COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED", "SPELL_UPDATE_ICON", "SPELLS_CHANGED",
        }) do
            frame:RegisterEvent(event)
        end
        frame:SetScript("OnEvent", function(_, event, base, replacement)
            local now = C_Spell.GetOverrideSpell(19750)
            local values = { event, tostring(base), tostring(replacement), tostring(now) }
            table.insert(SEEN, table.concat(values, " "))
        end)
        function expect(...)
            local seen = table.concat(SEEN, "\n")
            assert(seen == table.concat({ ... }, "\n"), seen)
            SEEN = {}
        end
        A_Admin.SetSpellOverride(19750, 133)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        expect(
            "COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED 19750 133 133",
            "SPELL_UPDATE_ICON 19750 nil 133",
            "SPELLS_CHANGED nil nil 133"
        )
        A_Admin.SetSpellOverride(19750, nil)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        expect(
            "COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED 19750 nil 19750",
            "SPELL_UPDATE_ICON 19750 nil 19750",
            "SPELLS_CHANGED nil nil 19750"
        )
        "#,
    )
    .unwrap();
}

/// The original action button and the original spellbook row, without a new look at the page.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_stock_button_and_the_stock_book_follow_the_talent() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(TALENT_SCRIPT).unwrap();
    env.exec(
        r#"
        -- `SetActionSlot` sends no event on this client.
        C_ActionBar.ForceUpdateAction(1)
        C_ActionBar.ForceUpdateAction(2)
        PlayerSpellsUtil.ToggleSpellBookFrame()
        local book = PlayerSpellsFrame.SpellBookFrame
        assert(book:GoToSpell(BASE, true), "no row")
        function row()
            local found
            book:ForEachDisplayedSpell(function(item)
                if item.spellBookItemInfo.actionID == BASE then found = item end
            end)
            return found
        end
        BUTTON_ICON, ROW_ICON = ActionButton1.icon:GetTexture(), row().Button.Icon:GetTexture()
        assert(BUTTON_ICON ~= ActionButton2.icon:GetTexture())
        assert(row().Name:GetText() == "Consecration")
        commit(1)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        assert(ActionButton1.icon:GetTexture() == ActionButton2.icon:GetTexture(), "button")
        assert(row().Name:GetText() == "Righteous Judgment", row().Name:GetText())
        assert(row().Button.Icon:GetTexture() ~= ROW_ICON, "row icon")
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetAction(1)
        assert(GameTooltipTextLeft1:GetText() == "Righteous Judgment")
        commit(0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        assert(ActionButton1.icon:GetTexture() == BUTTON_ICON, "old button")
        assert(row().Name:GetText() == "Consecration")
        assert(row().Button.Icon:GetTexture() == ROW_ICON, "old row icon")
        "#,
    )
    .unwrap();
}

/// Numeric IDs: the cooldown is that of the given spell; the first icon and the tooltip are those
/// of the replacing spell (answer 547).
#[test]
fn a_numeric_id_keeps_its_cooldown_and_gets_the_icon_and_the_tooltip_of_the_override() {
    run(r#"
        A_Admin.SetSpellCooldown(133, 90)
        local own = C_Spell.GetSpellTexture(19750)
        A_Admin.SetSpellOverride(19750, 133)
        assert(C_Spell.GetSpellCooldown(19750).duration == 0)
        local icon, original = C_Spell.GetSpellTexture(19750)
        assert(icon == C_Spell.GetSpellTexture(133) and original == own and icon ~= own)
        local info = C_Spell.GetSpellInfo(19750)
        assert(info.iconID == icon and info.originalIconID == own and info.spellID == 19750)
        assert(C_TooltipInfo.GetSpellByID(19750).lines[1].leftText == "Fireball")
    "#);
}

/// Judgment 20271 is a spell of each Paladin. The rows of `SpecializationSpells` replace it for Holy
/// and Protection, and have none for Retribution.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_specialization_replaces_a_spell_of_the_class() {
    run(r#"
        local BASE, HOLY, PROTECTION = 20271, 275773, 275779
        A_Admin.ResetTalents()
        A_Admin.SetActionSlot(1, BASE)
        for index, expected in ipairs({ HOLY, PROTECTION, BASE }) do
            A_Admin.SetSpec(index)
            assert(C_Spell.GetOverrideSpell(BASE) == expected, "GetOverrideSpell " .. index)
            assert(select(2, GetActionInfo(1)) == expected, "GetActionInfo " .. index)
        end
        A_Admin.SetSpec(2)
        assert(C_Spell.GetOverrideSpell(BASE, 0, true, PROTECTION) == BASE)
        assert(C_SpellBook.FindBaseSpellByID(PROTECTION) == BASE)
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(BASE)
        local item = C_SpellBook.GetSpellBookItemInfo(slot, bank)
        assert(item.actionID == BASE and item.spellID == PROTECTION)
        local count = 0
        for line = 1, C_SpellBook.GetNumSpellBookSkillLines() do
            local info = C_SpellBook.GetSpellBookSkillLineInfo(line)
            for index = 1, info.offSpecID and 0 or info.numSpellBookItems do
                local found = C_SpellBook.GetSpellBookItemInfo(info.itemIndexOffset + index, bank)
                count = count + (found.spellID == PROTECTION and 1 or 0)
            end
        end
        assert(count == 1, "the replacing spell has no second item: " .. count)
    "#);
}
