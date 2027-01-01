#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-retail")]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(feature = "client-retail")]
#[test]
fn original_scoreboard_projects_rows_columns_and_team_filters() {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_PVPMatch"])
        .exec(SCOREBOARD)
        .unwrap();
}

#[cfg(feature = "client-retail")]
const SCOREBOARD: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetInstanceInfo('Warsong Gulch','pvp',1,10)
    A_Admin.SetPvPMatch({brawl=false,soloShuffle=false,factional=true})
    local board = PVPMatchScoreboard
    local function hasText(frame, expected)
        for _, region in ipairs({frame:GetRegions()}) do
            if region:IsObjectType('FontString') and region:IsVisible() and region:GetText() == expected then return true end
        end
        for _, child in ipairs({frame:GetChildren()}) do
            if hasText(child, expected) then return true end
        end
        return false
    end
    local function headers(deaths, honorable, stat, rated)
        assert(hasText(board.ScrollCategories, DEATHS) == deaths)
        assert(hasText(board.ScrollCategories, SCORE_HONORABLE_KILLS) == honorable)
        assert(hasText(board.ScrollCategories, stat))
        assert(hasText(board.ScrollCategories, BATTLEGROUND_NEW_RATING) == rated)
    end
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"arenaFaction":1,"teams":[{"name":"Horde","size":1},{"name":"Alliance","size":2}],"scores":[{"name":"Scout One","faction":1,"classToken":"MAGE","killingBlows":3,"damageDone":203}],"showDeaths":true,"affectsRating":true,"statColumns":[{"pvpStatID":123,"columnHeaderID":8,"orderIndex":1,"name":"Flags captured","tooltipTitle":"Flags","tooltip":"Captured flags"}]}]])
    board:BeginShow()
    assert(board:IsShown())
    board:OnUpdate()
    assert(board.Tab2:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_ALLIANCE, 2))
    assert(board.Tab3:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_HORDE, 1))
    assert(board.ScrollBox:GetDataProvider():GetSize() == 1 and hasText(board.ScrollBox, 'Scout One'))
    headers(true, false, 'Flags captured', true)
    board:ShutdownPrivate()
    LeaveBattlefield()
    A_Admin.AdvanceTime(5)
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"arenaFaction":0,"teams":[{"name":"Horde","size":4},{"name":"Alliance","size":5}],"scores":[{"name":"Scout Two","faction":0,"classToken":"WARRIOR","killingBlows":8,"damageDone":725},{"name":"Scout Three","faction":1,"classToken":"MAGE","killingBlows":5,"damageDone":490}],"showHonorableKills":true,"affectsRating":false,"statColumns":[{"pvpStatID":345,"columnHeaderID":9,"orderIndex":1,"name":"Bases defended","tooltipTitle":"Bases","tooltip":"Defended bases"}]}]])
    board:BeginShow()
    board:OnUpdate()
    assert(board.Tab2:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_ALLIANCE, 5))
    assert(board.Tab3:GetText() == PVP_TAB_FILTER_COUNTED:format(FACTION_HORDE, 4))
    assert(board.ScrollBox:GetDataProvider():GetSize() == 2 and hasText(board.ScrollBox, 'Scout Two'))
    assert(not hasText(board.ScrollBox, 'Scout One'))
    headers(false, true, 'Bases defended', false)
    board.Tab2:Click('LeftButton')
    assert(board.ScrollBox:GetDataProvider():GetSize() == 1 and hasText(board.ScrollBox, 'Scout Three'))
    assert(GetBattlefieldArenaFaction() == 0)
    A_Admin.SetPvPMatch({brawl=true,soloShuffle=false,factional=true})
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"soloRbg":true,"affectsRating":true,"arenaFaction":1,"teams":[{},{}]}]])
    assert(C_PvP.IsBrawlSoloRBG() and not C_PvP.IsBrawlSoloShuffle())
    assert(not PVPMatchUtil.ModeUsesPvpRatingTiers())
    assert(GetBattlefieldArenaFaction() == 1)
    A_Admin.SetPvPMatch({brawl=true,soloShuffle=true,factional=false})
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"arenaSkirmish":true,"teams":[{},{}]}]])
    assert(C_PvP.IsBrawlSoloShuffle() and not C_PvP.IsBrawlSoloRBG() and IsArenaSkirmish())
    assert(not PVPMatchUtil.ModeUsesPvpRatingTiers())
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"arenaSkirmish":false,"teams":[{},{}]}]])
    assert(not IsArenaSkirmish())
    assert(not C_PvP.IsRatedMap(), "a brawl is not rated")
    A_Admin.SetPvPMatch({brawl=false,soloShuffle=false,factional=false})
    A_Admin.SetInstanceInfo('Nagrand Arena','arena',0,10)
    A_Admin.SetBattlefieldArena(true, true)
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"affectsRating":true,"teams":[{"ratingMMR":1834},{}]}]])
    assert(C_PvP.IsRatedArena() and not C_PvP.IsRatedSoloShuffle() and C_PvP.IsMatchConsideredArena())
    assert(not C_PvP.IsRatedBattleground() and PVPMatchUtil.ModeUsesPvpRatingTiers())
    local line = board:CreateFontString(nil, "OVERLAY", "GameFontNormal")
    PVPMatchUtil.UpdateMatchmakingText(line)
    assert(line:GetText():find("1,834", 1, true), tostring(line:GetText()))
    A_Admin.SetPvPMatch({brawl=false,soloShuffle=true,factional=false})
    assert(C_PvP.IsRatedSoloShuffle())
    A_Admin.SetBattlefieldArena(false, false)
    A_Admin.SetInstanceInfo('Warsong Gulch','pvp',1,10)
    A_Admin.SetInInstance(true)
    A_Admin.SetBattlefieldScoreboard([[{"stage":3,"affectsRating":true,"soloRbg":true,"teams":[{},{}]}]])
    assert(C_PvP.IsSoloRBG() and C_PvP.IsRatedSoloRBG() and not C_PvP.IsRatedMap())
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_match_rating_frame_resolves_player_guid_and_personal_tier() {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_PVPMatch"])
        .exec(RATING)
        .unwrap();
}

#[cfg(feature = "client-retail")]
const RATING: &str = r#"
    A_Admin.SetInstanceInfo('Warsong Gulch','pvp',1,10)
    A_Admin.SetRatedPvpSeason([[{"tiers":{"51":{"bracket":1,"name":"Tier A","descendRating":100,"ascendRating":200,"descendTier":0,"ascendTier":52,"pvpTierEnum":3,"tierIconId":131},"52":{"bracket":1,"name":"Tier B","descendRating":200,"ascendRating":300,"descendTier":51,"ascendTier":0,"pvpTierEnum":4,"tierIconId":132}}}]])
    local result = PVPMatchResults
    local guid = GetPlayerGuid()
    local function setup(rating, delta, tier, name, faction)
        local json = ('{"stage":5,"arenaFaction":%d,"teams":[{"ratingMMR":1400},{"ratingMMR":1700}],"scores":[{"guid":"Player-0-ABCDEF12","rating":1234},{"guid":"%s","rating":%d,"ratingChange":%d}],"personalRatedInfo":{"tier":%d,"personalRating":%d}}'):format(faction,guid,rating,delta,tier,rating+delta)
        A_Admin.SetBattlefieldScoreboard(json)
        result:InitRatingFrame()
        assert(result.ratingFrame:IsShown())
        assert(result.ratingButton.rating == rating and result.ratingButton.ratingNew == rating+delta)
        assert(result.ratingButton.tierInfo.name == name)
        assert(result.ratingText:GetText() == PVP_RATING_CHANGE:format(FormatValueWithSign(delta)))
    end
    setup(1500, 27, 51, 'Tier A', 0)
    setup(1850, -19, 52, 'Tier B', 1)
    assert(C_PvP.GetScoreInfoByPlayerGuid('Player-0-ABCDEF12').rating == 1234)
    assert(C_PvP.GetScoreInfoByPlayerGuid('Player-0-FFFFFFFF') == nil)
    A_Admin.SetBattlefieldScoreboard([[{"stage":5,"teams":[{},{}]}]])
    assert(C_PvP.GetPVPActiveMatchPersonalRatedInfo() == nil)
    A_Admin.SetBattlefieldScoreboard(([[{"stage":3,"scores":[{"guid":"%s","name":"Player","faction":1,"honorLevel":17,"rating":1900,"stats":[{"pvpStatID":123,"pvpStatValue":9,"name":"Flags"}]}]}]]):format(guid))
    local score = C_PvP.GetScoreInfo(1)
    assert(not issecretvalue(score.name) and not issecretvalue(score.faction))
    assert(issecretvalue(score.guid) and issecretvalue(score.rating) and issecretvalue(score.honorLevel))
    assert(not issecretvalue(score.stats[1].pvpStatID) and issecretvalue(score.stats[1].pvpStatValue))
    assert(issecretvalue(C_PvP.GetScoreInfoByPlayerGuid(guid).rating))
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_scoreboard_guid_and_personal_rating_use_replaced_snapshot() {
    crate::common::forever_game_env().exec(r#"
        A_Admin.SetBattlefieldScoreboard([[{"stage":5,"scores":[{"guid":"Player-0-00000001","rating":1500}],"personalRatedInfo":{"personalRating":1527,"tier":51}}]])
        assert(C_PvP.GetScoreInfoByPlayerGuid('Player-0-00000001').rating == 1500)
        assert(C_PvP.GetPVPActiveMatchPersonalRatedInfo().personalRating == 1527)
        A_Admin.SetBattlefieldScoreboard([[{"stage":5,"scores":[{"guid":"Player-0-00000002","rating":1850}],"personalRatedInfo":{"personalRating":1831,"tier":52}}]])
        assert(C_PvP.GetScoreInfoByPlayerGuid('Player-0-00000001') == nil)
        assert(C_PvP.GetScoreInfoByPlayerGuid('Player-0-00000002').rating == 1850)
        assert(C_PvP.GetPVPActiveMatchPersonalRatedInfo().personalRating == 1831)
    "#).unwrap();
}
