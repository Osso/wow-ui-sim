//! The pet tab of the original spellbook of Mists, Era and Anniversary.
//! Names, subtexts and icons are rows of SpellName, Spell and SpellMisc of each client.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-mists")]
const ROWS: &str = r#"
    PET_TAB, GROWL_SUBTEXT, PASSIVE_NAME = SpellBookFrameTabButton3, 'Basic Ability', 'Avoidance'
    PET_ROWS = [=[[
        {"spellId": 2649, "name": "Growl", "subtext": "Basic Ability", "icon": 132270},
        {"spellId": 17253, "name": "Bite", "subtext": "Basic Attack", "icon": 132127},
        {"spellId": 65220, "name": "Avoidance", "subtext": "Passive", "icon": 136126, "passive": true}
    ]]=]
"#;
#[cfg(not(feature = "client-mists"))]
const ROWS: &str = r#"
    PET_TAB, GROWL_SUBTEXT, PASSIVE_NAME = SpellBookFrameTabButton2, 'Rank 1', 'Bestial Swiftness'
    PET_ROWS = [=[[
        {"spellId": 2649, "name": "Growl", "subtext": "Rank 1", "icon": 132270},
        {"spellId": 17253, "name": "Bite", "subtext": "Rank 1", "icon": 132278},
        {"spellId": 19596, "name": "Bestial Swiftness", "icon": 132120, "passive": true}
    ]]=]
"#;

const HELPERS: &str = r#"
    A_Admin.SetPetActionSlot(1, 'Growl', [[Interface\Icons\Ability_Physical_Taunt]], 2649)
    A_Admin.SetPetSpells(PET_ROWS)
    function petButton(slot)
        for index = 1, SPELLS_PER_PAGE do
            local button = _G['SpellButton' .. index]
            if SpellBook_GetSpellBookSlot(button) == slot then return button end
        end
        error('no button for pet spell ' .. slot)
    end
    function shownText(button, part)
        return _G[button:GetName() .. part]:GetText()
    end
"#;

fn pet_env() -> WowLuaEnv {
    let env = classic_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.class_index = 3;
        sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
        sim.lua_errors.clear();
    }
    env.exec(ROWS).unwrap();
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn the_pet_tab_lists_the_supplied_pet_spells() {
    let env = pet_env();
    env.exec(
        r#"
        local count, token = HasPetSpells()
        assert(count == 3 and token == 'PET')
        ToggleSpellBook(BOOKTYPE_PET)
        assert(SpellBookFrame:IsShown() and SpellBookFrame.bookType == BOOKTYPE_PET)
        assert(PET_TAB:IsShown(), 'the pet tab')
        local growl = petButton(1)
        assert(shownText(growl, 'SpellName') == 'Growl')
        assert(shownText(growl, 'SubSpellName') == GROWL_SUBTEXT)
        assert(shownText(petButton(2), 'SpellName') == 'Bite')
        local passive = petButton(3)
        assert(shownText(passive, 'SpellName') == PASSIVE_NAME and passive.isPassive)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetSpellBookItem(1, BOOKTYPE_PET)
        assert(GameTooltipTextLeft1:GetText() == 'Growl')
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_pet_spell_button_uses_the_action_on_the_pet_bar() {
    let env = pet_env();
    env.exec("ToggleSpellBook(BOOKTYPE_PET); petButton(1):Click('LeftButton')")
        .unwrap();
    assert!(env.state().borrow().pet_actions[0].is_active);
    assert!(env.state().borrow().casting.is_none());

    env.exec("petButton(1):Click('RightButton')").unwrap();
    assert!(env.state().borrow().pet_actions[0].auto_cast_enabled);
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_action_bar_queries_find_a_pet_spell() {
    let env = pet_env();
    env.exec(
        r#"
        assert(C_ActionBar.HasPetActionPetBarIndices(2649))
        assert(C_ActionBar.GetPetActionPetBarIndices(2649)[1] == 1)
        assert(not C_ActionBar.HasPetActionPetBarIndices(17253))
        assert(select('#', C_ActionBar.GetPetActionPetBarIndices(17253)) == 0)
        assert(not C_ActionBar.HasPetActionButtons(2649))
        A_Admin.SetActionSlot(3, 2649)
        assert(C_ActionBar.HasPetActionButtons(2649))
        assert(C_ActionBar.FindPetActionButtons(2649)[1] == 3)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn only_a_pet_spell_on_no_bar_has_the_highlight() {
    let env = pet_env();
    env.exec(
        r#"
        ToggleSpellBook(BOOKTYPE_PET)
        assert(not petButton(1).SpellHighlightTexture:IsShown(), 'Growl is on the pet bar')
        assert(petButton(2).SpellHighlightTexture:IsShown(), 'Bite is on no bar')
        assert(not petButton(3).SpellHighlightTexture:IsShown(), 'a passive spell')
        "#,
    )
    .unwrap();
}

#[test]
fn without_a_pet_there_is_no_pet_book() {
    let env = pet_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.pet = Default::default();
    }
    env.exec(
        r#"
        assert(select('#', HasPetSpells()) == 0)
        ToggleSpellBook(BOOKTYPE_PET)
        assert(not SpellBookFrame:IsShown())
        assert(not pcall(A_Admin.SetPetSpells, PET_ROWS), 'no pet to teach')
        "#,
    )
    .unwrap();
}
