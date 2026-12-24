//! The pet tab of the original spellbook of Mists, Era and Anniversary.
//! Names, subtexts and icons are rows of SpellName, Spell and SpellMisc of each client.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::event_log;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-mists")]
use wow_ui_sim::lua_api::state::PetActionSlot;
use wow_ui_sim::lua_api::state::{CursorInfo, ShapeshiftForm, SpellCooldownState};

#[cfg(feature = "client-mists")]
const ROWS: &str = r#"
    PET_TAB, GROWL_SUBTEXT, PASSIVE_NAME = SpellBookFrameTabButton3, 'Basic Ability', 'Avoidance'
    BOOK_COUNT, GROWL_ACTION, BITE_ACTION = 10, 0x01000A59, 0x01004365
    PET_ROWS = [=[[
        {"spellId": 2649, "name": "Growl", "subtext": "Basic Ability", "icon": 132270},
        {"spellId": 17253, "name": "Bite", "subtext": "Basic Attack", "icon": 132127},
        {"spellId": 65220, "name": "Avoidance", "subtext": "Passive", "icon": 136126, "passive": true}
    ]]=]
"#;
#[cfg(not(feature = "client-mists"))]
const ROWS: &str = r#"
    PET_TAB, GROWL_SUBTEXT, PASSIVE_NAME = SpellBookFrameTabButton2, 'Rank 1', 'Bestial Swiftness'
    BOOK_COUNT, GROWL_ACTION, BITE_ACTION = 3, 2649, 17253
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
        assert(count == BOOK_COUNT and token == 'PET')
        assert(select(2, GetSpellBookItemInfo(1, 'pet')) == GROWL_ACTION)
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

/// Growl is spell 2649, in the pet book only.
#[test]
fn a_dragged_pet_spell_button_puts_the_spell_on_the_cursor() {
    let env = pet_env();
    env.exec(
        r#"
        ToggleSpellBook(BOOKTYPE_PET)
        for slot = 1, BOOK_COUNT do
            if GetSpellBookItemName(slot, BOOKTYPE_PET) == 'Growl' then
                local button = petButton(slot)
                button:GetScript('OnDragStart')(button)
            end
        end
        assert(GetCursorInfo() == 'spell', tostring(GetCursorInfo()))
        "#,
    )
    .unwrap();
    let cursor = env.state().borrow().cursor_item.clone();
    assert!(
        matches!(cursor, Some(CursorInfo::Spell { spell_id: 2649 })),
        "{cursor:?}"
    );
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Bite has a cooldown of its own (Mists) or of its category (Era), so the second cast fails.
#[test]
fn the_pet_casts_a_book_spell_that_is_on_no_bar() {
    let env = pet_env();
    env.exec("ToggleSpellBook(BOOKTYPE_PET)").unwrap();
    event_log::install(&env);
    let casts = || -> Vec<String> {
        let events = event_log::take(&env);
        let fields = events.iter().map(|event| event.split('|').collect());
        fields
            .filter(|fields: &Vec<&str>| fields[0].starts_with("UNIT_SPELLCAST_"))
            .map(|fields| format!("{} {} {}", fields[0], fields[1], fields[3]))
            .collect()
    };
    env.exec("petButton(2):Click('LeftButton')").unwrap();
    assert_eq!(casts(), ["UNIT_SPELLCAST_SUCCEEDED pet 17253"]);
    assert!(env.state().borrow().casting.is_none());
    assert!(env.state().borrow().gcd.is_none());

    env.exec("petButton(2):Click('LeftButton')").unwrap();
    assert_eq!(casts(), ["UNIT_SPELLCAST_FAILED pet 17253"]);

    env.exec("CastSpell(3, BOOKTYPE_PET)").unwrap();
    assert_eq!(casts(), Vec::<String>::new(), "a passive spell");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_action_bar_queries_find_a_pet_spell() {
    let env = pet_env();
    env.exec(
        r#"
        assert(C_ActionBar.HasPetActionPetBarIndices(GROWL_ACTION))
        assert(C_ActionBar.GetPetActionPetBarIndices(GROWL_ACTION)[1] == 1)
        assert(not C_ActionBar.HasPetActionPetBarIndices(BITE_ACTION))
        assert(select('#', C_ActionBar.GetPetActionPetBarIndices(BITE_ACTION)) == 0)
        assert(not C_ActionBar.HasPetActionButtons(GROWL_ACTION))
        A_Admin.SetActionSlot(3, 2649)
        "#,
    )
    .unwrap();
    #[cfg(not(feature = "client-mists"))]
    env.exec(
        r#"
        assert(C_ActionBar.HasPetActionButtons(GROWL_ACTION))
        assert(C_ActionBar.FindPetActionButtons(GROWL_ACTION)[1] == 3)
        "#,
    )
    .unwrap();
    // The Mists client does not search the player bars (clean-room answer 162, point 4).
    #[cfg(feature = "client-mists")]
    env.exec(
        r#"
        assert(C_ActionBar.HasPetActionButtons(GROWL_ACTION) == false)
        assert(select('#', C_ActionBar.FindPetActionButtons(GROWL_ACTION)) == 0)
        assert(not C_ActionBar.HasPetActionPetBarIndices(2649), 'a spell ID is no pet action')
        "#,
    )
    .unwrap();
}

/// Clean-room answer 162, point 3.
#[cfg(feature = "client-mists")]
#[test]
fn the_commands_and_modes_follow_the_pet_spells() {
    let env = pet_env();
    env.exec(
        r#"
        local expected = {
            { PET_ACTION_ATTACK, PET_ATTACK_TEXTURE, 0x07000002 },
            { PET_ACTION_FOLLOW, PET_FOLLOW_TEXTURE, 0x07000001 },
            { PET_ACTION_MOVE_TO, PET_MOVE_TO_TEXTURE, 0x07000004 },
            { PET_ACTION_WAIT, PET_WAIT_TEXTURE, 0x07000000 },
            { PET_MODE_ASSIST, PET_ASSIST_TEXTURE, 0x06000003 },
            { PET_MODE_DEFENSIVE, PET_DEFENSIVE_TEXTURE, 0x06000001 },
            { PET_MODE_PASSIVE, PET_PASSIVE_TEXTURE, 0x06000000 },
        }
        for index, entry in ipairs(expected) do
            local slot = 3 + index
            local kind, action = GetSpellBookItemInfo(slot, 'pet')
            assert(kind == 'PETACTION' and action == entry[3], 'action of slot ' .. slot)
            assert(entry[1] and GetSpellBookItemName(slot, 'pet') == entry[1], 'name of ' .. slot)
            assert(entry[2] and GetSpellBookItemTexture(slot, 'pet') == entry[2], 'icon of ' .. slot)
        end
        assert(select('#', GetSpellBookItemInfo(11, 'pet')) == 0)
        ToggleSpellBook(BOOKTYPE_PET)
        assert(shownText(petButton(4), 'SpellName') == PET_ACTION_ATTACK)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[cfg(feature = "client-mists")]
#[test]
fn a_mode_in_the_book_uses_its_slot_on_the_pet_bar() {
    let env = pet_env();
    env.state().borrow_mut().pet_actions[9] = PetActionSlot {
        has_action: true,
        name: Some("PET_MODE_PASSIVE".into()),
        is_token: true,
        ..PetActionSlot::default()
    };
    env.exec(
        r#"
        assert(C_ActionBar.GetPetActionPetBarIndices(0x06000000)[1] == 10)
        CastSpell(10, 'pet')
        "#,
    )
    .unwrap();
    assert!(env.state().borrow().pet_actions[9].is_active);
}

/// `Mists/SpellBookFrame.lua` highlights a button from these queries. The Mists
/// `SpellBookFrame.xml` has no `SpellHighlightTexture`, so no texture can show it.
#[cfg(feature = "client-mists")]
#[test]
fn only_a_pet_spell_on_no_bar_gets_the_highlight_inputs() {
    let env = pet_env();
    env.exec(
        r#"
        local function onBar(slot)
            local slotType, action = GetSpellBookItemInfo(slot, BOOKTYPE_PET)
            assert(slotType == 'PETACTION')
            return C_ActionBar.HasPetActionButtons(action)
                or C_ActionBar.HasPetActionPetBarIndices(action)
        end
        assert(onBar(1), 'Growl is on the pet bar')
        assert(not onBar(2), 'Bite is on no bar')
        assert(not IsPassiveSpell(2, BOOKTYPE_PET) and IsPassiveSpell(3, BOOKTYPE_PET))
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
        assert(HasPetSpells() == nil)
        ToggleSpellBook(BOOKTYPE_PET)
        assert(not SpellBookFrame:IsShown())
        assert(not pcall(A_Admin.SetPetSpells, PET_ROWS), 'no pet to teach')
        "#,
    )
    .unwrap();
}

/// `ActionButton.lua:85` and `SpellBookFrame.lua:425` of Mists read these queries.
#[test]
fn the_action_bar_queries_find_a_player_spell() {
    let env = pet_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.clear();
        sim.shapeshift_forms = vec![ShapeshiftForm {
            name: "Stance".into(),
            texture: "icon".into(),
            spell_id: 2457,
            is_active: false,
            is_castable: true,
        }];
    }
    env.exec(
        r#"
        A_Admin.SetActionSlot(14, 635)
        A_Admin.SetActionSlot(3, 635)
        local slots = C_ActionBar.FindSpellActionButtons(635)
        assert(#slots == 2 and slots[1] == 3 and slots[2] == 14)
        assert(C_ActionBar.HasSpellActionButtons(635) == true)
        assert(C_ActionBar.IsOnBarOrSpecialBar(635) == true)
        assert(#C_ActionBar.FindSpellActionButtons(133) == 0)
        assert(C_ActionBar.HasSpellActionButtons(133) == false)
        assert(C_ActionBar.IsOnBarOrSpecialBar(133) == false)
        for _, special in ipairs({ 2457, 2649 }) do
            assert(C_ActionBar.IsOnBarOrSpecialBar(special) == true, 'stance and pet bar')
            assert(C_ActionBar.HasSpellActionButtons(special) == false, 'no action slot')
        end
        UpdateOnBarHighlightMarksBySpell(635)
        assert(GetOnBarHighlightMark(14) and not GetOnBarHighlightMark(15))
        "#,
    )
    .unwrap();
}

/// `ActionButton.lua:1320` and the right-click at line 1374.
#[test]
fn a_pet_spell_in_an_action_slot_has_the_autocast_of_the_pet_bar() {
    let env = pet_env();
    env.state().borrow_mut().pet_actions[0].auto_cast_allowed = true;
    env.exec(
        r#"
        A_Admin.SetActionSlot(3, 2649)
        A_Admin.SetActionSlot(4, 17253)
        A_Admin.SetActionSlot(5, 635)
        updates = 0
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('PET_BAR_UPDATE')
        watcher:SetScript('OnEvent', function() updates = updates + 1 end)
        assert(C_ActionBar.IsAutoCastPetAction(3) == true)
        assert(C_ActionBar.IsEnabledAutoCastPetAction(3) == false)
        C_ActionBar.ToggleAutoCastPetAction(3)
        assert(C_ActionBar.IsEnabledAutoCastPetAction(3) == true and updates == 1)
        for _, slot in ipairs({ 4, 5, 6 }) do
            assert(C_ActionBar.IsAutoCastPetAction(slot) == false, 'slot ' .. slot)
            C_ActionBar.ToggleAutoCastPetAction(slot)
        end
        assert(updates == 1, 'the other slots change nothing')
        "#,
    )
    .unwrap();
    assert!(env.state().borrow().pet_actions[0].auto_cast_enabled);
}

/// The spellbook button calls `GetSpellCooldown(slot, bookType)`.
#[test]
fn the_cooldown_of_a_book_slot_is_the_one_of_its_spell() {
    let env = classic_env();
    let (slot, spell_id): (i32, i32) = env
        .eval(
            r#"
            for slot = 1, 200 do
                local kind, id = GetSpellBookItemInfo(slot, BOOKTYPE_SPELL)
                if kind == 'SPELL' and id > 200 then return slot, id end
            end
            "#,
        )
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let start = sim.clock_elapsed().as_secs_f64();
        sim.spell_cooldowns.clear();
        for (id, duration) in [(spell_id, 30.0), (slot, 60.0)] {
            sim.spell_cooldowns
                .insert(id as u32, SpellCooldownState { start, duration });
        }
    }
    let durations: (f64, f64, f64) = env
        .eval(&format!(
            "return (select(2, GetSpellCooldown({slot}, BOOKTYPE_SPELL))), \
             (select(2, GetSpellCooldown({spell_id}))), \
             (select(2, GetSpellCooldown(100000, BOOKTYPE_SPELL)))"
        ))
        .unwrap();
    assert_eq!(durations, (30.0, 30.0, 0.0));
}

#[test]
fn the_book_changes_when_the_pet_goes_away() {
    let env = pet_env();
    event_log::install(&env);
    env.exec("PetAbandon()").unwrap();
    let events = event_log::take(&env);
    let position = |name: &str| events.iter().position(|event| event.starts_with(name));
    assert!(position("UNIT_PET").is_some());
    assert!(position("SPELLS_CHANGED") > position("PET_BAR_UPDATE"));
    assert!(env.eval::<bool>("return HasPetSpells() == nil").unwrap());
}

#[test]
fn a_pet_with_spells_has_a_book_without_an_action_on_the_bar() {
    let env = pet_env();
    env.state()
        .borrow_mut()
        .pet_actions
        .fill(Default::default());
    env.exec(
        r#"
        assert(not PetHasActionBar() and PetHasSpellbook() == true)
        ToggleSpellBook(BOOKTYPE_PET)
        assert(SpellBookFrame:IsShown() and PET_TAB:IsShown())
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Only the pet book of Mists has the commands.
#[test]
fn a_pet_without_spells_has_a_book_only_for_its_commands() {
    let env = classic_env();
    env.exec("assert(PetHasSpellbook() == false)").unwrap();
    env.exec(
        "A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})",
    )
    .unwrap();
    let (has_bar, has_book): (bool, bool) = env
        .eval("return PetHasActionBar(), PetHasSpellbook()")
        .unwrap();
    assert!(has_bar);
    assert_eq!(has_book, cfg!(feature = "client-mists"));
}
