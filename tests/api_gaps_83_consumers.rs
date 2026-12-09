#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::item_spell::item_equip::{
    EquipConfirmation, EquipSource, OwnedItemEquipInputs, PendingEquip,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, QuestRewardCurrency, SpellFlyoutInfo, SpellFlyoutSlot};

fn seed_equip_item(env: &WowLuaEnv, slot: i32, id: u32) {
    env.state().borrow_mut().bag_items.insert(
        (0, slot),
        BagItem {
            item_id: id,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
            owned_identity: Some(u64::from(id)),
        },
    );
}

fn seed_pending_equip(env: &WowLuaEnv, slot: i32, id: u32) {
    seed_equip_item(env, slot, id);
    env.state()
        .borrow_mut()
        .item_equip
        .confirmations
        .push(PendingEquip {
            identity: u64::from(id),
            item_id: id,
            source: EquipSource::Bag(0, slot),
            destination: Some(16),
            confirmation: EquipConfirmation::Bind,
        });
}

prefork_full_ui_case! {
fn equip_accept_locks_the_item_selected_by_the_confirmation(env: &WowLuaEnv) {
    seed_pending_equip(env, 7, 25);
    seed_pending_equip(env, 8, 36);
    for (token, slot, id) in [(1, 8, 36), (0, 7, 25)] {
        env.exec(&format!("StaticPopupDialogs.EQUIP_BIND.OnAccept(nil, {{slot={token}}})")).unwrap();
        let sim = env.state().borrow();
        let request = sim.item_equip.requests.last().expect("one equip request");
        assert_eq!((request.source, request.item_id), (EquipSource::Bag(0, slot), id));
        assert!(sim.item_equip.is_locked(Some(u64::from(id))));
    }
    assert_eq!(env.state().borrow().item_equip.requests.len(), 2);
}
}

prefork_full_ui_case! {
fn equip_cancel_clears_only_a_matching_held_item(env: &WowLuaEnv) {
    seed_pending_equip(env, 7, 25);
    seed_pending_equip(env, 8, 36);
    for (token, slot) in [(1, 8), (0, 7)] {
        env.exec(&format!(r#"
            C_Container.PickupContainerItem(0, {slot})
            assert(CursorHasItem())
            StaticPopupDialogs.EQUIP_BIND.OnCancel(nil, {{slot={token}}})
            assert(not CursorHasItem())
            assert(not C_Container.GetContainerItemInfo(0, {slot}).isLocked)
        "#)).unwrap();
    }
    assert!(env.state().borrow().item_equip.requests.is_empty());
}
}

fn seed_conversion(env: &WowLuaEnv, slot: i32, id: u32) {
    seed_equip_item(env, slot, id);
    env.state().borrow_mut().item_equip.inputs.insert(
        u64::from(id),
        OwnedItemEquipInputs {
            account_conversion: true,
            confirmation_eligible: Some(false),
            ..Default::default()
        },
    );
    env.exec(&format!(
        "C_Item.EquipItemByName({id}); assert(C_Container.GetContainerItemInfo(0,{slot}).isLocked)"
    ))
    .unwrap();
}

prefork_full_ui_case! {
fn bind_conversion_accepts_the_locked_owned_item(env: &WowLuaEnv) {
    for (slot, id) in [(7, 25), (8, 36)] {
        seed_conversion(env, slot, id);
        env.exec("StaticPopupDialogs.CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM.OnAccept()").unwrap();
        let sim = env.state().borrow();
        assert!(sim.item_equip.pending_confirmation.is_none());
        assert_eq!(sim.item_equip.requests.last().unwrap().item_id, id);
        assert!(sim.item_equip.is_locked(Some(u64::from(id))));
    }
    assert_eq!(env.state().borrow().item_equip.requests.len(), 2);
}
}

prefork_full_ui_case! {
fn bind_conversion_cancel_unlocks_each_selected_item(env: &WowLuaEnv) {
    for (slot, id) in [(7, 25), (8, 36)] {
        seed_conversion(env, slot, id);
        env.exec(&format!(r#"
            StaticPopupDialogs.CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM.OnCancel()
            assert(not C_Container.GetContainerItemInfo(0, {slot}).isLocked)
            assert(not CursorHasItem())
        "#)).unwrap();
    }
    assert!(env.state().borrow().item_equip.requests.is_empty());
}
}

const ARMOR_POPUP: &str = r#"
    local dialog = CreateFrame('Frame')
    local label = dialog:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
    label:SetText(EQUIP_NO_DROP)
    dialog.SetText = function(_, text) label:SetText(text) end
    StaticPopupDialogs.EQUIP_BIND.OnShow(dialog, {
        itemLocation = ItemLocation:CreateFromBagAndSlot(0, 9),
    })
    return label:GetText()
"#;

prefork_full_ui_case! {
fn equip_popup_warns_only_when_armor_is_not_preferred(env: &WowLuaEnv) {
    seed_equip_item(env, 9, 1171);
    let warning: String = env.eval("return NOT_BEST_ARMOR_TYPE_WARNING").unwrap();
    for (class, warns) in [(8, false), (1, true)] {
        env.state().borrow_mut().player.class_index = class;
        let label: String = env.eval(ARMOR_POPUP).unwrap();
        assert_eq!(label.contains(&warning), warns, "{label}");
    }
}
}

prefork_full_ui_case! {
fn interact_binding_routes_multiple_eligible_targets(env: &WowLuaEnv) {
    for name in ["Hana", "Nell"] {
        env.exec(&format!("A_Admin.SetTarget('{name}', 60, 1, false)")).unwrap();
        let guid = {
            let mut sim = env.state().borrow_mut();
            let target = sim.current_target.as_mut().unwrap();
            target.interaction.interactable = true;
            target.interaction.in_range = true;
            target.guid.clone()
        };
        env.exec("RunBinding('INTERACTTARGET', 'down')").unwrap();
        assert_eq!(env.state().borrow().last_interacted_guid.as_deref(), Some(guid.as_str()));
    }
}
}

prefork_full_ui_case! {
fn action_bar_tutorial_finds_only_a_matching_flyout_spell(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.action_flyout_ids.insert(1, 73);
    let slot = SpellFlyoutSlot { spell_id: 556, override_spell_id: 556, is_known: true, ..Default::default() };
    sim.spell_flyouts.insert(73, SpellFlyoutInfo { slots: vec![slot], ..Default::default() });
    drop(sim);
    env.exec("assert(TutorialHelper:GetActionButtonBySpellID(556) == ActionButton1); assert(TutorialHelper:GetActionButtonBySpellID(230987) == nil)").unwrap();
}
}

prefork_full_ui_case! {
fn channel_invite_cancel_declines_the_selected_channel(env: &WowLuaEnv) {
    let state = env.state();
    let names = ["Paths", "Portals"];
    state.borrow_mut().pending_chat_channel_invites.extend(names.map(str::to_owned));
    for channel in names {
        env.exec(&format!("StaticPopupDialogs.CHAT_CHANNEL_INVITE.OnCancel(nil, '{channel}')")).unwrap();
        assert!(!state.borrow().pending_chat_channel_invites.contains(channel));
    }
    assert!(state.borrow().pending_chat_channel_invites.is_empty());
}
}

const GRAPHICS_KEYS: &[&str] = &[
    "graphicsShadowQuality",
    "graphicsLiquidDetail",
    "graphicsParticleDensity",
    "graphicsSSAO",
    "graphicsDepthEffects",
    "graphicsComputeEffects",
    "graphicsOutlineMode",
    "graphicsTextureResolution",
    "graphicsSpellDensity",
    "graphicsProjectedTextures",
    "graphicsViewDistance",
    "graphicsEnvironmentDetail",
    "graphicsGroundClutter",
];

prefork_full_ui_case! {
fn graphics_slider_applies_two_presets_to_its_shadow_option(env: &WowLuaEnv) {
    let state = env.state();
    for (quality, shadow) in [(3, 1), (5, 2)] {
        let mut sim = state.borrow_mut();
        for &key in GRAPHICS_KEYS {
            let value = if key == "graphicsShadowQuality" { shadow } else { 1 };
            sim.video_capability_bytes.graphics.preset_values.insert((key.into(), quality, false), value);
        }
        drop(sim);
        env.exec(&format!("Settings.GetSetting('PROXY_GRAPHICS_QUALITY'):SetValue({quality})")).unwrap();
        let projected: i32 = env.eval("return Settings.GetSetting('PROXY_SHADOW_QUALITY'):GetValue()").unwrap();
        assert_eq!(projected, shadow);
    }
}
}

const QUEST_CHOICES: &str = r#"
    A_Admin.SetQuestRewardChoices(80000, {{name='Choice blade', texture='Interface\\Icons\\INV_Sword_04',
        count=1, quality=1, isUsable=true, itemID=25}})
    QuestInfoFrame.questLog = true
    QuestInfoFrame.rewardsFrame = QuestInfoRewardsFrame
    function ChoiceObjectType()
        QuestInfo_ShowRewards()
        for _, button in ipairs(QuestInfoRewardsFrame.RewardButtons) do
            if button:IsShown() and button.type == 'choice' then return button.objectType end
        end
    end
"#;

prefork_full_ui_case! {
fn quest_log_switches_an_item_choice_to_a_currency_choice(env: &WowLuaEnv) {
    env.state().borrow_mut().selected_quest_log_id = Some(80000);
    env.exec(QUEST_CHOICES).unwrap();
    let item: String = env.eval("return ChoiceObjectType()").unwrap();
    assert_eq!(item, "item");
    env.state().borrow_mut().quest_log_entries.currency_reward_choices.insert((80000, 1), QuestRewardCurrency {
        currency_id: 1166, name: "Timewarped Badge".into(), texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        total_reward_amount: 7, base_reward_amount: Some(7),
    });
    let currency: String = env.eval("return ChoiceObjectType()").unwrap();
    assert_eq!(currency, "currency");
}
}
