//! Forever APIs read by the shipped `Blizzard_GroupFinder_VanillaStyle`
//! (spec: docs/specs/forever-lfg-vanilla-style-inputs.md).
#![cfg(feature = "client-wowforever")]

use crate::common;

use common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

const LOAD_VANILLA_STYLE: &str = r#"
    A_Admin.SetSavedLFGListRoles({ tank = true, healer = false, dps = true })
    local loaded, reason = C_AddOns.LoadAddOn("Blizzard_GroupFinder_VanillaStyle")
    assert(loaded, tostring(reason))
"#;

const SOLO_ROLE_STATE: &str = r#"
    local buttons = LFGListingFrame.SoloRoleButtons
    local roles = C_LFGListRoles.GetRoles()
    return table.concat({
        tostring(buttons.Tank.CheckButton:GetChecked()),
        tostring(buttons.Healer.CheckButton:GetChecked()),
        tostring(buttons.DPS.CheckButton:GetChecked()),
        tostring(roles.tank), tostring(roles.healer), tostring(roles.dps),
    }, ",")
"#;

fn with_forever_lua_errors(body: impl FnOnce(&WowLuaEnv)) {
    let env = common::forever_game_env();
    clear_recorded_lua_errors(&env);
    body(&env);
    let errors = recorded_lua_errors(&env);
    assert!(errors.is_empty(), "Lua errors:\n{}", errors.join("\n"));
}

fn with_vanilla_style(body: fn(&WowLuaEnv)) {
    common::with_perf_lock(move || {
        common::with_timeout(240, move || {
            // The listing frame requests raid info; the chat frames read `RaidFrame` on the reply.
            with_blizzard_addon_smoke_shape(&["Blizzard_RaidFrame"], &[], move |env, _loaded| {
                clear_recorded_lua_errors(env);
                env.exec(LOAD_VANILLA_STYLE)
                    .expect("VanillaStyle should load");
                body(env);
                let errors = recorded_lua_errors(env);
                assert!(errors.is_empty(), "Lua errors:\n{}", errors.join("\n"));
            });
        });
    });
}

#[test]
fn group_finder_toggle_follows_supplied_style() {
    with_forever_lua_errors(|env| {
        env.exec(
            r#"
            assert(C_LFGList.GetPremadeGroupFinderStyle() == Enum.PremadeGroupFinderStyle.Vanilla)
            assert(C_LFGInfo.IsGroupFinderEnabled())
            assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder_VanillaStyle'))
            ToggleGroupFinderFrame()
            assert(LFGParentFrame:IsVisible() and LFGListingFrame:IsVisible())
            ToggleGroupFinderFrame()
            assert(not LFGParentFrame:IsShown())
            A_Admin.SetPremadeGroupFinderStyle(Enum.PremadeGroupFinderStyle.Disabled)
            assert(not C_LFGInfo.IsGroupFinderEnabled())
            ToggleGroupFinderFrame()
            assert(not LFGParentFrame:IsShown())
            A_Admin.SetGameRule('PremadeGroupFinderStyle', Enum.PremadeGroupFinderStyle.Vanilla)
            assert(C_LFGList.GetPremadeGroupFinderStyle() == Enum.PremadeGroupFinderStyle.Vanilla)
            SetLookingForGroupUIAvailable(C_LFGInfo.IsGroupFinderEnabled())
            ToggleGroupFinderFrame()
            assert(LFGParentFrame:IsVisible() and LFGListingFrame:IsVisible())
            "#,
        )
        .unwrap();
    });
}

#[test]
fn listing_categories_and_level_brackets_follow_camelot_activity_rows() {
    let env = common::forever_game_env();
    env.exec(
        r#"
        SetCVar('disableSuggestedLevelActivityFilter', false)
        ToggleGroupFinderFrame()
        local view = LFGListingFrame.CategoryView
        assert(view:IsVisible())
        local function visibleAt(level)
            A_Admin.SetPlayerLevel(level)
            LFGListingCategorySelection_UpdateCategoryButtons(view)
            local visible = {}
            for _, button in ipairs(view.CategoryButtons) do
                if button:IsVisible() then visible[button.categoryID] = button.Label:GetText() end
            end
            return visible
        end
        local low = visibleAt(20)
        assert(low[2] == 'Dungeons' and low[116] == 'Quests & Zones')
        assert(low[118] == 'Battlegrounds' and low[120] == 'Custom' and not low[114])
        assert(tContains(LFGUtil_GetFilteredActivities(2), 799)) -- Deadmines
        local high = visibleAt(60)
        assert(high[2] == 'Dungeons' and high[114] == 'Raids')
        assert(not tContains(LFGUtil_GetFilteredActivities(2), 799))
        assert(tContains(LFGUtil_GetFilteredActivities(2), 797)) -- Scholomance
    "#,
    )
    .unwrap();
}

#[test]
fn listing_category_buttons_fit_the_original_category_view() {
    let env = common::forever_game_env();
    env.exec(r#"
        A_Admin.SetPlayerLevel(20)
        SetCVar('disableSuggestedLevelActivityFilter', false)
        ToggleGroupFinderFrame()
        local view = LFGListingFrame.CategoryView
        assert(view:IsVisible(), "original category view is not visible")
        local seen, previousBottom = {}, nil
        for _, button in ipairs(view.CategoryButtons) do
            if button:IsVisible() then
                button:Layout()
                local name = C_LFGList.GetLfgCategoryInfo(button.categoryID).name
                assert(button.Label:GetText() == name and button.Label:IsVisible(), name)
                -- Clean-room 227: Cover fills the button. The hover art, 418x67, sizes it.
                assert(math.abs(button:GetWidth() - 418) < 0.5, name .. button:GetWidth())
                assert(math.abs(button:GetHeight() - 67) < 0.5, name .. button:GetHeight())
                assert(button.Cover:GetNumPoints() == 2, name)
                assert(button:GetTop() <= view:GetTop() and button:GetBottom() >= view:GetBottom(), name)
                if previousBottom then assert(button:GetTop() <= previousBottom, name) end
                seen[name] = true
                previousBottom = button:GetBottom()
            end
        end
        assert(seen.Dungeons and seen.Battlegrounds, "level-20 categories not populated")
    "#).unwrap();
}

#[test]
fn solo_role_buttons_follow_saved_roles_and_role_updates() {
    with_vanilla_style(|env| {
        let startup: String = env.eval(SOLO_ROLE_STATE).unwrap();
        assert_eq!(startup, "true,false,true,true,false,true");
        env.exec("C_LFGListRoles.SetRoles({ tank = false, healer = true, dps = false })")
            .unwrap();
        let updated: String = env.eval(SOLO_ROLE_STATE).unwrap();
        assert_eq!(updated, "false,true,false,false,true,false");
        let saved: String = env
            .eval("local r = C_LFGListRoles.GetSavedRoles() return tostring(r.tank)..tostring(r.healer)")
            .unwrap();
        assert_eq!(saved, "falsetrue");
    });
}

const SELECT_CATEGORY: &str = r#"
    local activityID = C_LFGList.GetAvailableActivities()[1]
    LFGListingFrame:SetCategorySelection(C_LFGList.GetActivityInfoTable(activityID).categoryID)
"#;

const CREATE_WITH_COMMENT: &str = r#"
    local comment = LFGListingFrame.ActivityView.Comment.EditBox
    local activityID = C_LFGList.GetAvailableActivities()[1]
    assert(C_LFGList.CreateListing({ activityIDs = { activityID } }))
    local entryComment = C_LFGList.GetActiveEntryInfo().comment
    C_LFGList.ClearCreationTextFields()
    return entryComment, comment:GetText()
"#;

#[test]
fn creation_fields_clear_and_reload_from_the_active_entry() {
    with_vanilla_style(|env| {
        // Only a player with an authenticator can type a comment.
        env.exec("A_Admin.SetLfgAuthentication(true)").unwrap();
        env.exec(SELECT_CATEGORY).unwrap();
        let comment = "LFGListingFrame.ActivityView.Comment.EditBox";
        common::type_into_editbox(env, comment, "Weekly run, chill");
        let (entry_comment, cleared): (String, String) = env.eval(CREATE_WITH_COMMENT).unwrap();
        assert_eq!(entry_comment, "Weekly run, chill");
        assert_eq!(cleared, "");
        // LFG_LIST_ACTIVE_ENTRY_UPDATE -> LoadActiveEntry -> CopyActiveEntryInfoToCreationFields.
        env.process_timers().expect("tick timers");
        let reloaded: String = env
            .eval("return LFGListingFrame.ActivityView.Comment.EditBox:GetText()")
            .unwrap();
        assert_eq!(reloaded, "Weekly run, chill");
    });
}

const MEMBER_ROWS: &str = r#"
    A_Admin.SetPremadeListingMembers(1, {
        { name = "Brakka", level = 60, className = "Warrior", classFilename = "WARRIOR",
          assignedRole = "TANK", lfgRoles = { tank = true, healer = false, dps = true },
          isLeader = false },
        { name = "Selwyn", level = 58, className = "Priest", classFilename = "PRIEST",
          assignedRole = "HEALER", lfgRoles = { tank = false, healer = true, dps = false },
          isLeader = true },
    })
    C_LFGList.Search(C_LFGList.GetAvailableCategories()[1])
    local leader = C_LFGList.GetSearchResultLeaderInfo(1)
    local first = C_LFGList.GetSearchResultPlayerInfo(1, 1)
    return leader.name, leader.level, leader.lfgRoles.healer, first.classFilename,
        first.assignedRole, C_LFGList.GetSearchResultPlayerInfo(1, 3) == nil,
        C_LFGList.GetSearchResultLeaderInfo(2).name == C_LFGList.GetSearchResultInfo(2).leaderName
"#;

#[test]
fn search_result_member_rows_publish_supplied_members() {
    with_vanilla_style(|env| {
        let rows: (String, i32, bool, String, String, bool, bool) = env.eval(MEMBER_ROWS).unwrap();
        assert_eq!(
            rows,
            (
                "Selwyn".into(),
                58,
                true,
                "WARRIOR".into(),
                "TANK".into(),
                true,
                true
            )
        );
    });
}

const WHO_SORT: &str = r#"
    local function first() return C_FriendList.GetWhoInfo(1).fullName end
    C_FriendList.SortWho("name", false)
    local descending = first()
    C_FriendList.SortWho("name")
    local toggled = first()
    local badOrigin = pcall(C_FriendList.SendWho, "Alyth", "chat")
    C_FriendList.SendWho("Alyth", Enum.SocialWhoOrigin.Social, { classIDs = {}, raceIDs = {}, uiMapIDs = {} })
    return descending, toggled, badOrigin
"#;

#[test]
fn who_sort_orders_results_and_send_who_validates_origin() {
    with_vanilla_style(|env| {
        let (descending, toggled, bad_origin): (String, String, bool) = env.eval(WHO_SORT).unwrap();
        assert_eq!(
            (descending.as_str(), toggled.as_str()),
            ("Brennor", "Alyth")
        );
        assert!(!bad_origin, "a string origin must be rejected");
    });
}

const NAV_AND_LOCKS: &str = r#"
    local valid = C_Map.IsMapValidForNavBarDropdown
    local before = C_RaidLocks.GetRedirectedDifficultyID(533, 3)
    A_Admin.SetRaidDifficultyRedirects({ { mapID = 533, difficultyID = 3, redirectedDifficultyID = 9 } })
    -- Exact 70707 UiMap rows: continent, zone, world, battleground, absent.
    return valid(1415), valid(1436), valid(947), valid(1459), valid(999999), before,
        C_RaidLocks.GetRedirectedDifficultyID(533, 3), C_RaidLocks.GetRedirectedDifficultyID(533, 4)
"#;

#[test]
fn nav_bar_dropdown_maps_and_supplied_difficulty_redirects() {
    with_vanilla_style(|env| {
        type Row = (bool, bool, bool, bool, bool, i32, i32, i32);
        let row: Row = env.eval(NAV_AND_LOCKS).unwrap();
        assert_eq!(row, (true, true, false, false, false, 3, 9, 4));
    });
}

#[test]
fn forever_expansion_for_level_reads_pinned_caps() {
    let env = common::forever_game_env();
    env.exec(
        r#"
        assert(GetExpansionForLevel(20) == LE_EXPANSION_CLASSIC)
        assert(GetExpansionForLevel(60) == LE_EXPANSION_CLASSIC)
        assert(select('#', GetExpansionForLevel(68)) == 0)
        assert(select('#', GetExpansionForLevel(0)) == 0)
    "#,
    )
    .unwrap();
}

/// Forever publishes the queue and applicant names of Retail; without a queue, a group or an
/// applicant each query has its empty answer.
#[test]
fn forever_group_finder_queries_are_empty_at_rest() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local lfg = C_LFGList
            assert(GetLFGBootProposal() == false)
            assert(not GetLFGReadyCheckUpdate())
            assert(not IsAllowedToUserTeleport() and not IsLFGComplete())
            assert(select('#', GetPartyLFGBackfillInfo()) == 0)
            assert(select('#', GetLFGDungeonRewardInfo(1, 1)) == 0)
            -- Without a listing the client has no applicant list.
            assert(select('#', lfg.GetApplicants()) == 0 and lfg.GetNumPendingApplicantMembers() == 0)
            assert(not lfg.IsCurrentlyApplying())
            assert(lfg.GetRoleCheckInfo() == false)
            assert(lfg.IsCensoredActiveEntryUnresolved() == false)
            -- Wailing Caverns has no queue flag; dungeon 999999 does not exist.
            assert(C_LFGInfo.AreCrossFactionGroupQueuesAllowed(1))
            assert(C_LFGInfo.DoesCrossFactionQueueRequireFullPremade(1))
            assert(not C_LFGInfo.AreCrossFactionGroupQueuesAllowed(999999))
            "#,
        )
        .unwrap();
}

/// The applicant and role check inputs of the host answer as on Retail.
#[test]
fn forever_applicant_and_role_check_inputs_reach_the_queries() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local lfg = C_LFGList
            A_Admin.SetLfgApplicants([=[[{"applicantID":41,"displayOrderID":1,"applicationStatus":"applied","members":[
                {"name":"Aster","class":"PALADIN","localizedClass":"Paladin","level":60,"itemLevel":60,"tank":true,"assignedRole":"TANK"}]}]]=])
            assert(lfg.GetApplicants()[1] == 41)
            assert(lfg.GetApplicantMemberInfo(41, 1) == 'Aster')
            lfg.InviteApplicant(41)
            assert(lfg.GetApplicantInfo(41).pendingApplicationStatus == 'invited')
            A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD, 1, 5, 5, false)
            assert(GetLFGRoleUpdate())
            CompleteLFGRoleCheck(true)
            assert(not GetLFGRoleUpdate())
            "#,
        )
        .unwrap();
}
