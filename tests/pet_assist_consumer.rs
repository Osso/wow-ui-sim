//! Original pet action button reads the supplied assist reaction cache.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::{WowLuaEnv, state::PetActionSlot};

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn pet_assist_updates_original_action_button(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.icon = Some("Interface/Icons/INV_Misc_QuestionMark".into());
        sim.pet_actions[0] = PetActionSlot {
            has_action: true,
            is_token: true,
            name: Some("PET_MODE_ASSIST".into()),
            ..PetActionSlot::default()
        };
    }
    env.exec(r#"
        local button = { index = 1 }
        assert(PetActionButtonMixin.GetActionButtonInfo(button).isActive == false)
        local events = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('PET_BAR_UPDATE')
        listener:SetScript('OnEvent', function()
            events = events + 1
            assert(PetActionButtonMixin.GetActionButtonInfo(button).isActive == true)
        end)
        local callback
        for i = 1, 20 do
            local key, value = debug.getupvalue(SlashCommandUtil.CheckAddSecureSlashCommand, i)
            if not key then break end
            if key == 'addonTbl' then callback = value.SecureCmdList[SLASH_COMMAND.PET_ASSIST] end
        end
        assert(callback, 'runtime-selected Blizzard pet assist command missing')
        assert(select('#', callback('pet')) == 0)
        assert(events == 1)
        assert(PetActionButtonMixin.GetActionButtonInfo(button).isActive == true)
    "#).unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.control_mask = 4;
    }
    env.exec("assert(PetActionButtonMixin.GetActionButtonInfo({index=1}).isActive == false)").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.control_mask = 0;
        sim.pet.reaction = 1;
        sim.pet.icon = None;
    }
    env.exec("assert(select('#', C_PetInfo.PetAssistMode()) == 0)").unwrap();
    assert_eq!(env.state().borrow().pet.reaction, 1);
}
}


// Every command goes through the runtime-selected, unmodified Blizzard handler.
const SLASH_HELPERS: &str = r#"
    function Lane72PetCommand(key, msg)
        for i = 1, 20 do
            local name, value = debug.getupvalue(SlashCommandUtil.CheckAddSecureSlashCommand, i)
            if not name then break end
            if name == 'addonTbl' then
                local callback = assert(value.SecureCmdList[SLASH_COMMAND[key]], key)
                callback(msg or '')
                return
            end
        end
        error('missing original secure slash command: ' .. key)
    end
    function Lane72PetActive(index)
        return PetActionButtonMixin.GetActionButtonInfo({index=index}).isActive
    end
"#;

fn set_pet_slots(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    for (index, token) in ["PET_MODE_AGGRESSIVE", "PET_MODE_DEFENSIVE", "PET_MODE_PASSIVE", "PET_MODE_ASSIST", "PET_ACTION_ATTACK", "PET_ACTION_FOLLOW", "PET_ACTION_WAIT", "PET_MODE_DEFENSIVEASSIST"].iter().enumerate() {
        sim.pet_actions[index] = PetActionSlot {
            has_action: true,
            is_token: true,
            is_attack: index == 4,
            name: Some((*token).into()),
            ..PetActionSlot::default()
        };
    }
}

fn summon_combat_pet(env: &WowLuaEnv) {
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
}

fn assert_mode_command(env: &WowLuaEnv, key: &str, index: usize) {
    set_pet_slots(env);
    env.exec(SLASH_HELPERS).unwrap();
    let command = format!("Lane72PetCommand('{key}', '');");
    env.exec(&command).unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))")).unwrap();
    summon_combat_pet(env);
    env.state().borrow_mut().pet.reaction = 3;
    env.exec("assert(Lane72PetActive(4))").unwrap();
    env.exec(&command).unwrap();
    env.exec(&format!("assert(Lane72PetActive({index}) and not Lane72PetActive(4))")).unwrap();
    env.exec("Lane72PetCommand('PET_ASSIST'); assert(Lane72PetActive(4))").unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))")).unwrap();
}

prefork_full_ui_case! {
fn retail_original_pet_aggressive_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_AGGRESSIVE", 1);
}
}
prefork_full_ui_case! {
fn retail_original_pet_defensive_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_DEFENSIVE", 2);
}
}
prefork_full_ui_case! {
fn retail_original_pet_passive_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_PASSIVE", 3);
}
}
prefork_full_ui_case! {
fn retail_original_pet_defensive_assist_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_DEFENSIVEASSIST", 8);
}
}

prefork_full_ui_case! {
fn retail_original_pet_attack_command_resolves_distinct_targets(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::PetOrder;
    set_pet_slots(env);
    summon_combat_pet(env);
    env.exec(SLASH_HELPERS).unwrap();
    env.exec("A_Admin.SetTarget('Alpha', 63, 1, true); A_Admin.SetFocus('Beta', 63, 1, true)").unwrap();
    for (unit, expected) in [("target", "Alpha"), ("focus", "Beta")] {
        env.exec(&format!("Lane72PetCommand('PET_ATTACK', '[@{unit}]'); assert(Lane72PetActive(5))")).unwrap();
        let sim = env.state().borrow();
        let selection = if unit == "target" { &sim.current_target } else { &sim.current_focus };
        let target = selection.as_ref().unwrap();
        assert_eq!(target.name, expected);
        assert_eq!(sim.pet.order, Some(PetOrder::Attack(target.guid.clone())));
    }
}
}

fn assert_order_command(env: &WowLuaEnv, key: &str, index: usize) {
    set_pet_slots(env);
    env.exec(SLASH_HELPERS).unwrap();
    let command = format!("Lane72PetCommand('{key}');");
    env.exec(&command).unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))")).unwrap();
    summon_combat_pet(env);
    env.exec("A_Admin.SetTarget('Enemy', 63, 1, true); Lane72PetCommand('PET_ATTACK', '[@target]'); assert(Lane72PetActive(5))").unwrap();
    env.exec(&command).unwrap();
    env.exec(&format!("assert(Lane72PetActive({index}) and not Lane72PetActive(5))")).unwrap();
}

prefork_full_ui_case! {
fn retail_original_pet_follow_command(env: &WowLuaEnv) {
    assert_order_command(env, "PET_FOLLOW", 6);
}
}
prefork_full_ui_case! {
fn retail_original_pet_wait_command(env: &WowLuaEnv) {
    assert_order_command(env, "PET_STAY", 7);
}
}

prefork_full_ui_case! {
fn retail_original_pet_popup_capabilities(env: &WowLuaEnv) {
    set_pet_slots(env);
    summon_combat_pet(env);
    env.exec("assert(not UnitPopupPetAbandonButtonMixin:CanShow({})); assert(not UnitPopupPetDismissButtonMixin:CanShow({}))").unwrap();
    env.state().borrow_mut().pet.can_abandon = true;
    env.exec("assert(UnitPopupPetAbandonButtonMixin:CanShow({}))").unwrap();
    env.state().borrow_mut().pet.can_abandon = false;
    env.state().borrow_mut().pet.can_dismiss = true;
    env.exec("assert(not UnitPopupPetAbandonButtonMixin:CanShow({})); assert(UnitPopupPetDismissButtonMixin:CanShow({}))").unwrap();
    env.state().borrow_mut().pet.can_dismiss = false;
    env.exec("assert(not UnitPopupPetDismissButtonMixin:CanShow({}))").unwrap();
}
}

prefork_full_ui_case! {
fn retail_original_pet_dismiss_command_obeys_capability(env: &WowLuaEnv) {
    set_pet_slots(env);
    summon_combat_pet(env);
    env.exec(SLASH_HELPERS).unwrap();
    env.state().borrow_mut().pet_spells.insert(16827);
    env.exec("Lane72PetCommand('PET_DISMISS'); assert(UnitExists('pet') and PetHasActionBar())").unwrap();
    env.state().borrow_mut().pet.can_dismiss = true;
    env.exec("Lane72PetCommand('PET_DISMISS'); assert(not UnitExists('pet') and not PetHasActionBar() and not C_SpellBook.HasPetSpells())").unwrap();
}
}

prefork_full_ui_case! {
fn retail_original_pet_spellbook_category_observes_availability(env: &WowLuaEnv) {
    summon_combat_pet(env);
    env.state().borrow_mut().pet_spells.insert(16827);
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_PlayerSpells')); assert(not SpellBookPetCategoryMixin:IsAvailable())").unwrap();
    env.state().borrow_mut().pet.has_spellbook = true;
    env.exec("assert(SpellBookPetCategoryMixin:IsAvailable())").unwrap();
    env.state().borrow_mut().pet.has_spellbook = false;
    env.exec("assert(not SpellBookPetCategoryMixin:IsAvailable())").unwrap();
}
}
