#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, route: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(route).unwrap();
}

prefork_full_ui_case! {
fn original_minimap_mail_senders(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/mail.lua"));
}
}

prefork_full_ui_case! {
fn original_upgrade_cursor_selection(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/upgrade.lua"));
}
}

prefork_full_ui_case! {
fn original_guild_split(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/guild_split.lua"));
}
}

prefork_full_ui_case! {
fn original_guild_permissions(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/guild_permissions.lua"));
}
}

prefork_full_ui_case! {
fn original_tracked_recipe_reopens(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/recipe.lua"));
}
}

prefork_full_ui_case! {
fn original_tracker_uses_quest_item(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/quest_item.lua"));
}
}

prefork_full_ui_case! {
fn original_stable_spec(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_18/stable_setup.lua"),
        include_str!("fixtures/retail_visible_ui_18/stable_spec.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_stable_rename(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_18/stable_setup.lua"),
        include_str!("fixtures/retail_visible_ui_18/stable_rename.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_stable_release(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_18/stable_setup.lua"),
        include_str!("fixtures/retail_visible_ui_18/stable_release.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_stable_diet(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_18/stable_setup.lua"),
        include_str!("fixtures/retail_visible_ui_18/stable_diet.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_graphics_display_confirmation(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/graphics.lua"));
}
}

prefork_full_ui_case! {
fn original_pvp_talent_chat_link(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/pvp_link.lua"));
}
}

prefork_full_ui_case! {
fn original_visible_19_cancel_form(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/cancel_form.lua"),
    ));
    env.exec("StanceButton1:Click('LeftButton')").unwrap();
    assert!(env.state().borrow().shapeshift_forms[0].is_active);
    env.state().borrow_mut().player.present = false;
    env.exec("assert(select('#', CancelShapeshiftForm()) == 0)").unwrap();
    assert!(env.state().borrow().shapeshift_forms[0].is_active);
}
}

prefork_full_ui_case! {
fn original_visible_19_dungeon(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/dungeon.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_raid(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/raid.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_legacy(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/legacy.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_reset(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/reset.lua"),
    ));
    assert_eq!(env.state().borrow().world.instance_reset_requests, 1);
}
}

prefork_full_ui_case! {
fn original_visible_19_petition_sign(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/petition_sign.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_petition_rename(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/petition_rename.lua"),
    ));
    let expected = Some(("Item-0-00000001".into(), "Audit Renamed Again".into()));
    assert_eq!(env.state().borrow().interaction_dialogs.last_petition_rename_request, expected);
    env.state().borrow_mut().interaction_dialogs.petition.as_mut().unwrap().guid = None;
    env.exec("RenamePetition('Missing Identity'); assert(select(2, GetPetitionInfo()) == 'Audit Renamed Again')").unwrap();
    assert_eq!(env.state().borrow().interaction_dialogs.last_petition_rename_request, expected);
}
}

prefork_full_ui_case! {
fn original_visible_19_pet_summon(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/pet_summon.lua"),
    ));
    let (first, second) = {
        let mut sim = env.state().borrow_mut();
        let pets = &mut sim.world.pets;
        let first = pets.iter_mut().find(|pet| pet.pet_id == "BattlePet-0-00000001").unwrap();
        first.custom_name = Some("Audit Custom".into());
        let first = first.species_id;
        let second = pets.iter_mut().find(|pet| pet.pet_id == "BattlePet-0-00000002").unwrap();
        second.custom_name = Some("Mechanical Squirrel".into());
        let second = second.species_id;
        (first, second)
    };
    env.exec(&format!("AuditCheckPetLookup({first}, {second})")).unwrap();
    env.state().borrow_mut().world.pets.iter_mut()
        .filter(|pet| pet.species_id == second).for_each(|pet| pet.is_collected = false);
    env.exec(&format!("local id, guid = C_PetJournal.FindPetIDByName('Sprite Darter Hatchling'); assert(id == {second} and guid == nil); assert(select('#', C_PetJournal.FindPetIDByName('Sprite Darter Hatchling')) == 2)")).unwrap();
}
}

prefork_full_ui_case! {
fn original_visible_19_guild_info(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/guild_info.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_channel_owner(env: &WowLuaEnv) {
    env.exec("JoinChannelByName('AuditLounge'); JoinChannelByName('OtherLounge')").unwrap();
    for (channel, owner) in [("AuditLounge", "Audit Leader"), ("OtherLounge", "Other Leader")] {
        let mut sim = env.state().borrow_mut();
        let entry = sim.chat_channels.iter_mut().find(|entry| entry.name == channel).unwrap();
        entry.owner = Some(owner.into());
    }
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/channel_owner.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_currency_log(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/currency_log.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_19_toy_use(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_19/common.lua"),
        include_str!("fixtures/retail_visible_ui_19/toy.lua"),
    ));
    for id in [166779, 13379] {
        env.exec(&format!("AuditUseToy({id})")).unwrap();
        assert_eq!(env.state().borrow().world.last_toy_use_request, Some(id));
    }
    env.exec("assert(select('#', UseToy(166779)) == 0)").unwrap();
    assert_eq!(env.state().borrow().world.last_toy_use_request, Some(166779));
    env.exec("assert(select('#', UseToyByName('Missing Audit Toy')) == 0)").unwrap();
    assert_eq!(env.state().borrow().world.last_toy_use_request, Some(0));
    env.exec("assert(select('#', UseToyByName(C_ToyBox.GetToyLink(13379))) == 0)").unwrap();
    assert_eq!(env.state().borrow().world.last_toy_use_request, Some(13379));
    check_toy_name_order(env);
}
}

fn check_toy_name_order(env: &WowLuaEnv) {
    let first_id = {
        let mut sim = env.state().borrow_mut();
        let toys = &mut sim.world.toys;
        toys[0].name = "Audit Twin".into();
        toys[0].is_collected = false;
        toys[1].name = "Audit Twin".into();
        toys[0].item_id
    };
    env.exec("assert(select('#', UseToyByName('AUDIT TWIN')) == 0)")
        .unwrap();
    assert_eq!(
        env.state().borrow().world.last_toy_use_request,
        Some(first_id)
    );
    env.exec("UseToyByName('Audit')").unwrap();
    assert_eq!(env.state().borrow().world.last_toy_use_request, Some(0));
}

prefork_full_ui_case! {
fn original_visible_20_last_friend(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/last_friend.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_nearest_friend_player(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/nearest_friend_player.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_macro_click(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/macro_click.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_remote_complete(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/remote_complete.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_pet_release(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_release.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_pet_sort(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_sort.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_pet_family(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_family.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_pet_source(env: &WowLuaEnv) {
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.world.pets[0].source_index = Some(1);
        sim.world.pets[1].source_index = Some(2);
    }
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_common.lua"),
        include_str!("fixtures/retail_visible_ui_20/pet_source.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_quest_group(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/quest_group.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_lfg_ad(env: &WowLuaEnv) {
    crate::common::example_activities::name_example_activities(env);
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/lfg_ad.lua"),
    ));
    assert_eq!(env.state().borrow().lfg_advertisement_reports, vec![1, 2]);
}
}

prefork_full_ui_case! {
fn original_visible_20_lfd_header(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/lfd_header.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_20_lfd_included(env: &WowLuaEnv) {
    replay(env, concat!(
        include_str!("fixtures/retail_visible_ui_20/common.lua"),
        include_str!("fixtures/retail_visible_ui_20/lfd_included.lua"),
    ));
}
}

prefork_full_ui_case! {
fn original_visible_21_raid_click(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/raid_setup.lua"), include_str!("fixtures/retail_visible_ui_21/raid_click.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_maintank(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/raid_setup.lua"), include_str!("fixtures/retail_visible_ui_21/maintank.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_targetraid(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/raid_setup.lua"), include_str!("fixtures/retail_visible_ui_21/targetraid.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_arena(env: &WowLuaEnv) {
    for (name, button, expected) in [("Nagrand Arena", 2, false), ("Blade's Edge Arena", 1, true)] {
        let route = format!("local arenaName={name:?}; local button={button}; local clockReady={expected}\n{}{}", include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/arena.lua"));
        replay(env, &route);
        assert_eq!(env.state().borrow().world.arena_surrender_requested, expected);
    }
}
}

prefork_full_ui_case! {
fn original_visible_21_stable(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/stable.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_talent(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/talent.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_pet_summon(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/pet_setup.lua"), include_str!("fixtures/retail_visible_ui_21/pet_summon.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_pet_drag(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/pet_setup.lua"), include_str!("fixtures/retail_visible_ui_21/pet_drag.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_21_mount_drag(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_21/common.lua"), include_str!("fixtures/retail_visible_ui_21/mount_drag.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_22_community(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_22/common.lua"), include_str!("fixtures/retail_visible_ui_22/community.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_22_lfg(env: &WowLuaEnv) {
    for (slot, leaving) in [(1203, false), (1204, true)] {
        replay(env, &format!("local slot={slot}; local leaving={leaving}; local clockReady={leaving}\n{}{}", include_str!("fixtures/retail_visible_ui_22/common.lua"), include_str!("fixtures/retail_visible_ui_22/lfg.lua")));
        assert_eq!(env.state().borrow().party_lfg_observations.teleport_request, Some(leaving));
    }
}
}

prefork_full_ui_case! {
fn original_visible_22_house(env: &WowLuaEnv) {
    for (index, plot_id) in [1, 3].into_iter().enumerate() {
        let clock_ready = index != 0;
        replay(env, &format!("local plotID={plot_id}; local clockReady={clock_ready}\n{}{}", include_str!("fixtures/retail_visible_ui_22/common.lua"), include_str!("fixtures/retail_visible_ui_22/house.lua")));
        assert_eq!(env.state().borrow().housing.house_finder.reservation_request, Some(("neighborhood-dawnmeadow".into(), plot_id)));
        env.exec("A_Admin.FireEvent('HOUSE_RESERVATION_RESPONSE_RECIEVED',Enum.HousingResult.Success); assert(not HouseFinderFrame:IsVisible())").unwrap();
    }
}
}

fn replay_pet_bar(env: &WowLuaEnv, action: &str) {
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    let setup = concat!(
        include_str!("fixtures/retail_visible_ui_22/common.lua"),
        include_str!("fixtures/retail_visible_ui_22/pet_setup.lua"),
    );
    replay(env, &format!("{setup}\n{action}"));
}

prefork_full_ui_case! {
fn original_visible_22_pet_drag(env: &WowLuaEnv) {
    replay_pet_bar(env, include_str!("fixtures/retail_visible_ui_22/pet_drag.lua"));
}
}

prefork_full_ui_case! {
fn original_visible_22_pet_active(env: &WowLuaEnv) {
    replay_pet_bar(env, include_str!("fixtures/retail_visible_ui_22/pet_active.lua"));
}
}

prefork_full_ui_case! {
fn original_achievement_track_checkbox_updates_distinct_objectives(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, include_str!("fixtures/retail_visible_ui_25/achievement_track.lua"));
}
}

prefork_full_ui_case! {
fn original_visible_27_wardrobe_tooltip(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/wardrobe.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_27_vault_tooltip(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/vault.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_27_guild_tooltip(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/guild.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_27_toy_tooltip(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/toy.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_27_who_filters(env: &WowLuaEnv) {
    replay(env, concat!(include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/who.lua")));
}
}

prefork_full_ui_case! {
fn original_visible_27_multi_account_tooltip(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    let project: i32 = env.eval("return WOW_PROJECT_ID").unwrap();
    for (index, (name, product, icon)) in [("Lightbringer", "WoW", 374212), ("Silverhand", "D3", 536090)].into_iter().enumerate() {
        {
            let mut sim = env.state().borrow_mut();
            let account = &mut sim.bnet_friends[0].game_accounts[1];
            account.character_name = name.into();
            account.client_program = product.into();
            account.is_online = true;
            account.wow_project_id = if product == "WoW" { project } else { 0 };
        }
        replay(env, &format!("local expectedName={name:?}; local expectedIcon={icon:?}; local clockReady={}\n{}{}", index > 0, include_str!("fixtures/retail_visible_ui_27/common.lua"), include_str!("fixtures/retail_visible_ui_27/friend.lua")));
    }
}
}

prefork_full_ui_case! {
fn original_hud_shadow_word_pain(env: &WowLuaEnv) {
    replay(env, concat!(
        "local spell, name, icon = 589, 'Shadow Word: Pain', 136207\n",
        include_str!("fixtures/retail_visible_ui_34/aura.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_hud_faerie_fire(env: &WowLuaEnv) {
    replay(env, concat!(
        "local spell, name, icon = 770, 'Faerie Fire', 136033\n",
        include_str!("fixtures/retail_visible_ui_34/aura.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_minimap_dalaran_hover(env: &WowLuaEnv) {
    replay(env, concat!(
        "local zone, mapID, subzone = 'Dalaran', 4395, 'Krasus Landing'\n",
        include_str!("fixtures/retail_visible_ui_34/minimap.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_minimap_orgrimmar_hover(env: &WowLuaEnv) {
    replay(env, concat!(
        "local zone, mapID, subzone = 'Orgrimmar', 1637, 'Valley of Strength'\n",
        include_str!("fixtures/retail_visible_ui_34/minimap.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_upgrade_equipped_sword(env: &WowLuaEnv) {
    replay(env, concat!(
        "A_Admin.SetItemLocationInputs(16, false, {})\nlocal id, slot, level, name, icon, itemName = 1728, 16, 201, 'Teebu', 135350, 'Teebu'\n",
        include_str!("fixtures/retail_visible_ui_34/upgrade.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_upgrade_equipped_helm(env: &WowLuaEnv) {
    replay(env, concat!(
        "A_Admin.SetItemLocationInputs(16, false, {})\nlocal id, slot, level, name, icon, itemName = 221125, 1, 201, 'Audit Helm', 133188, 'Helm of the Righteous Crusade'\n",
        include_str!("fixtures/retail_visible_ui_34/upgrade.lua")
    ));
}
}

prefork_full_ui_case! {
fn original_guild_bank_permission_edits(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/guild_permissions.lua"));
    env.exec(r#"
        local first, second = GuildControlBankTab1.owned, GuildControlBankTab2.owned
        for _, row in ipairs({{first, false, 12}, {second, true, 24}}) do
            local owned, checked, stacks = unpack(row)
            owned.depositCB:SetChecked(checked)
            GuildControlUI_SetBankTabChange(owned.depositCB)
            owned.editBox:SetText(stacks)
            GuildControlUI_SetBankTabWithdrawChange(owned.editBox)
        end
        GuildControlUI_BankTabPermissions_Update(GuildControlUIRankBankFrame)
        assert(not first.depositCB:GetChecked() and second.depositCB:GetChecked())
        assert(tonumber(first.editBox:GetText()) == 12 and tonumber(second.editBox:GetText()) == 24)
    "#).unwrap();
}
}

fn supply_lfg_rewards(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::{LfgTooltipReward, LfgTooltipRewardGroup};
    let item = |reward_id| LfgTooltipReward {
        reward_id,
        quantity: 1,
        is_currency: false,
    };
    let mut sim = env.state().borrow_mut();
    sim.lfg_tooltip_rewards_ready = true;
    sim.lfg_tooltip_reward_groups = vec![LfgTooltipRewardGroup {
        dungeon_id: 1203,
        dungeon_type_id: 2,
        rewards: vec![item(6948), item(159)],
        shortage_rewards: [
            vec![item(6948)],
            vec![item(159)],
            vec![item(159), item(6948)],
        ],
        ..Default::default()
    }];
}

const REWARD_LINKS: &str = include_str!("fixtures/api_gaps_75/reward_links.lua");

prefork_full_ui_case! {
fn original_dungeon_reward_click_inserts_selected_link(env: &WowLuaEnv) {
    supply_lfg_rewards(env);
    replay(env, &format!("(function(...) {REWARD_LINKS} end)(nil, 6948, 159)"));
}
}

prefork_full_ui_case! {
fn original_shortage_reward_click_inserts_selected_link(env: &WowLuaEnv) {
    supply_lfg_rewards(env);
    replay(env, &format!("(function(...) {REWARD_LINKS} end)(3, 159, 6948)"));
}
}

prefork_full_ui_case! {
fn original_ready_popup_draws_shortage_reward_icons(env: &WowLuaEnv) {
    supply_lfg_rewards(env);
    replay(env, include_str!("fixtures/api_gaps_75/shortage_info.lua"));
}
}

prefork_full_ui_case! {
fn original_role_popup_explains_disabled_roles(env: &WowLuaEnv) {
    env.exec("A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD,1203,1,5,false)").unwrap();
    env.exec("A_Admin.SetLfgInviteRoleRestrictions(1,'[2]'); A_Admin.SetLfgInviteRoleRestrictions(2,'[6]')").unwrap();
    replay(env, include_str!("fixtures/api_gaps_75/role_restrictions.lua"));
    env.exec("assert(GetLFGInviteRoleRestrictions(257)[1] == 2)").unwrap();
    for role in [0, 4] {
        assert!(env.exec(&format!("GetLFGInviteRoleRestrictions({role})")).unwrap_err().to_string().contains("invalid LFG invite role"));
    }
}
}

prefork_full_ui_case! {
fn original_queue_status_displays_battleground_role_check_names(env: &WowLuaEnv) {
    replay(env, r#"
        local entry = CreateFrame('Frame', 'Lfg75BattlefieldEntry', UIParent, 'QueueStatusEntryTemplate')
        for _, name in ipairs({'Warsong Gulch', 'Arathi Basin'}) do
            A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_BATTLEFIELD, 0, 1, 5, true, nil, nil, false, name)
            QueueStatusEntry_SetUpPVPRoleCheck(entry)
            assert(entry.Title:GetText() == name)
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_queue_status_names_suspended_players(env: &WowLuaEnv) {
    let route = include_str!("fixtures/api_gaps_75/suspended.lua");
    env.exec("SetLFGDungeon(LE_LFG_CATEGORY_LFD, 1203)").unwrap();
    for name in ["Maren", "Tessa"] {
        env.exec(&format!("A_Admin.SetLfgSuspendedPlayers(LE_LFG_CATEGORY_LFD, '[\"{name}\"]')")).unwrap();
        replay(env, &format!("(function(...) {route} end)('{name}')"));
    }
    env.exec("assert(select('#', GetLFGSuspendedPlayers(8)) == 0)").unwrap();
    for category in [0, 9, 257] {
        assert!(env.exec(&format!("GetLFGSuspendedPlayers({category})")).unwrap_err().to_string().contains("invalid LFG queue category"));
    }
}
}

const BACKFILL: &str = include_str!("fixtures/api_gaps_75/backfill.lua");

prefork_full_ui_case! {
fn original_backfill_cover_names_active_dungeon(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_lfg_info::BackfillDungeonRow;
    for (id, row, expected) in [
        (1203, BackfillDungeonRow { stored_subtype: 3, map_instance_type: Some(2), difficulty_flags: Some(1) }, 4),
        (1205, BackfillDungeonRow { stored_subtype: 1, map_instance_type: None, difficulty_flags: Some(1) }, 2),
    ] {
        let mut sim = env.state().borrow_mut();
        sim.lfd_dungeons.iter_mut().find(|row| row.dungeon_id == id).unwrap().type_id = 1;
        sim.lfg_backfill_dungeon_rows.insert(id, row);
        drop(sim);
        replay(env, &format!("(function(...) {BACKFILL} end)({id}, false, {expected})"));
    }
}
}

prefork_full_ui_case! {
fn original_backfill_popup_records_selected_dungeon(env: &WowLuaEnv) {
    for id in [1203, 1205] {
        replay(env, &format!("(function(...) {BACKFILL} end)({id}, true)"));
        assert_eq!(env.state().borrow().party_lfg_observations.backfill_request, Some((id, 1)));
    }
}
}
