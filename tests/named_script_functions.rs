//! Functions of the client that stock XML names in `function="..."`.
//! Contract: docs/specs/named-script-functions.md.

use wow_ui_sim::lua_api::WowLuaEnv;

/// The client functions among the names in the stock XML of the main UI.
const NAMED: &[&str] = &[
    "OfferPetition",
    "TurnInGuildCharter",
    "SignPetition",
    "RequestBattlefieldScoreData",
    "VehicleAimUpStart",
    "VehicleAimUpStop",
    "VehicleAimDownStart",
    "VehicleAimDownStop",
];

#[test]
fn the_client_functions_that_stock_xml_names_exist() {
    let env = WowLuaEnv::new().unwrap();
    let own: &[&str] = match (cfg!(feature = "client-wrath"), cfg!(modern_retail_api)) {
        (true, _) => &["ConvertToRaid", "CancelSkillUps"],
        (_, false) => &["ConvertToRaid"],
        (_, true) => &[],
    };
    for name in NAMED.iter().chain(own) {
        env.exec(&format!("assert(type({name}) == 'function', '{name}')"))
            .unwrap();
        env.exec(&format!(
            "assert(not pcall(coroutine.create, {name}), '{name} is native')"
        ))
        .unwrap();
    }
    if cfg!(modern_retail_api) {
        env.exec("assert(ConvertToRaid == nil, 'only C_PartyInfo has it')")
            .unwrap();
    }
}

/// Logs the events that a conversion can give. `Convert` is the function of the client.
const LOG_CONVERSION: &str = r#"
    Convert = ConvertToRaid or C_PartyInfo.ConvertToRaid
    ConvertBack = ConvertToParty or C_PartyInfo and C_PartyInfo.ConvertToParty
    Log = {}
    LogFrame = CreateFrame("Frame")
    for _, event in ipairs({"CHAT_MSG_SYSTEM", "RAID_TARGET_UPDATE", "GROUP_ROSTER_UPDATE",
            "PLAYER_ROLES_ASSIGNED", "PARTY_LEADER_CHANGED", "GROUP_JOINED",
            "RAID_ROSTER_UPDATE", "ADDON_ACTION_BLOCKED"}) do
        pcall(LogFrame.RegisterEvent, LogFrame, event)
    end
    LogFrame:SetScript("OnEvent", function(_, event, text)
        Log[#Log + 1] = event == "CHAT_MSG_SYSTEM" and text or event
    end)
    function Expect(expected, convert)
        assert(select('#', (convert or Convert)()) == 0)
        local found = table.concat(Log, " ")
        assert(found == expected, "events: " .. found)
        wipe(Log)
    end
    -- Retail and PTR name the difficulty of the new group. Forever has no rows here.
    function DifficultyLines(raid)
        if not (C_PartyInfo and C_PartyInfo.ConvertToRaid and GetDifficultyInfo(1)) then
            return ""
        end
        local function line(format, id)
            return " " .. format:format((GetDifficultyInfo(id)))
        end
        if raid then
            return line(ERR_RAID_DIFFICULTY_CHANGED_S, 14)
                .. line(ERR_LEGACY_RAID_DIFFICULTY_CHANGED_S, 3)
        end
        return line(ERR_DUNGEON_DIFFICULTY_CHANGED_S, 1)
    end
"#;

fn conversion_env(party_size: u32) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().player.level = 60;
    env.exec(LOG_CONVERSION).unwrap();
    env.exec(&format!("A_Admin.SetPartySize({party_size})"))
        .unwrap();
    env.fire_on_update(0.0).unwrap();
    env.exec("wipe(Log)").unwrap();
    env
}

/// Clean-room answers 458, item 1, and 459. The messages of Wrath are UNKNOWN, except its roster event.
#[test]
fn convert_to_raid_reports_the_new_group_in_the_order_of_the_client() {
    let env = conversion_env(2);
    let report = if cfg!(feature = "client-wrath") {
        "'RAID_ROSTER_UPDATE'"
    } else {
        "ERR_PARTY_CONVERTED_TO_RAID .. DifficultyLines(true) .. \
         ' GROUP_ROSTER_UPDATE PLAYER_ROLES_ASSIGNED'"
    };
    env.exec(&format!("Expect({report})")).unwrap();
    assert_eq!(env.state().borrow().party_is_raid, Some(true));
    assert_eq!(env.state().borrow().party_members.len(), 2);
    env.exec("Expect('')").expect("it is a raid already");
}

/// The roster size alone makes a raid of six; a converted party of five is a raid too.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_converted_party_of_five_is_a_raid_for_the_group_queries() {
    conversion_env(4)
        .exec(
            r#"
            local function check(raid)
                assert(IsInGroup() and GetNumGroupMembers() == 5)
                assert(IsInRaid() == raid, 'IsInRaid')
                assert((UnitInRaid('player') ~= nil) == raid, 'UnitInRaid')
                local group = SecureCmdOptionParse('[group:raid] raid; [group:party] party')
                assert(group == (raid and 'raid' or 'party'), group)
            end
            check(false)
            Convert()
            check(true)
            ConvertBack()
            check(false)
            "#,
        )
        .unwrap();
}

/// Clean-room answer 459, items 1 and 2.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn convert_to_party_reports_the_new_group_and_refuses_in_silence() {
    let env = conversion_env(2);
    env.exec("Expect('', ConvertBack)").expect("no raid");
    env.exec(
        "Convert(); wipe(Log)
         Expect(ERR_RAID_CONVERTED_TO_PARTY .. DifficultyLines(false) .. ' GROUP_ROSTER_UPDATE PLAYER_ROLES_ASSIGNED', ConvertBack)",
    )
    .unwrap();
    assert_eq!(env.state().borrow().party_is_raid, Some(false));

    env.exec("Convert(); wipe(Log)").unwrap();
    env.state().borrow_mut().party_leader_index = Some(0);
    env.exec("Expect('', ConvertBack)")
        .expect("another member leads");
    assert_eq!(env.state().borrow().party_is_raid, Some(true));

    let six = conversion_env(5);
    six.exec("Convert(); wipe(Log); Expect('', ConvertBack); assert(IsInRaid())")
        .expect("too many members for a party");
}

#[test]
fn only_the_leader_of_a_group_converts_it() {
    conversion_env(0).exec("Expect('')").expect("no group");
    let env = conversion_env(2);
    env.exec("A_Admin.SetPartyLeader(1); wipe(Log); Expect('')")
        .expect("another member leads");
    assert_ne!(env.state().borrow().party_is_raid, Some(true));
}

#[cfg(modern_retail_api)]
#[test]
fn a_conversion_needs_the_level_and_no_addon_in_combat() {
    let env = conversion_env(2);
    env.exec("debug.setobjecttaint(Expect, 'GroupAddon')")
        .unwrap();
    env.state().borrow_mut().player.in_combat = true;
    env.exec("Expect('ADDON_ACTION_BLOCKED')").unwrap();
    assert_ne!(env.state().borrow().party_is_raid, Some(true));
    env.state().borrow_mut().party_is_raid = Some(true);
    env.exec("Expect('ADDON_ACTION_BLOCKED', ConvertBack)")
        .unwrap();
    assert_eq!(env.state().borrow().party_is_raid, Some(true));
    env.state().borrow_mut().party_is_raid = None;
    env.state().borrow_mut().player.in_combat = false;
    env.state().borrow_mut().player.level = 9;
    env.exec("Convert()").unwrap();
    let converted = env.state().borrow().party_is_raid == Some(true);
    assert_eq!(converted, cfg!(feature = "client-wowforever"));
}

/// Clean-room answer 458, item 4: a charter in the bags gives a request without a message.
#[test]
fn a_charter_is_turned_in_only_from_the_bags() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local errors = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, ...)
            errors[#errors + 1] = select(select('#', ...), ...)
        end)
        assert(select('#', TurnInGuildCharter()) == 0)
        assert(#errors == 1 and errors[1] == ERR_NO_GUILD_CHARTER, tostring(errors[1]))
        A_Admin.AddBagItem(0, 1, 5863)
        TurnInGuildCharter()
        assert(#errors == 1, "the charter is in the backpack")
        "#,
    )
    .unwrap();
}

/// The charter keeps the name that the window gives it.
#[test]
fn a_used_guild_charter_opens_its_petition() {
    let env = WowLuaEnv::new().unwrap();
    let needed = if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    )) {
        4
    } else {
        9
    };
    env.exec(&format!("Needed = {needed}")).unwrap();
    env.exec(
        r#"
        local shown = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PETITION_SHOW")
        frame:SetScript("OnEvent", function() shown = shown + 1 end)
        local slots = C_Container and C_Container.GetContainerNumSlots or GetContainerNumSlots
        local item = C_Container and C_Container.GetContainerItemID or GetContainerItemID
        local use = C_Container and C_Container.UseContainerItem or UseContainerItem
        local function use_charter()
            for bag = 0, 4 do
                for slot = 1, slots(bag) do
                    if item(bag, slot) == 5863 then return use(bag, slot) end
                end
            end
            error("no charter in the bags")
        end
        A_Admin.LeaveGuild()
        A_Admin.SetMoney(5000)
        BuyGuildCharter("Night Watch")
        use_charter()
        local kind, title, _, most, originator, own, least = GetPetitionInfo()
        assert(shown == 1 and kind == "guild" and title == "Night Watch")
        assert(originator == UnitName("player") and own and not CanSignPetition())
        assert(least == Needed and most == Needed and GetNumPetitionNames() == 0, least)
        RenamePetition("Day Watch")
        ClosePetition()
        use_charter()
        assert(select(2, GetPetitionInfo()) == "Day Watch", "the new name")
        "#,
    )
    .unwrap();
}

/// INFERRED: the answer of the server to a signed charter.
#[test]
fn a_signed_charter_founds_the_guild() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        log = {}
        local frame = CreateFrame("Frame")
        for _, event in ipairs({ "UI_ERROR_MESSAGE", "CHAT_MSG_SYSTEM", "PLAYER_GUILD_UPDATE", "GUILD_ROSTER_UPDATE" }) do
            frame:RegisterEvent(event)
        end
        frame:SetScript("OnEvent", function(_, event, ...)
            local text = event == "UI_ERROR_MESSAGE" and select(select('#', ...), ...) or event == "CHAT_MSG_SYSTEM" and ... or event
            log[#log + 1] = text
        end)
        A_Admin.LeaveGuild()
        A_Admin.SetMoney(5000)
        BuyGuildCharter("Night Watch")
        wipe(log)
        TurnInGuildCharter()
        assert(#log == 1 and log[1] == ERR_PETITION_NOT_ENOUGH_SIGNATURES, tostring(log[1]))
        signers = 0
        while pcall(A_Admin.SignGuildCharter, "Signer" .. signers + 1) do signers = signers + 1 end
        assert(signers == 4 or signers == 9, signers)
        wipe(log)
        TurnInGuildCharter()
        "#,
    )
    .unwrap();
    wow_ui_sim::startup::run_extra_update_ticks(&env, 2);
    env.exec(
        r#"
        assert(log[1] == ERR_GUILD_CREATE_S:format("Night Watch"), tostring(log[1]))
        assert(log[2] == "PLAYER_GUILD_UPDATE" and log[3] == "GUILD_ROSTER_UPDATE", table.concat(log, " "))
        local name, _, rank = GetGuildInfo("player")
        assert(name == "Night Watch" and rank == 0 and IsGuildLeader(), tostring(rank))
        assert(GetNumGuildMembers() == signers + 1, GetNumGuildMembers())
        wipe(log)
        TurnInGuildCharter()
        assert(log[1] == ERR_NO_GUILD_CHARTER, "the charter is gone")
        "#,
    )
    .unwrap();
}

/// Clean-room answer 458, item 3.
#[test]
fn a_petition_is_offered_to_the_target_only_while_it_is_open() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local messages = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:RegisterEvent("CHAT_MSG_SYSTEM")
        frame:SetScript("OnEvent", function(_, event, ...)
            local text = event == "CHAT_MSG_SYSTEM" and ... or select(select('#', ...), ...)
            messages[#messages + 1] = text
        end)
        local function offer(expected, reason)
            wipe(messages)
            assert(select('#', OfferPetition()) == 0)
            local text = table.concat(messages, " ")
            assert(text == expected, reason .. ": " .. text)
        end
        A_Admin.SetTarget("Birch", 80, 1, false)
        offer("", "no petition")
        A_Admin.OpenPetition("guild", "Night Watch", "", 4, 9, UnitName("player"), true, false, {})
        offer(ERR_PETITION_OFFERED_S:format("Birch"), "another player")
        A_Admin.SetTarget("Hogger", 11, 1, true)
        offer("", "a creature")
        TargetUnit("player")
        offer(ERR_PETITION_CREATOR, "the player")
        ClearTarget()
        offer("", "no target")
        "#,
    )
    .unwrap();
}

const COUNT_SCORES: &str = r#"
    Scores = 0
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("UPDATE_BATTLEFIELD_SCORE")
    frame:SetScript("OnEvent", function() Scores = Scores + 1 end)
"#;

/// The score window asks on every `OnUpdate`. Clean-room answer 458, item 2.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn a_score_request_is_answered_every_five_seconds_until_the_match_is_finished() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COUNT_SCORES).unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        local function request(expected, reason)
            Scores = 0
            assert(select('#', RequestBattlefieldScoreData()) == 0)
            assert(Scores == expected, reason .. ": " .. Scores)
        end
        request(0, "no match")
        A_Admin.SetBattlefieldScoreboard([[{"stage":3,"teams":[{},{}]}]])
        request(1, "first request")
        A_Admin.AdvanceTime(4.9)
        request(0, "too early")
        A_Admin.AdvanceTime(0.1)
        request(1, "the same scores after five seconds")
        A_Admin.SetBattlefieldScoreboard([[{"stage":5,"teams":[{},{}]}]])
        request(0, "too early for the final scores")
        A_Admin.AdvanceTime(5)
        request(1, "final scores")
        A_Admin.AdvanceTime(5)
        request(0, "the match is finished")
        LeaveBattlefield()
        request(1, "after the player left")
        "#,
    )
    .unwrap();
}

/// These clients have no score table, so there is nothing to report.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn a_score_request_without_scores_reports_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COUNT_SCORES).unwrap();
    env.exec("assert(select('#', RequestBattlefieldScoreData()) == 0); assert(Scores == 0)")
        .unwrap();
}

/// No stock definition, and not in the wowless list of the client: the client warns too.
#[cfg(not(feature = "client-wrath"))]
const UNKNOWN_IN_THE_CLIENT: &[&str] = &[
    "AchievementShield_OnLoad",
    "GarrisonMissionPageEnvironment_OnEnter",
    "GarrisonMissionPageFollowerFrame_OnDragStart",
    "GarrisonMissionPageFollowerFrame_OnDragStop",
    "GarrisonMissionPageFollowerFrame_OnEnter",
    "GarrisonMissionPageFollowerFrame_OnLeave",
    "GarrisonMissionPageFollowerFrame_OnMouseUp",
    "GarrisonMissionPageFollowerFrame_OnReceiveDrag",
    "StoreFrameBrowseQuantitySelectButton_OnClick",
];

/// The warnings of the login, as the client reports them. Wrath sends none: its text is UNKNOWN.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_login_names_no_unknown_function() {
    crate::common::with_timeout(120, || {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            Warnings, UnknownFunctions = 0, {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("LUA_WARNING")
            frame:SetScript("OnEvent", function(_, _, message)
                Warnings = Warnings + 1
                local name = message:match("Unknown function (%S+) in element")
                if name then UnknownFunctions[#UnknownFunctions + 1] = name end
            end)
            "#,
        )
        .unwrap();
        crate::common::load_game_startup_inventory(&env);
        env.fire_on_update(0.016).unwrap();
        let warnings: i32 = env.eval("return Warnings").unwrap();
        assert!(warnings < 100, "one frame delivers at most 100 warnings");
        let names: String = env
            .eval("return table.concat(UnknownFunctions, '\\n')")
            .unwrap();
        eprintln!(
            "{warnings} warnings, unknown functions: {:?}",
            names.lines().collect::<Vec<_>>()
        );
        let new: Vec<&str> = names
            .lines()
            .filter(|name| !UNKNOWN_IN_THE_CLIENT.contains(name))
            .collect();
        assert!(new.is_empty(), "{new:?}");

        // No frame of the login has such a name, so this one proves that the count sees them.
        env.exec(
            "CreateFrame('ContainedAlertFrame', nil, UIParent, 'AchievementAlertFrameTemplate')",
        )
        .unwrap();
        env.fire_on_update(0.016).unwrap();
        env.exec("assert(tContains(UnknownFunctions, 'AchievementShield_OnLoad'))")
            .expect("the warning of a stock template");
    });
}
