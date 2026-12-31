#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::c_lfg_list_members::LfgSearchMember;
use wow_ui_sim::c_api::c_recruit_a_friend::RafVersionInfo;
use wow_ui_sim::c_api::modified_instance::ModifiedInstanceInfo;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load(env: &WowLuaEnv, addon: &str) {
    env.exec(&format!("local ok, why = C_AddOns.LoadAddOn('{addon}'); assert(ok, why)")).unwrap();
}

const INTERRUPT: &str = r#"
    A_Admin.SetQuestLogEntry(92028, 'Interrupt practice', false)
    assert(C_QuestLog.IsOnQuest(92028) and not C_QuestLog.IsComplete(92028))
    local watcher = Class_Interrupt_RPE_Watcher:new()
    for _, spell in ipairs({0, 133, 2139}) do
        A_Admin.SetActionSlot(1, spell)
        assert(ActionButton1.action == 1)
        watcher:EvaluateTutorial()
        local id = watcher._pointerTutorials[#watcher._pointerTutorials]
        local pointer = id and TutorialPointerFrame.InUseFrames[id]
        local shown = pointer ~= nil and pointer:IsShown()
        assert(shown == (spell ~= 2139), 'interrupt tutorial pointer')
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn interrupt_tutorial_tracks_the_slotted_spell(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        for spell in [0, 2139] {
            sim.spell_labels.entry(spell).or_default().insert(5901);
        }
    }
    env.exec(INTERRUPT).unwrap();
}
}

const MEMBER_RECIPE_CLICK: &str = r#"
    local parent = Mixin(CreateFrame('Frame'), CommunitiesFrameMixin)
    parent.selectedClubInfo = {clubType = Enum.ClubType.Guild}
    local list = Mixin(CreateFrame('Frame', nil, parent), CommunitiesMemberListMixin)
    for index, profession in ipairs({164, 165}) do
        local entry = CreateFromMixins(CommunitiesMemberListEntryMixin)
        entry.professionId = profession
        entry.memberInfo = {guid = 'Player-1-0000000' .. index}
        list:OnClubMemberButtonClicked(entry, 'LeftButton')
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_roster_click_requests_each_members_profession(env: &WowLuaEnv) {
    load(env, "Blizzard_Communities");
    env.exec(MEMBER_RECIPE_CLICK).unwrap();
    assert_eq!(env.state().borrow().world.guild_recipe_member_requests,
        vec![("Player-1-00000001".to_owned(), 164), ("Player-1-00000002".to_owned(), 165)]);
}
}

const RECIPE_MEMBERS: &str = r#"
    local listing = CreateFrame('Frame', nil, UIParent, 'ProfessionsGuildListingTemplate')
    for _, row in ipairs({{164, 2660, 1, 2660}, {165, 2149, 2, 2152}}) do
        listing:Clear()
        listing:ShowGuildRecipe(row[1], row[2], row[3])
        assert(listing:IsShown() and listing.Container.Spinner:IsShown(), 'recipe lookup must show its spinner')
        assert(listing.recipeID == row[4] and listing.skillLineID == row[1], 'resolved recipe')
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_recipe_panel_uses_the_resolved_recipe(env: &WowLuaEnv) {
    load(env, "Blizzard_Professions");
    env.state().borrow_mut().world.guild_recipe_query_results.extend([
        ((164, 2660, Some(1)), 2660), ((165, 2149, Some(2)), 2152),
    ]);
    env.exec(RECIPE_MEMBERS).unwrap();
}
}

const LISTINGS: &str = r#"
    A_Admin.ClearPremadeListings()
    local activity = ExampleActivity.dungeon
    assert(C_LFGList.GetActivityInfoTable(activity))
    ExampleListingOne = A_Admin.AddPremadeListing('Herbalists', '', activity, 1, 5)
    ExampleListingTwo = A_Admin.AddPremadeListing('Smiths', '', activity, 1, 5)
"#;

fn supply_listing_members(env: &WowLuaEnv) {
    let display_type = env.eval("return Enum.LFGListDisplayType.ClassEnumerate").unwrap();
    let dungeon = crate::common::example_activities::example_activity(env, "dungeon");
    let mut sim = env.state().borrow_mut();
    sim.lfg_activities.iter_mut().find(|activity| activity.activity_id == dungeon)
        .unwrap().display_type = display_type;
    let rows = [("Warrior", "WARRIOR", "Protection", "TANK"), ("Priest", "PRIEST", "Holy", "HEALER")];
    for (listing, (name, file, spec, role)) in sim.world.premade_listings.iter_mut().zip(rows) {
        listing.members = vec![LfgSearchMember {
            name: None, level: None, area_name: None, class_name: name.into(),
            class_filename: file.into(), spec_name: Some(spec.into()), assigned_role: role.into(),
            lfg_roles: Default::default(), is_leader: true, is_leaver: false,
        }];
    }
}

const LISTING_TOOLTIP: &str = r#"
    C_LFGList.Search(2)
    local owner = CreateFrame('Button', nil, UIParent)
    for _, row in ipairs({{ExampleListingOne, 'Protection'}, {ExampleListingTwo, 'Holy'}}) do
        GameTooltip:SetOwner(owner, 'ANCHOR_RIGHT')
        GameTooltip:ClearLines()
        LFGListUtil_SetSearchEntryTooltip(GameTooltip, row[1])
        local found = false
        for i = 1, GameTooltip:NumLines() do
            local text = GameTooltip:GetLeftLine(i):GetText()
            if text and text:find(row[2], 1, true) then found = true end
        end
        assert(found, 'missing listed specialization '..row[2])
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn lfg_tooltip_shows_each_listings_specialization(env: &WowLuaEnv) {
    crate::common::example_activities::name_example_activities(env);
    env.exec(LISTINGS).unwrap();
    supply_listing_members(env);
    env.exec(LISTING_TOOLTIP).unwrap();
}
}

const LANGUAGE_MENU: &str = r#"
    for _, lang in ipairs({'frFR', 'deDE'}) do
        local root = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultMenuMixin())
        LFGListSearchPanel_SetupLanguageFilter(nil, root)
        local found = false
        for _, checkbox in root:EnumerateElementDescriptions() do
            if checkbox:GetData() == lang then
                checkbox:Pick(MenuInputContext.MouseButton, 'LeftButton')
                found = true
            end
        end
        assert(found, 'language checkbox unavailable')
        assert(C_LFGList.GetLanguageSearchFilter()[lang] == true, 'new filter selection was not saved')
    end
    local saved = C_LFGList.GetLanguageSearchFilter()
    assert(saved.frFR and saved.deDE, 'second selection discarded the first selection')
    local rebuilt = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultMenuMixin())
    LFGListSearchPanel_SetupLanguageFilter(nil, rebuilt)
    for _, checkbox in rebuilt:EnumerateElementDescriptions() do
        if checkbox:GetData() == 'frFR' then checkbox:Pick(MenuInputContext.MouseButton, 'LeftButton') end
    end
    local updated = C_LFGList.GetLanguageSearchFilter()
    assert(not updated.frFR and updated.deDE, 'optional language could not be deselected')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn lfg_language_menu_keeps_both_selected_languages(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::LfgLocaleProvider;
    let mut sim = env.state().borrow_mut();
    sim.world.lfg_locale_provider = Some(LfgLocaleProvider::Retail70688);
    sim.world.lfg_locale_flavor = Some(3);
    drop(sim);
    env.exec(LANGUAGE_MENU).unwrap();
}
}

const LANGUAGE_SAVE_REPLACEMENT: &str = r#"
    local function save(values)
        return C_LFGList.SaveLanguageSearchFilter(values)
    end
    for _, invalid in ipairs({42, 'yes'}) do
        save({frFR=true, deDE=true, enUS=true, esES=true})
        local ok = save({frFR=false, deDE=true, esES=invalid})
        assert(ok == true, 'save must return true')
        local saved = C_LFGList.GetLanguageSearchFilter()
        assert(saved.deDE == true and not saved.frFR and not saved.esES and not saved.enUS,
            'save must replace the selected mask')
        local root = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultMenuMixin())
        LFGListSearchPanel_SetupLanguageFilter(nil, root)
        for _, checkbox in root:EnumerateElementDescriptions() do
            local lang = checkbox:GetData()
            assert(not not checkbox:IsSelected() == (lang == 'deDE' or lang == 'enUS'), lang)
            if lang == 'frFR' then checkbox:Pick(MenuInputContext.MouseButton, 'LeftButton') end
        end
        assert(C_LFGList.GetLanguageSearchFilter().frFR == true, 'original menu could not select language')
    end
"#;

prefork_full_ui_case! {
fn lfg_language_menu_save_replaces_mask(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::LfgLocaleProvider;
    let mut sim = env.state().borrow_mut();
    sim.world.lfg_locale_provider = Some(LfgLocaleProvider::Retail70688);
    sim.world.lfg_locale_flavor = Some(3);
    drop(sim);
    env.exec(LANGUAGE_SAVE_REPLACEMENT).unwrap();
}
}

const LANGUAGE_ORDER: &str = r#"
    local root = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultMenuMixin())
    LFGListSearchPanel_SetupLanguageFilter(nil, root)
    local langs = {}
    for _, checkbox in root:EnumerateElementDescriptions() do
        langs[#langs+1] = checkbox:GetData()
    end
    return table.concat(langs, ',')
"#;

prefork_full_ui_case! {
fn lfg_language_menu_filters_locale_rows_in_provider_order(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::LfgLocaleProvider;
    let provider = Some(LfgLocaleProvider::Retail70688);
    for (flavor, expected) in [(1, "enUS,esMX,ptBR"), (2, "koKR"), (3, "frFR,deDE,esES,enUS,ruRU,itIT,ptBR"), (4, "zhTW"), (5, "zhCN")] {
        let mut sim = env.state().borrow_mut();
        sim.world.lfg_locale_flavor = Some(flavor);
        sim.world.lfg_locale_provider = provider.clone();
        drop(sim);
        assert_eq!(env.eval::<String>(LANGUAGE_ORDER).unwrap(), expected);
    }
    env.state().borrow_mut().world.lfg_locale_provider = Some(LfgLocaleProvider::Rows(vec![
        (5, "zhCN".into()), (2, "koKR".into()), (5, "zhCN".into()),
    ]));
    assert_eq!(env.eval::<String>(LANGUAGE_ORDER).unwrap(), "zhCN,zhCN");
    env.state().borrow_mut().world.lfg_locale_provider = None;
    assert_eq!(env.eval::<String>(LANGUAGE_ORDER).unwrap(), "");
}
}

fn instance_info(description: &str) -> ModifiedInstanceInfo {
    ModifiedInstanceInfo {
        ui_texture_kit: "timewalking".into(),
        description: description.into(),
        ..Default::default()
    }
}

const INSTANCE_ROWS: &str = r#"
    local box = EncounterJournal.instanceSelect.ScrollBox
    local rows = CreateDataProvider()
    rows:Insert({name='Merchant District', mapID=601, instanceID=1})
    rows:Insert({name='Old Prison', mapID=602, instanceID=2})
    box:SetDataProvider(rows)
    box:FullUpdate(true)
    local first = assert(box:FindFrameByPredicate(function(_, data) return data.mapID == 601 end))
    local second = assert(box:FindFrameByPredicate(function(_, data) return data.mapID == 602 end))
    assert(first.tooltipTitle == 'Merchant District' and second.tooltipTitle == 'Old Prison', 'journal rows must be initialized')
    assert(first.ModifiedInstanceIcon:IsShown() and second.ModifiedInstanceIcon:IsShown(), 'modified instance badges')
    assert(first.ModifiedInstanceIcon.info.description == 'Stronger prison guards')
    assert(second.ModifiedInstanceIcon.info.description == 'Reinforced cell doors')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn encounter_journal_badges_select_their_own_map_data(env: &WowLuaEnv) {
    load(env, "Blizzard_EncounterJournal");
    env.state().borrow_mut().world.modified_instances.extend([
        (601, instance_info("Stronger prison guards")),
        (602, instance_info("Reinforced cell doors")),
    ]);
    env.exec(INSTANCE_ROWS).unwrap();
}
}

const CUSTOM_SETS: &str = r#"
    for _, head in ipairs({7019, 7022}) do
        local serialized = 'v1 '..head..',7017,0,0,7022,0,0,7015,7020,7016,7018,7021,70216,-1,0,-1,0'
        local slots = assert(TransmogUtil.ParseCustomSetSlashCommand(serialized), 'valid v1 custom set')
        assert(slots[INVSLOT_HEAD].appearanceID == head, 'wrong helm appearance')
        assert(slots[INVSLOT_MAINHAND].secondaryAppearanceID == -1, 'weapon sentinel must stay signed')
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn transmog_import_decodes_each_helm_and_preserves_weapon_sentinel(env: &WowLuaEnv) {
    load(env, "Blizzard_TransmogShared");
    env.exec(CUSTOM_SETS).unwrap();
}
}

const HEX_CUSTOM_SETS: &str = r#"
    for _, row in ipairs({{'0x1B6B', 7019, '0X1B69', 7017, '-1'}, {'0X1B6E', 7022, '0x1B6F', 7023, '0xFFFFFFFF'}}) do
        local serialized = 'v1 '..row[1]..','..row[3]..',0,0,7022,0,0,7015,7020,7016,7018,7021,70216,'..row[5]..',0,-1,0'
        local slots = assert(TransmogUtil.ParseCustomSetSlashCommand(serialized), 'valid v1 hex custom set')
        assert(slots[INVSLOT_HEAD].appearanceID == row[2], 'wrong hexadecimal helm')
        assert(slots[INVSLOT_SHOULDER].appearanceID == row[4], 'wrong hexadecimal shoulder')
        assert(slots[INVSLOT_MAINHAND].secondaryAppearanceID == -1, 'weapon sentinel must stay signed')
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn transmog_import_accepts_both_hex_prefixes(env: &WowLuaEnv) {
    load(env, "Blizzard_TransmogShared");
    env.exec(HEX_CUSTOM_SETS).unwrap();
}
}

const MOUNT_CARDS: &str = r#"
    local category = Enum.PerksVendorCategoryType.Mount
    A_Admin.SetPerksProgramVendorItems(('[{"perksVendorItemID":101,"perksVendorCategoryID":%d,"mountID":6},{"perksVendorItemID":202,"perksVendorCategoryID":%d,"mountID":7},{"perksVendorItemID":303,"perksVendorCategoryID":%d,"mountID":9}]'):format(category, category, category))
    local first = PerksProgramFrame:GetVendorItemInfo(101)
    local second = PerksProgramFrame:GetVendorItemInfo(202)
    assert(table.concat(first.creatureDisplays, ',') == '14339,14338,14339', 'variant order and duplicates')
    assert(#second.creatureDisplays == 1 and second.creatureDisplays[1] == 14340, 'second mount variants')
    assert(#PerksProgramFrame:GetVendorItemInfo(303).creatureDisplays == 0, 'no provider rows')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn trading_post_cards_keep_each_mounts_display_variants(env: &WowLuaEnv) {
    load(env, "Blizzard_PerksProgram");
    use wow_ui_sim::lua_api::state::MountDisplayRow;
    let rows = [(6, vec![14339, 0, 14338, 14339]), (7, vec![14340])];
    env.state().borrow_mut().world.mount_display_rows.extend(rows.map(|(id, displays)| {
        let rows = displays.into_iter().map(|display_id| MountDisplayRow {
            display_id,
            condition_id: None,
        }).collect();
        (id, rows)
    }));
    env.exec(MOUNT_CARDS).unwrap();
}
}

const CLAIM_RAF: &str = r#"
    local button = CreateFromMixins(RecruitAFriendClaimLegacyRewardsButtonMixin)
    button.nextReward = {rewardType = Enum.RafRewardType.Pet, rafVersion = 1}
    button:ClaimNextReward()
    assert(button.autoClaimRewards == false, 'unaffordable reward must not auto-claim')
    button.nextReward.rafVersion = 2
    button:ClaimNextReward()
    assert(button.autoClaimRewards == true, 'affordable reward continues auto-claim')
"#;

fn supply_raf_versions(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.raf_system_enabled = true;
    sim.raf_versions = [(1, 0), (2, 1)].map(|(version, count)| RafVersionInfo {
        raf_version: version, lifetime_months: 6, spent_months: 3, available_months: 3,
        num_recruits: 1, num_affordable_rewards: count,
    }).into();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn raf_legacy_reward_button_continues_only_for_an_affordable_version(env: &WowLuaEnv) {
    load(env, "Blizzard_RecruitAFriend");
    supply_raf_versions(env);
    env.exec(CLAIM_RAF).unwrap();
}
}

const CLICK_RAF: &str = r#"
    assert(not RecruitAFriendRecruitmentFrame:IsShown())
    RecruitAFriendRecruitmentButtonMixin:OnClick()
    assert(RecruitAFriendRecruitmentFrame:IsShown(), 'recruitment popup opened')
    RecruitAFriendRecruitmentButtonMixin:OnClick()
    assert(not RecruitAFriendRecruitmentFrame:IsShown(), 'recruitment popup closed')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn raf_recruitment_popup_requests_refresh_only_when_allowed(env: &WowLuaEnv) {
    load(env, "Blizzard_RecruitAFriend");
    env.state().borrow_mut().raf_system_enabled = true;
    for allowed in [false, true] {
        env.exec(&format!("A_Admin.SetRafLinkGenerationAllowed({allowed})")).unwrap();
        env.exec(CLICK_RAF).unwrap();
        assert_eq!(env.state().borrow().raf_recruitment_refresh_pending, allowed);
    }
}
}


fn supply_guild_recipe_members(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::GuildRecipeMember;
    let mut sim = env.state().borrow_mut();
    sim.world.guild_recipe_query_results.extend([
        ((164, 2660, Some(1)), 2660), ((165, 2149, Some(2)), 2152),
    ]);
    for (key, name, online) in [((164, 2660), "Smith", true), ((165, 2152), "Tanner", false)] {
        sim.world.guild_recipe_members.insert(key, vec![GuildRecipeMember {
            display_name: name.into(), full_name: format!("{name}-Realm"),
            class_file_name: "WARRIOR".into(), online,
        }]);
    }
}

const GUILD_RECIPE_RESULT: &str = r#"
    local listing = CreateFrame('Frame', nil, UIParent, 'ProfessionsGuildListingTemplate')
    for _, row in ipairs({{164, 2660, 1, 2660, 'Smith', true}, {165, 2149, 2, 2152, 'Tanner', false}}) do
        listing:Clear()
        listing:ShowGuildRecipe(row[1], row[2], row[3])
        assert(listing.waitingOnData)
        local skill, recipe, count = GetGuildRecipeInfoPostQuery()
        assert(skill == row[1] and recipe == row[4] and count == 1)
        listing:OnEvent('GUILD_RECIPE_KNOWN_BY_MEMBERS')
        assert(not listing.waitingOnData and not listing.Container.Spinner:IsShown())
        local data = listing.Container.ScrollBox:GetDataProvider():Find(1)
        assert(data.displayName == row[5] and data.fullName == row[5]..'-Realm')
        assert(data.classFileName == 'WARRIOR' and data.online == row[6])
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_recipe_reply_projects_resolved_members(env: &WowLuaEnv) {
    load(env, "Blizzard_Professions");
    supply_guild_recipe_members(env);
    env.exec(GUILD_RECIPE_RESULT).unwrap();
}
}

fn supply_friend_of_friend_rows(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::FriendOfFriend;
    let mut sim = env.state().borrow_mut();
    sim.world.friend_of_friend_rows.extend([
        (101, vec![FriendOfFriend { id: 201, account_name: "Mutual".into(), mutual: true }]),
        (102, vec![FriendOfFriend { id: 202, account_name: "Potential".into(), mutual: false }]),
    ]);
}

const FRIEND_OF_FRIEND_UPDATE: &str = r#"
    local frame = FriendsFriendsFrame
    frame.WaitFrame:Hide()
    frame.view = EnumUtil.MakeEnum('Potential', 'Mutual', 'All').All
    for _, row in ipairs({{101, 201, 'Mutual', true}, {102, 202, 'Potential', false}}) do
        BNRequestFOFInfo(row[1])
        frame.bnetIDAccount = row[1]
        local mutual, potential = BNGetNumFOF(row[1])
        assert(mutual == (row[4] and 1 or 0) and potential == (row[4] and 0 or 1))
        frame:Update()
        local provider = frame.ScrollBox:GetDataProvider()
        assert(provider:GetSize() == 1)
        local data = provider:Find(1)
        assert(data.friendID == row[2] and data.accountName == row[3] and data.isMutual == row[4])
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn friends_friends_panel_uses_requested_accounts(env: &WowLuaEnv) {
    load(env, "Blizzard_FriendsFrame");
    supply_friend_of_friend_rows(env);
    env.exec(FRIEND_OF_FRIEND_UPDATE).unwrap();
}
}

fn supply_reward_packs(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::RewardPack;
    let mut sim = env.state().borrow_mut();
    for id in [1, 2] {
        sim.world.reward_packs.insert(id, RewardPack {
            items: vec![1000 + id], currencies: vec![(2000 + id, 3 * id)],
            money: 10000 * u64::from(id), artifact_power: 5 * id, title: Some(3000 + id),
        });
        sim.world.reward_titles.insert(3000 + id, format!("Title {id}"));
    }
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_items_follow_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec("assert(GetRewardPackItems(1)[1] == 1001); assert(GetRewardPackItems(2)[1] == 1002)").unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_currencies_follow_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec(r#"
        local a, b = GetRewardPackCurrencies(1)[1], GetRewardPackCurrencies(2)[1]
        assert(a.currencyType == 2001 and a.quantity == 3)
        assert(b.currencyType == 2002 and b.quantity == 6)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_money_follows_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec("assert(GetRewardPackMoney(1) == 10000); assert(GetRewardPackMoney(2) == 20000)").unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_artifact_power_follows_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec("assert(GetRewardPackArtifactPower(1) == 5); assert(GetRewardPackArtifactPower(2) == 10)").unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_title_follows_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec("assert(GetRewardPackTitle(1) == 3001); assert(GetRewardPackTitle(2) == 3002)").unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn reward_pack_title_mixin_uses_title_catalog(env: &WowLuaEnv) {
    supply_reward_packs(env);
    env.exec(r#"
        local reward = CreateFromMixins(PVPHonorRewardTitleMixin)
        reward:Set(3001)
        assert(reward.text == 'Title 1')
        reward:Set(3002)
        assert(reward.text == 'Title 2')
    "#).unwrap();
}
}
