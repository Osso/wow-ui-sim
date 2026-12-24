//! Original pet action button reads the supplied assist reaction cache.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{PetActionSlot, PetSpell},
};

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
    for (index, token) in [
        "PET_MODE_AGGRESSIVE",
        "PET_MODE_DEFENSIVE",
        "PET_MODE_PASSIVE",
        "PET_MODE_ASSIST",
        "PET_ACTION_ATTACK",
        "PET_ACTION_FOLLOW",
        "PET_ACTION_WAIT",
        "PET_MODE_DEFENSIVEASSIST",
    ]
    .iter()
    .enumerate()
    {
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

fn supply_pet_spell(env: &WowLuaEnv, spell_id: u32, name: &str) {
    env.state().borrow_mut().pet.spells = vec![PetSpell {
        spell_id,
        name: name.into(),
        ..PetSpell::default()
    }];
}

fn assert_mode_command(env: &WowLuaEnv, key: &str, index: usize) {
    set_pet_slots(env);
    env.exec(SLASH_HELPERS).unwrap();
    let command = format!("Lane72PetCommand('{key}', '');");
    env.exec(&command).unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))"))
        .unwrap();
    summon_combat_pet(env);
    env.state().borrow_mut().pet.reaction = 3;
    env.exec("assert(Lane72PetActive(4))").unwrap();
    env.exec(&format!("lane72Updates = 0; local f = CreateFrame('Frame'); f:RegisterEvent('PET_BAR_UPDATE'); f:SetScript('OnEvent', function() if Lane72PetActive({index}) then lane72Updates = lane72Updates + 1 end end)")).unwrap();
    env.exec(&command).unwrap();
    env.exec(&command).unwrap();
    env.exec("assert(lane72Updates == 2)").unwrap();
    env.exec(&format!(
        "assert(Lane72PetActive({index}) and not Lane72PetActive(4))"
    ))
    .unwrap();
    env.exec("Lane72PetCommand('PET_ASSIST'); assert(Lane72PetActive(4))")
        .unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_aggressive_command(env: &WowLuaEnv) {
    assert_legacy_noop(env, "PET_AGGRESSIVE", "PetAggressiveMode");
}
}
#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_defensive_command(env: &WowLuaEnv) {
    assert_legacy_noop(env, "PET_DEFENSIVE", "PetDefensiveMode");
}
}
#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_passive_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_PASSIVE", 3);
}
}
#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_defensive_assist_command(env: &WowLuaEnv) {
    assert_mode_command(env, "PET_DEFENSIVEASSIST", 8);
}
}

#[cfg(feature = "client-retail")]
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

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_pet_attack_resets_cursor_70688(env: &WowLuaEnv) {
    summon_combat_pet(env);
    env.exec(SLASH_HELPERS).unwrap();
    env.exec("A_Admin.SetTarget('Alpha', 63, 1, true); SetCursor('INSPECT_CURSOR')").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.cursor_storage.presentation_refresh = true;
        sim.cursor_storage.presentation_notifications = true;
    }
    env.exec("cursorCount = 0; local f = CreateFrame('Frame'); f:RegisterEvent('CURSOR_CHANGED'); f:SetScript('OnEvent', function() cursorCount = cursorCount + 1 end)").unwrap();
    env.exec("Lane72PetCommand('PET_ATTACK', '[@target]'); assert(cursorCount == 1)").unwrap();
    let previous = env.state().borrow().pet.order.clone();
    env.exec("SetCursor('INSPECT_CURSOR'); cursorCount = 0; assert(select('#', PetAttack('missing')) == 0); assert(cursorCount == 1)").unwrap();
    assert_eq!(env.state().borrow().pet.order, previous);
}
}

fn assert_legacy_noop(env: &WowLuaEnv, key: &str, global: &str) {
    set_pet_slots(env);
    env.exec(SLASH_HELPERS).unwrap();
    let command = format!("Lane72PetCommand('{key}'); assert(select('#', {global}()) == 0)");
    env.exec(&command).unwrap();
    summon_combat_pet(env);
    env.state().borrow_mut().pet.reaction = 3;
    env.exec(r#"lane72UpdateCount = 0; local frame = CreateFrame('Frame'); frame:RegisterEvent('PET_BAR_UPDATE'); frame:SetScript('OnEvent', function() lane72UpdateCount = lane72UpdateCount + 1 end)"#).unwrap();
    env.exec(&command).unwrap();
    env.exec("assert(Lane72PetActive(4) and lane72UpdateCount == 0)")
        .unwrap();
    assert_eq!(env.state().borrow().pet.reaction, 3);
}

fn assert_order_command(env: &WowLuaEnv, key: &str, index: usize) {
    set_pet_slots(env);
    env.exec(SLASH_HELPERS).unwrap();
    let command = format!("Lane72PetCommand('{key}');");
    env.exec(&command).unwrap();
    env.exec(&format!("assert(not Lane72PetActive({index}))"))
        .unwrap();
    summon_combat_pet(env);
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.order = Some(wow_ui_sim::lua_api::state::PetOrder::Attack(
            "Creature-0-0-0-0-17-1".into(),
        ));
        sim.pet.move_to_pending = true;
    }
    env.exec("assert(Lane72PetActive(5))").unwrap();
    env.exec(&command).unwrap();
    env.exec(&format!(
        "assert(Lane72PetActive({index}) and not Lane72PetActive(5))"
    ))
    .unwrap();
    assert!(!env.state().borrow().pet.move_to_pending);
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_follow_command(env: &WowLuaEnv) {
    assert_order_command(env, "PET_FOLLOW", 6);
}
}
#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_wait_command(env: &WowLuaEnv) {
    assert_order_command(env, "PET_STAY", 7);
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_popup_capabilities(env: &WowLuaEnv) {
    env.exec("assert(not PetCanBeAbandoned() and PetCanBeDismissed() and not PetHasSpellbook())").unwrap();
    set_pet_slots(env);
    summon_combat_pet(env);
    env.state().borrow_mut().pet.dismissal_restricted = true;
    env.exec("assert(not UnitPopupPetAbandonButtonMixin:CanShow({})); assert(not UnitPopupPetDismissButtonMixin:CanShow({}))").unwrap();
    env.state().borrow_mut().pet.can_abandon = true;
    env.exec("assert(UnitPopupPetAbandonButtonMixin:CanShow({}))").unwrap();
    env.state().borrow_mut().pet.can_abandon = false;
    env.state().borrow_mut().pet.dismissal_restricted = false;
    env.exec("assert(not UnitPopupPetAbandonButtonMixin:CanShow({})); assert(UnitPopupPetDismissButtonMixin:CanShow({}))").unwrap();
}
}

const DISMISS_LISTENER: &str = r#"
    lane72DismissCount = 0
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('PET_DISMISS_START')
    frame:SetScript('OnEvent', function(_, _, duration)
        assert(duration == 10000)
        lane72DismissCount = lane72DismissCount + 1
    end)
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_dismiss_command_obeys_capability(env: &WowLuaEnv) {
    env.exec(SLASH_HELPERS).unwrap();
    env.exec(DISMISS_LISTENER).unwrap();
    env.exec("Lane72PetCommand('PET_DISMISS'); assert(lane72DismissCount == 0)").unwrap();
    summon_combat_pet(env);
    env.state().borrow_mut().pet.dismissal_restricted = true;
    env.exec("Lane72PetCommand('PET_DISMISS'); assert(lane72DismissCount == 0)").unwrap();
    assert!(!env.state().borrow().pet.dismiss_requested);
    env.state().borrow_mut().pet.dismissal_restricted = false;
    env.exec("Lane72PetCommand('PET_DISMISS'); assert(lane72DismissCount == 1)").unwrap();
    assert!(env.state().borrow().pet.dismiss_requested);
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_spellbook_category_observes_availability(env: &WowLuaEnv) {
    summon_combat_pet(env);
    supply_pet_spell(env, 16827, "Claw");
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_PlayerSpells')); assert(not SpellBookPetCategoryMixin:IsAvailable())").unwrap();
    set_pet_slots(env);
    env.exec("assert(SpellBookPetCategoryMixin:IsAvailable() and PetHasActionBar())").unwrap();
    env.state().borrow_mut().pet.spells.clear();
    env.exec("assert(not SpellBookPetCategoryMixin:IsAvailable() and PetHasSpellbook())").unwrap();
    // R88h191, Retail 70688: stale action slots alone cannot identify a pet.
    env.state().borrow_mut().pet.icon = None;
    supply_pet_spell(env, 16827, "Claw");
    env.exec("assert(not SpellBookPetCategoryMixin:IsAvailable() and not PetHasActionBar() and not PetHasSpellbook())").unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_pet_move_to_arms_selection(env: &WowLuaEnv) {
    env.exec(SLASH_HELPERS).unwrap();
    env.exec("Lane72PetCommand('PET_MOVE_TO')").unwrap();
    assert!(!env.state().borrow().pet.move_to_pending);
    summon_combat_pet(env);
    env.exec("Lane72PetCommand('PET_MOVE_TO')").unwrap();
    assert!(env.state().borrow().pet.move_to_pending);
    env.exec("Lane72PetCommand('PET_FOLLOW')").unwrap();
    assert!(!env.state().borrow().pet.move_to_pending);
}
}

// The spellbook status "is the ability on a bar?" follows the pet bar and the player bars.
#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_action_bar_status_finds_a_pet_ability(env: &WowLuaEnv) {
    const GROWL: u32 = 2649;
    summon_combat_pet(env);
    supply_pet_spell(env, GROWL, "Growl");
    env.state().borrow_mut().pet_actions.fill(PetActionSlot::default());
    env.exec(r#"
        assert(select('#', C_ActionBar.FindPetActionButtons(0x01000A59)) == 0)
        assert(select('#', C_ActionBar.GetPetActionPetBarIndices(0x01000A59)) == 0)
        assert(not C_ActionBar.HasPetActionButtons(0x01000A59))
        assert(not C_ActionBar.HasPetActionPetBarIndices(0x01000A59))
        assert(ActionButtonUtil.GetActionBarsForPetAction(0x01000A59) == nil)
        assert(ActionButtonUtil.GetActionBarStatusForPetAction(0x01000A59)
            == ActionButtonUtil.ActionBarActionStatus.MissingFromAllBars)
    "#).unwrap();
    env.state().borrow_mut().pet_actions[3] = PetActionSlot {
        has_action: true,
        spell_id: Some(GROWL),
        ..PetActionSlot::default()
    };
    env.exec(r#"
        local slots = C_ActionBar.GetPetActionPetBarIndices(0x01000A59)
        assert(#slots == 1 and slots[1] == 4 and C_ActionBar.HasPetActionPetBarIndices(0x01000A59))
        local bars = ActionButtonUtil.GetActionBarsForPetAction(0x01000A59)
        assert(bars.pet and next(bars, next(bars)) == nil, 'only the pet bar')
        A_Admin.SetActionSlot(1, 2649)
        slots = C_ActionBar.FindPetActionButtons(0x01000A59)
        assert(#slots == 1 and slots[1] == 1 and C_ActionBar.HasPetActionButtons(0x01000A59))
        bars = ActionButtonUtil.GetActionBarsForPetAction(0x01000A59)
        assert(bars.pet and next(bars, next(bars)) ~= nil, 'the pet bar and a player bar')
    "#).unwrap();
}
}
