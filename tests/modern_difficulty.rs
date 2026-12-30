//! Difficulty selection of Retail, PTR and Forever: `docs/specs/difficulty-selection.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `expect(...)` compares the system lines and the events since the last call.
const OBSERVER: &str = r#"
    local log = {}
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("CHAT_MSG_SYSTEM")
    observer:RegisterEvent("PLAYER_DIFFICULTY_CHANGED")
    observer:SetScript("OnEvent", function(_, event, ...)
        if event == "CHAT_MSG_SYSTEM" then
            event = ...
        else
            assert(select('#', ...) == 0, "the event has no value")
        end
        table.insert(log, event)
    end)
    function expect(...)
        local expected, found = table.concat({...}, "|"), table.concat(log, "|")
        assert(found == expected, found)
        wipe(log)
    end
    function line(format, id)
        return format:format((GetDifficultyInfo(id)))
    end
    CHANGED = "PLAYER_DIFFICULTY_CHANGED"
"#;

/// The rows that the host of Forever supplies.
#[cfg(feature = "client-wowforever")]
const ROWS: &str = r#"
    local rows = {}
    for id, name in pairs({[1] = "Normal", [2] = "Heroic", [3] = "10 Player", [4] = "25 Player",
            [14] = "Normal", [15] = "Heroic"}) do
        table.insert(rows, ([[{"difficultyID":%d,"name":"%s","instanceType":"%s","isLegacy":%s,
            "isHeroic":false,"isChallengeMode":false,"displayHeroic":false,"displayMythic":false,
            "isLFR":false,"isUserSelectable":true}]]):format(
            id, name, id < 3 and "party" or "raid", tostring(id == 3 or id == 4)))
    end
    A_Admin.SetDifficultyInfoObservations("[" .. table.concat(rows, ",") .. "]")
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    #[cfg(feature = "client-wowforever")]
    env.exec(ROWS).unwrap();
    env.exec(OBSERVER).unwrap();
    env
}

/// Clean room answer 540, 1.
#[test]
fn a_change_prints_the_line_of_its_kind_and_each_reply_sends_the_event() {
    env()
        .exec(
            r#"
            SetDungeonDifficultyID(2)
            expect(line(ERR_DUNGEON_DIFFICULTY_CHANGED_S, 2), CHANGED)
            SetDungeonDifficultyID(2)
            expect(CHANGED)
            SetRaidDifficultyID(15)
            expect(line(ERR_RAID_DIFFICULTY_CHANGED_S, 15), CHANGED)
            SetLegacyRaidDifficultyID(4)
            expect(line(ERR_LEGACY_RAID_DIFFICULTY_CHANGED_S, 4), CHANGED)
            assert(GetDungeonDifficultyID() == 2)
            assert(GetRaidDifficultyID() == 15 and GetLegacyRaidDifficultyID() == 4)
            "#,
        )
        .unwrap();
}

/// The client looks at the row before it looks at the leader.
#[test]
fn a_member_who_is_not_the_leader_gets_an_error_only_for_a_valid_row() {
    let env = env();
    env.exec("A_Admin.SetPartySize(2) A_Admin.SetPartyLeader(1)")
        .unwrap();
    env.fire_on_update(0.0).unwrap();
    env.exec(
        r#"
        expect()
        SetDungeonDifficultyID(999)
        SetRaidDifficultyID(1)
        SetLegacyRaidDifficultyID(15)
        expect()
        SetDungeonDifficultyID(2)
        SetRaidDifficultyID(15)
        SetLegacyRaidDifficultyID(4)
        expect(ERR_NOT_LEADER, ERR_NOT_LEADER, ERR_NOT_LEADER)
        assert(GetDungeonDifficultyID() == 1)
        assert(GetRaidDifficultyID() == 14 and GetLegacyRaidDifficultyID() == 3)
        "#,
    )
    .unwrap();
}

/// Answers 459 and 540, 2: the values did not change, and each line has the present value.
#[test]
fn a_converted_group_shows_its_difficulties() {
    let env = env();
    env.exec("A_Admin.SetPlayerLevel(60) A_Admin.SetPartySize(2) SetRaidDifficultyID(15)")
        .unwrap();
    env.fire_on_update(0.0).unwrap();
    env.exec(
        r#"
        expect(line(ERR_RAID_DIFFICULTY_CHANGED_S, 15), CHANGED)
        C_PartyInfo.ConvertToRaid()
        expect(ERR_PARTY_CONVERTED_TO_RAID, line(ERR_RAID_DIFFICULTY_CHANGED_S, 15),
            line(ERR_LEGACY_RAID_DIFFICULTY_CHANGED_S, 3))
        C_PartyInfo.ConvertToParty()
        expect(ERR_RAID_CONVERTED_TO_PARTY, line(ERR_DUNGEON_DIFFICULTY_CHANGED_S, 1))
        "#,
    )
    .unwrap();
}
