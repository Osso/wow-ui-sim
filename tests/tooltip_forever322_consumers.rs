//! Forever tooltip consumers: spellbook pet bank and party aura-instance hovers.
//!
//! The spellbook hover passes its spell bank to `SetSpellBookItem`
//! (`Blizzard_SpellBookItem.lua:489`); the party-frame hover passes its
//! unit token and aura instance ID to `SetUnitBuffByAuraInstanceID`
//! (`PartyMemberFrame.lua:202`). Each case uses two distinct supplied
//! inputs so a constant producer fails.

#![cfg(all(
    feature = "optional-tests",
    any(feature = "client-wowforever", feature = "client-retail")
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{AuraIcon, AuraInfo};

fn full_env() -> WowLuaEnv {
    tooltip_full_env_helpers::load_full_env_without_post_load()
}

fn require_source(env: &WowLuaEnv, call: &str, suffix: &str) {
    env.exec(&format!(
        "local source = debug.getinfo({call}, 'S').source:gsub('\\\\', '/'); \
         assert(source:find('{suffix}', 1, true), 'consumer must come from {suffix}: ' .. source)"
    ))
    .unwrap();
}

fn hover_lines(env: &WowLuaEnv, call: &str) -> Vec<Option<String>> {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines(); {call}"
    ))
    .unwrap();
    env.eval(
        "local data = GameTooltip:GetPrimaryTooltipData(); \
         if not data then return {} end; \
         local texts = {}; \
         for i, line in ipairs(data.lines or {}) do texts[i] = line.leftText end; \
         return texts",
    )
    .unwrap()
}

#[test]
fn forever_spellbook_pet_bank_publish_no_player_spell() {
    let env = full_env();
    require_source(
        &env,
        "SpellBookItemMixin.ShowSpellBookTooltip",
        "Blizzard_SpellBookItem.lua",
    );
    require_source(&env, "GameTooltip.SetSpellBookItem", "TooltipDataHandler.lua");
    let player = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        !player.is_empty(),
        "player bank slot 1 must publish its spell tooltip"
    );
    let pet = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet,
        Vec::<Option<String>>::new(),
        "pet bank must not publish the player spell from slot 1"
    );
    let pet_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet_two,
        Vec::<Option<String>>::new(),
        "pet bank slot 2 must not publish the player spell from slot 2"
    );
    let player_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        player_two != player,
        "distinct player slots must publish distinct spells"
    );
}

fn party_aura(instance_id: i32, name: &str, helpful: bool) -> AuraInfo {
    AuraInfo {
        name: name.into(),
        spell_id: 19750,
        icon: AuraIcon::FileId(135987),
        duration: 30.0,
        expiration_time: 30.0,
        applications: 1,
        source_unit: "player".into(),
        is_helpful: helpful,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: false,
        dispel_type: None,
        aura_instance_id: instance_id,
    }
}

fn seed_party_member(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1, 'Audit Brakka', 1, 42)")
        .unwrap();
    let template = env.state().borrow().player.buffs[0].clone();
    let mut sim = env.state().borrow_mut();
    sim.party_group_active = true;
    let mut buff = template.clone();
    buff.name = "Party Supplied Buff".into();
    buff.aura_instance_id = 93301;
    buff.is_helpful = true;
    sim.party_members[0].buffs = vec![buff];
    let mut debuff = template;
    debuff.name = "Party Supplied Debuff".into();
    debuff.aura_instance_id = 93302;
    debuff.is_helpful = false;
    sim.party_members[0].debuffs = vec![debuff];
}

#[test]
fn forever_party_aura_instance_hovers_publish_member_auras() {
    let env = full_env();
    seed_party_member(&env);
    env.exec("assert(UnitExists('party1'), 'fixture party member must exist')")
        .unwrap();
    let buff = hover_lines(
        &env,
        "GameTooltip:SetUnitBuffByAuraInstanceID('party1', 93301, 'HELPFUL')",
    );
    assert_eq!(
        buff.first().cloned().flatten().as_deref(),
        Some("Party Supplied Buff"),
        "party buff instance hover must publish the member buff"
    );
    let debuff = hover_lines(
        &env,
        "GameTooltip:SetUnitDebuffByAuraInstanceID('party1', 93302, 'HARMFUL')",
    );
    assert_eq!(
        debuff.first().cloned().flatten().as_deref(),
        Some("Party Supplied Debuff"),
        "party debuff instance hover must publish the member debuff"
    );
    let wrong_polarity = hover_lines(
        &env,
        "GameTooltip:SetUnitBuffByAuraInstanceID('party1', 93302, 'HELPFUL')",
    );
    assert!(
        wrong_polarity.is_empty(),
        "a debuff instance must not publish through the buff getter"
    );
    let player_buff = hover_lines(
        &env,
        "GameTooltip:SetUnitBuffByAuraInstanceID('player', 93301, 'HELPFUL')",
    );
    assert!(
        player_buff.is_empty(),
        "a party instance must not publish through the player getter"
    );
}
