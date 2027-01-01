//! Integration tests for `src/lua_api/globals/guild_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── IsInGuild ─────────────────────────────────────────────────────────────────

#[test]
fn is_in_guild_true_when_guild_name_is_seeded() {
    let env = env();
    env.state().borrow_mut().world.guild_name = Some("Heroes of Azeroth".into());
    assert!(env.state().borrow().world.guild_name.is_some());
    let b: bool = env.eval("return IsInGuild()").unwrap();
    assert!(b);
}

#[test]
fn is_in_guild_false_after_clearing_guild_name() {
    let env = env();
    env.state().borrow_mut().world.guild_name = None;
    let b: bool = env.eval("return IsInGuild()").unwrap();
    assert!(!b);
}

#[test]
fn can_guild_invite_tracks_guild_membership() {
    let env = env();
    env.state().borrow_mut().world.guild_name = Some("Heroes of Azeroth".into());
    let seeded: bool = env.eval("return CanGuildInvite()").unwrap();
    assert!(seeded);
    env.state().borrow_mut().world.guild_name = None;
    let cleared: bool = env.eval("return CanGuildInvite()").unwrap();
    assert!(!cleared);
}

#[test]
fn guild_edit_permissions_track_officer_status() {
    use wow_ui_sim::lua_api::state::GuildRank;

    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.player.present = true;
        state.world.guild_name = Some("Heroes of Azeroth".into());
        state.world.guild_id = 73;
        state.world.guild_player_rank = 0;
        state.world.guild_ranks = vec![GuildRank {
            name: "Member".into(),
            flags: vec![false; 17],
        }];
    }
    let (seeded_motd, seeded_info): (bool, bool) = env
        .eval("return CanEditMOTD(), CanEditGuildInfo() ~= nil")
        .unwrap();
    assert!(!seeded_motd, "seeded member rank cannot edit the MOTD");
    assert!(!seeded_info, "seeded member rank cannot edit guild info");

    {
        let mut state = env.state().borrow_mut();
        state.world.guild_is_officer = true;
        // Wrath reads stored right13, not the simulator's officer shortcut.
        state.world.guild_ranks[0].flags[12] = true;
    }
    let (officer_motd, officer_info): (bool, bool) = env
        .eval("return CanEditMOTD(), CanEditGuildInfo() ~= nil")
        .unwrap();
    assert!(officer_motd);
    assert!(officer_info);
}

#[test]
fn is_guild_leader_defaults_false() {
    let env = env();
    // Seeded world places "Uther" (rank 1) as the first guild member, so
    // clear the roster first to assert the "no guild leader" path.
    env.state().borrow_mut().world.guild_members.clear();
    let leader: bool = env.eval("return IsGuildLeader()").unwrap();
    assert!(!leader);
}

#[test]
fn guild_recipe_queries_have_safe_defaults() {
    let env = env();
    let can_view: bool = env
        .eval(
            r#"
            local answers = 0
            local frame = CreateFrame('Frame')
            frame:RegisterEvent('GUILD_TRADESKILL_UPDATE')
            frame:SetScript('OnEvent', function() answers = answers + 1 end)
            QueryGuildRecipes()
            assert(answers == (IsInGuild() and 1 or 0))
            return CanViewGuildRecipes(0)
            "#,
        )
        .unwrap();
    assert!(!can_view);
}

#[test]
fn guild_news_queries_have_empty_safe_defaults() {
    let env = env();
    let (ok, count, info_is_nil): (bool, i32, bool) = env
        .eval(
            r#"
            local ok = pcall(function()
                QueryGuildNews()
                GuildNewsSort(0)
            end)
            return ok, GetNumGuildNews(), C_GuildInfo.GetGuildNewsInfo(1) == nil
            "#,
        )
        .unwrap();
    assert!(ok);
    assert_eq!(count, 0);
    assert!(info_is_nil);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn query_guild_news_drops_requests_until_fifteen_minutes() {
    let env = env();
    let events: i32 = env
        .eval(
            r#"
            A_Admin.SetManualClock(1)
            local count = 0
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('GUILD_NEWS_UPDATE')
            listener:SetScript('OnEvent', function() count = count + 1 end)
            QueryGuildNews()
            QueryGuildNews()
            A_Admin.AdvanceTime(899)
            QueryGuildNews()
            A_Admin.AdvanceTime(1)
            QueryGuildNews()
            return count
            "#,
        )
        .unwrap();
    assert_eq!(events, 2);
}

// ── CanReplaceGuildMaster ─────────────────────────────────────────────────────

#[test]
fn can_replace_guild_master_defaults_false() {
    let env = env();
    let b: bool = env.eval("return CanReplaceGuildMaster()").unwrap();
    assert!(!b);
}

#[test]
fn can_replace_guild_master_reads_flag() {
    let env = env();
    env.state().borrow_mut().can_replace_guild_master = true;
    let b: bool = env.eval("return CanReplaceGuildMaster()").unwrap();
    assert!(b);
}

// ── GetAutoDeclineGuildInvites ────────────────────────────────────────────────

#[test]
fn get_auto_decline_guild_invites_defaults_false() {
    let env = env();
    let b: bool = env.eval("return GetAutoDeclineGuildInvites()").unwrap();
    assert!(!b);
}

#[test]
fn get_auto_decline_guild_invites_reads_flag() {
    let env = env();
    env.state().borrow_mut().auto_decline_guild_invites = true;
    let b: bool = env.eval("return GetAutoDeclineGuildInvites()").unwrap();
    assert!(b);
}

// ── GetGuildRosterShowOffline ─────────────────────────────────────────────────

#[test]
fn get_guild_roster_show_offline_defaults_true() {
    let env = env();
    let b: bool = env.eval("return GetGuildRosterShowOffline()").unwrap();
    assert!(b, "retail defaults show-offline to true");
}

#[test]
fn get_guild_roster_show_offline_toggles_off() {
    let env = env();
    env.state().borrow_mut().guild_roster_show_offline = false;
    let b: bool = env.eval("return GetGuildRosterShowOffline()").unwrap();
    assert!(!b);
}

// ── GetNumGuildMembers / GetGuildRosterSize ───────────────────────────────────

/// Clean-room 98: Retail and Forever return two counts.
const MEMBER_COUNTS: i32 = if cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)) {
    2
} else {
    3
};

#[test]
fn get_num_guild_members_returns_zero_when_roster_empty() {
    let env = env();
    env.state().borrow_mut().world.guild_members.clear();
    let (total, online): (i32, i32) = env.eval("return GetNumGuildMembers()").unwrap();
    assert_eq!(total, 0, "cleared roster has no entries");
    assert_eq!(online, 0);
}

#[test]
fn get_num_guild_members_counts_roster() {
    use wow_ui_sim::lua_api::state::GuildMember;
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.world.guild_members = vec![
            GuildMember {
                name: "Alpha".into(),
                guid: None,
                rank_index: 1,
                online: true,
                offline_hours: 0,
            },
            GuildMember {
                name: "Beta".into(),
                guid: None,
                rank_index: 2,
                online: false,
                offline_hours: 0,
            },
        ];
    }
    let (total, online): (i32, i32) = env.eval("return GetNumGuildMembers()").unwrap();
    assert_eq!(total, 2);
    assert_eq!(online, 1, "only online roster entries count as online");
    let returned: i32 = env
        .eval("return select('#', GetNumGuildMembers())")
        .unwrap();
    assert_eq!(returned, MEMBER_COUNTS);
    let past_the_end: bool = env.eval("return GetGuildRosterInfo(3) == nil").unwrap();
    assert!(past_the_end, "the first count bounds the roster index");
}

#[test]
fn seeded_guild_roster_has_one_online_and_one_offline_member() {
    use wow_ui_sim::lua_api::state::GuildMember;

    let env = env();
    env.state().borrow_mut().world.guild_members = vec![
        GuildMember {
            name: "Uther".into(),
            guid: None,
            rank_index: 1,
            online: true,
            offline_hours: 0,
        },
        GuildMember {
            name: "Jaina".into(),
            guid: None,
            rank_index: 2,
            online: false,
            offline_hours: 0,
        },
    ];
    let (total, online, first_online, second_online): (i32, i32, bool, bool) = env
        .eval(
            r#"
            local total, online = GetNumGuildMembers()
            local _, _, _, _, _, _, _, _, firstOnline = GetGuildRosterInfo(1)
            local _, _, _, _, _, _, _, _, secondOnline = GetGuildRosterInfo(2)
            return total, online, firstOnline, secondOnline
            "#,
        )
        .unwrap();

    assert_eq!(total, 2);
    assert_eq!(online, 1);
    assert!(first_online);
    assert!(!second_online);
}

#[test]
#[cfg(not(modern_retail_api))]
fn get_guild_roster_size_returns_total_count() {
    use wow_ui_sim::lua_api::state::GuildMember;
    let env = env();
    env.state().borrow_mut().world.guild_members = vec![GuildMember {
        name: "Solo".into(),
        guid: None,
        rank_index: 1,
        online: true,
        offline_hours: 0,
    }];
    let n: i32 = env.eval("return GetGuildRosterSize()").unwrap();
    assert_eq!(n, 1);
}

// ── C_GuildInfo.GetMOTD ────────────────────────────────────────────────────────

#[test]
fn get_guild_roster_motd_defaults_empty() {
    let env = env();
    // Seeded world ships a non-empty MOTD; clear it to assert the "no MOTD" path.
    env.state().borrow_mut().world.guild_motd.clear();
    let motd: String = env.eval("return C_GuildInfo.GetMOTD()").unwrap();
    assert!(motd.is_empty());
}

#[test]
fn get_guild_roster_motd_reads_state() {
    let env = env();
    env.state().borrow_mut().world.guild_motd = "Raid Tuesday 9pm".into();
    let motd: String = env.eval("return C_GuildInfo.GetMOTD()").unwrap();
    assert_eq!(motd, "Raid Tuesday 9pm");
}

// ── GetGuildRosterInfo ────────────────────────────────────────────────────────

#[test]
fn get_guild_roster_info_returns_nil_for_out_of_range_index() {
    let env = env();
    let name: Option<String> = env.eval("return (GetGuildRosterInfo(99))").unwrap();
    assert_eq!(name, None);
}

#[test]
fn get_guild_roster_info_synthesises_row_from_member_and_rank() {
    use wow_ui_sim::lua_api::state::{GuildMember, GuildRank};
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.world.guild_ranks = vec![
            GuildRank {
                name: "Guild Master".into(),
                flags: vec![],
            },
            GuildRank {
                name: "Officer".into(),
                flags: vec![],
            },
            GuildRank {
                name: "Veteran".into(),
                flags: vec![],
            },
        ];
        st.world.guild_members = vec![GuildMember {
            name: "Alpha".into(),
            guid: None,
            rank_index: 2,
            online: true,
            offline_hours: 0,
        }];
        st.player.level = 80;
        st.player.class_index = 2; // Paladin
    }

    let (name, rank_name, rank_index, level, class, online, class_file): (
        String,
        String,
        i32,
        i32,
        String,
        bool,
        String,
    ) = env
        .eval(
            r#"
            local name, rankName, rankIndex, level, class,
                  _zone, _note, _officer, online, _status, classFile
                = GetGuildRosterInfo(1)
            return name, rankName, rankIndex, level, class, online, classFile
            "#,
        )
        .unwrap();

    assert_eq!(name, "Alpha");
    assert_eq!(rank_name, "Officer");
    assert_eq!(rank_index, 1, "retail exposes 0-based rankIndex");
    assert_eq!(level, 80);
    assert_eq!(class, "Paladin");
    assert!(online);
    assert_eq!(class_file, "PALADIN");
}

#[test]
fn get_guild_roster_info_reports_offline_member() {
    use wow_ui_sim::lua_api::state::GuildMember;
    let env = env();
    env.state().borrow_mut().world.guild_members = vec![GuildMember {
        name: "Offline".into(),
        guid: None,
        rank_index: 1,
        online: false,
        offline_hours: 0,
    }];

    let online: bool = env
        .eval(
            r#"
            local _, _, _, _, _, _, _, _, online = GetGuildRosterInfo(1)
            return online
            "#,
        )
        .unwrap();

    assert!(!online);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_line_without_guild_recipes_opens_no_window() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("TRADE_SKILL_SHOW")
        frame:SetScript("OnEvent", function() error("no recipes, no window") end)
        assert(not CanViewGuildRecipes(164) and select("#", ViewGuildRecipes(164)) == 0)
        assert(not pcall(ViewGuildRecipes))
        A_Admin.SetGuildRecipeLine(164, true)
        assert(CanViewGuildRecipes(164) and not CanViewGuildRecipes(171))
        "##,
    )
    .unwrap();
}

/// Lua ranks are zero-based: 0 is the guild master.
#[test]
fn guild_info_gives_the_index_of_the_own_rank() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetGuildRanks({{name = "Leader", flags = {}}, {name = "Officer", flags = {}},
            {name = "Member", flags = {}}})
        for index, rank in ipairs({"Leader", "Officer", "Member"}) do
            A_Admin.SetGuildInfo("Vault Keepers", rank, 1)
            local _, name, rankIndex = GetGuildInfo("player")
            assert(name == rank and rankIndex == index - 1, rank .. " " .. tostring(rankIndex))
        end
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn shipped_guild_has_one_master_and_the_player_is_a_member() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local expected = {{"Member", 2}, {"Guild Leader", 0}, {"Officer", 1}, {"Member", 2}}
        for row, rank in ipairs(expected) do
            local name, rankName, rankIndex = GetGuildRosterInfo(row)
            assert(rankName == rank[1] and rankIndex == rank[2], name .. " " .. rankName)
        end
        assert(select(3, GetGuildInfo("player")) == 2 and not IsGuildLeader())
        "#,
    )
    .unwrap();
}
