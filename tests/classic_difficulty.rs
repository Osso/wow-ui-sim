//! Difficulty selection of Mists, Era and Anniversary: `docs/specs/classic-difficulty.md`.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Records the system lines in `lines` and counts `PLAYER_DIFFICULTY_CHANGED` in `changes`.
const OBSERVER: &str = r#"
    lines, changes = {}, 0
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("CHAT_MSG_SYSTEM")
    observer:RegisterEvent("PLAYER_DIFFICULTY_CHANGED")
    observer:SetScript("OnEvent", function(_, event, text)
        if event == "CHAT_MSG_SYSTEM" then
            table.insert(lines, text)
        else
            changes = changes + 1
        end
    end)
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(OBSERVER).unwrap();
    env
}

#[test]
fn new_character_has_the_default_rows() {
    let selected: (i32, i32, i32) = env()
        .eval("return GetDungeonDifficultyID(), GetRaidDifficultyID(), GetLegacyRaidDifficultyID()")
        .unwrap();
    let raid = if cfg!(feature = "client-era") { 0 } else { 4 };
    assert_eq!(selected, (1, raid, 0));
}

#[test]
fn normal_dungeon_info_has_eleven_values() {
    env()
        .exec(
            r#"
            local info = { GetDifficultyInfo(1) }
            assert(select('#', GetDifficultyInfo(1)) == 11)
            assert(info[1] == "Normal" and info[2] == "party" and info[7] == nil)
            for index = 3, 6 do assert(info[index] == false, index) end
            assert(info[8] == false and info[9] == 5 and info[10] == 5 and info[11] == true)
            "#,
        )
        .unwrap();
}

#[test]
fn base_difficulty_maps_only_233() {
    let mapped: (i32, i32) = env()
        .eval("return GetBaseDifficultyID(233), GetBaseDifficultyID(5)")
        .unwrap();
    assert_eq!(mapped, (16, 5));
}

#[test]
fn unselectable_and_unknown_requests_do_nothing() {
    env()
        .exec(
            r#"
            SetDungeonDifficultyID(9)
            SetDungeonDifficultyID(999)
            SetRaidDifficultyID(1)
            SetLegacyRaidDifficultyID(9)
            assert(GetDungeonDifficultyID() == 1 and GetLegacyRaidDifficultyID() == 0)
            assert(#lines == 0 and changes == 0)
            assert(not pcall(SetDungeonDifficultyID), "a missing argument is an error")
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-mists", feature = "client-anniversary"))]
#[test]
fn dungeon_change_prints_one_line_and_no_event() {
    env()
        .exec(
            r#"
            SetDungeonDifficultyID(2)
            SetDungeonDifficultyID(2)
            assert(GetDungeonDifficultyID() == 2)
            assert(#lines == 1 and lines[1] == ERR_DUNGEON_DIFFICULTY_CHANGED_S:format("Heroic"))
            assert(changes == 0)
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn raid_and_legacy_raid_are_separate_selections() {
    env()
        .exec(
            r#"
            SetRaidDifficultyID(5)
            assert(GetRaidDifficultyID() == 5 and GetLegacyRaidDifficultyID() == 0)
            assert(#lines == 1)
            assert(lines[1] == ERR_RAID_DIFFICULTY_CHANGED_S:format((GetDifficultyInfo(5))))
            SetLegacyRaidDifficultyID(3)
            assert(GetRaidDifficultyID() == 5 and GetLegacyRaidDifficultyID() == 3)
            assert(#lines == 1, "a legacy change prints no line")
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_rows_name_challenge_mode_and_raid_toggles() {
    env()
        .exec(
            r#"
            assert(select(4, GetDifficultyInfo(8)) == true)
            assert(select(8, GetDifficultyInfo(7)) == true)
            assert(select(8, GetDifficultyInfo(14)) == false)
            local name, kind, heroic = GetDifficultyInfo(5)
            assert(name == "10 Player (Heroic)" and kind == "raid" and heroic == true)
            assert(select(7, GetDifficultyInfo(5)) == 3)
            for id, selectable in pairs({ [1] = true, [6] = true, [7] = false, [237] = true }) do
                assert(select(11, GetDifficultyInfo(id)) == selectable, id)
            end
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-mists", feature = "client-anniversary"))]
#[test]
fn a_member_who_is_not_the_leader_gets_only_a_chat_line() {
    env()
        .exec(
            r#"
            A_Admin.SetPartySize(2)
            A_Admin.SetPartyLeader(1)
            assert(not UnitIsGroupLeader("player"))
            lines = {}
            SetDungeonDifficultyID(2)
            assert(GetDungeonDifficultyID() == 1)
            assert(#lines == 1 and lines[1] == ERR_NOT_LEADER)
            "#,
        )
        .unwrap();
}
