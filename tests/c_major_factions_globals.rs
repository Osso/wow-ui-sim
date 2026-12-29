//! Integration tests for the `C_MajorFactions` Renown surface
//! (`src/c_api/c_major_factions.rs`) plus the `C_Reputation.IsMajorFaction`
//! and `C_Reputation.IsAccountWideReputation` lookups.

use wow_ui_sim::lua_api::{MajorFactionData, RenownLevelInfo, WowLuaEnv};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn original_major_faction_list_excludes_each_supplied_hidden_faction() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MajorFactions"]);
    env.exec(
        r#"
        A_Admin.SetMajorFactionRenown(2507, 2, 10)
        A_Admin.SetMajorFactionRenown(2510, 3, 10)
        A_Admin.SetMajorFactionHidden(2507, true)
        A_Admin.SetMajorFactionHidden(2510, false)
        A_Admin.SetRenownNPCFactionID(2510)
        assert(C_MajorFactions.GetRenownNPCFactionID() == 2510)
        local list = LandingPageMajorFactionList.Create(UIParent)
        local function contains(id)
            for _, row in list.ScrollBox:GetDataProvider():EnumerateEntireRange() do
                if row.factionID == id then return true end
            end
            return false
        end
        list:Hide(); list:Show()
        assert(not contains(2507) and contains(2510))
        A_Admin.SetMajorFactionHidden(2507, false)
        A_Admin.SetMajorFactionHidden(2510, true)
        A_Admin.SetRenownNPCFactionID(2507)
        assert(C_MajorFactions.GetRenownNPCFactionID() == 2507)
        list:Hide(); list:Show()
        assert(contains(2507) and not contains(2510))
    "#,
    )
    .expect("original vendor list must use supplied visibility policy");
}

fn sample_faction(faction_id: i64) -> MajorFactionData {
    MajorFactionData {
        faction_id,
        name: "Dream Wardens".to_string(),
        expansion_filter: 9,
        max_level: 10,
        renown_level: 7,
        renown_reputation_earned: 1_500,
        renown_level_threshold: 2_500,
        ui_priority: 42,
        is_unlocked: true,
        unlock_description: Some("Reach Honored to unlock.".to_string()),
        celebration_sound_kit: 12345,
        renown_fanfare_sound_kit_id: 67890,
        texture_kit: "majorfactions_dreamwardens".to_string(),
        faction_font_color: Some(wow_ui_sim::c_api::c_major_factions::FactionFontColor {
            base_tag: "WHITE_FONT_COLOR".into(),
            argb: 0xffffffff,
        }),
        ..Default::default()
    }
}

fn sample_renown_levels(faction_id: i64) -> Vec<RenownLevelInfo> {
    vec![
        RenownLevelInfo {
            faction_id,
            level: 1,
            locked: false,
            is_milestone: false,
            is_capstone: false,
        },
        RenownLevelInfo {
            faction_id,
            level: 5,
            locked: false,
            is_milestone: true,
            is_capstone: false,
        },
        RenownLevelInfo {
            faction_id,
            level: 10,
            locked: true,
            is_milestone: true,
            is_capstone: true,
        },
    ]
}

#[test]
fn faction_data_survives_collection_in_color_callback() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2507, sample_faction(2507));
    env.exec(
        r#"
        local original = CreateColor
        CreateColor = function(...)
            collectgarbage('collect')
            return original(...)
        end
        local info = C_MajorFactions.GetMajorFactionData(2507)
        assert(info.factionID == 2507 and info.renownLevel == 7)
        assert(info.name == 'Dream Wardens')
        assert(info.textureKit == 'majorfactions_dreamwardens')
        assert(info.unlockDescription == 'Reach Honored to unlock.')
        assert(type(info.factionFontColor.color.GetRGB) == 'function')
    "#,
    )
    .unwrap();
}

#[test]
fn get_major_faction_data_returns_nil_when_unknown() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_MajorFactions.GetMajorFactionData(2507) == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn get_major_faction_data_returns_state_row() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2507, sample_faction(2507));
    env.exec(
        r#"
        local data = C_MajorFactions.GetMajorFactionData(2507)
        name = data.name
        renown = data.renownLevel
        threshold = data.renownLevelThreshold
        unlocked = data.isUnlocked
        unlockDesc = data.unlockDescription
        textureKit = data.textureKit
        factionID = data.factionID
        expansion = data.expansionFilter
        expansionID = data.expansionID
        maxLevel = data.maxLevel
        earned = data.renownReputationEarned
        uiPriority = data.uiPriority
        celebration = data.celebrationSoundKit
        fanfare = data.renownFanfareSoundKitID
    "#,
    )
    .unwrap();
    let name: String = env.eval("return name").unwrap();
    let renown: f64 = env.eval("return renown").unwrap();
    let threshold: f64 = env.eval("return threshold").unwrap();
    let unlocked: bool = env.eval("return unlocked").unwrap();
    let unlock_desc: String = env.eval("return unlockDesc").unwrap();
    let texture_kit: String = env.eval("return textureKit").unwrap();
    let faction_id: f64 = env.eval("return factionID").unwrap();
    let expansion: f64 = env.eval("return expansion").unwrap();
    let expansion_id: f64 = env.eval("return expansionID").unwrap();
    let max_level: f64 = env.eval("return maxLevel").unwrap();
    let earned: f64 = env.eval("return earned").unwrap();
    let ui_priority: f64 = env.eval("return uiPriority").unwrap();
    let celebration: f64 = env.eval("return celebration").unwrap();
    let fanfare: f64 = env.eval("return fanfare").unwrap();
    assert_eq!(name, "Dream Wardens");
    assert!((renown - 7.0).abs() < 1e-6);
    assert!((threshold - 2_500.0).abs() < 1e-6);
    assert!(unlocked);
    assert_eq!(unlock_desc, "Reach Honored to unlock.");
    assert_eq!(texture_kit, "majorfactions_dreamwardens");
    assert!((faction_id - 2_507.0).abs() < 1e-6);
    assert!((expansion - 9.0).abs() < 1e-6);
    assert!((expansion_id - 9.0).abs() < 1e-6);
    assert!((max_level - 10.0).abs() < 1e-6);
    assert!((earned - 1_500.0).abs() < 1e-6);
    assert!((ui_priority - 42.0).abs() < 1e-6);
    assert!((celebration - 12_345.0).abs() < 1e-6);
    assert!((fanfare - 67_890.0).abs() < 1e-6);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn default_tww_major_faction_texture_kits_resolve_to_journey_icon_atlases() {
    let env = WowLuaEnv::new().expect("env");
    let (count, missing): (i32, String) = env
        .eval(
            r#"
            local ids = C_MajorFactions.GetMajorFactionIDs(LE_EXPANSION_WAR_WITHIN)
            local missing = {}
            for _, factionID in ipairs(ids) do
                local data = C_MajorFactions.GetMajorFactionData(factionID)
                local atlas = ("majorfactions_icons_%s512"):format(data.textureKit)
                if C_Texture.GetAtlasInfo(atlas) == nil then
                    missing[#missing + 1] = atlas
                end
            end
            return #ids, table.concat(missing, "|")
            "#,
        )
        .unwrap();

    assert_eq!(count, 4);
    assert_eq!(
        missing, "",
        "every default War Within textureKit must resolve through the Journeys icon atlas format"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn midnight_major_faction_filter_returns_midnight_rows_without_war_within_leak() {
    let env = WowLuaEnv::new().expect("env");
    let (count, names): (i32, String) = env
        .eval(
            r#"
            local out = {}
            for _, factionID in ipairs(C_MajorFactions.GetMajorFactionIDs(LE_EXPANSION_MIDNIGHT)) do
                out[#out + 1] = C_MajorFactions.GetMajorFactionData(factionID).name
            end
            return #out, table.concat(out, "|")
            "#,
        )
        .unwrap();

    assert_eq!(
        count, 4,
        "Midnight Journeys should seed the four current major factions: {names}"
    );
    assert!(
        names.contains("Silvermoon Court")
            && names.contains("Amani Tribe")
            && names.contains("Hara'ti")
            && names.contains("The Singularity"),
        "Midnight Journeys should expose current faction rows: {names}"
    );
    assert!(
        not_contains_war_within_faction(&names),
        "Midnight Journeys should not be seeded with War Within factions: {names}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn default_midnight_major_faction_texture_kits_resolve_to_journey_icon_atlases() {
    let env = WowLuaEnv::new().expect("env");
    let (count, missing): (i32, String) = env
        .eval(
            r#"
            local ids = C_MajorFactions.GetMajorFactionIDs(LE_EXPANSION_MIDNIGHT)
            local missing = {}
            for _, factionID in ipairs(ids) do
                local data = C_MajorFactions.GetMajorFactionData(factionID)
                local atlas = ("majorfactions_icons_%s512"):format(data.textureKit)
                if C_Texture.GetAtlasInfo(atlas) == nil then
                    missing[#missing + 1] = atlas
                end
            end
            return #ids, table.concat(missing, "|")
            "#,
        )
        .unwrap();

    assert_eq!(count, 4);
    assert_eq!(
        missing, "",
        "every default Midnight textureKit must resolve through the Journeys icon atlas format"
    );
}

/// The Faction table of 1.60.1.70707 has no War Within and no Midnight renown faction. The legacy
/// track 2802 is a row of that table. The Classic clients start with no renown faction (INFERRED).
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn older_clients_start_without_later_renown_factions() {
    let env = WowLuaEnv::new().expect("env");
    env.exec(
        r#"
        for _, factionID in ipairs({2710, 2696, 2704, 2699, 2590, 2570, 2594, 2600}) do
            assert(C_MajorFactions.GetMajorFactionData(factionID) == nil, factionID)
            assert(#C_MajorFactions.GetRenownLevels(factionID) == 0, factionID)
        end
        assert(#C_MajorFactions.GetMajorFactionIDs(LE_EXPANSION_WAR_WITHIN) == 0)
        assert(#C_MajorFactions.GetMajorFactionIDs(LE_EXPANSION_MIDNIGHT) == 0)
        "#,
    )
    .unwrap();
    let legacy_track: bool = env
        .eval("return C_MajorFactions.GetMajorFactionData(2802) ~= nil")
        .unwrap();
    assert_eq!(legacy_track, cfg!(feature = "client-wowforever"));
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn not_contains_war_within_faction(names: &str) -> bool {
    ![
        "Hallowfall Arathi",
        "Council of Dornogal",
        "The Assembly of the Deeps",
        "The Severed Threads",
    ]
    .iter()
    .any(|name| names.contains(name))
}

#[test]
fn get_major_faction_data_unlock_description_can_be_nil() {
    let env = WowLuaEnv::new().expect("env");
    let mut faction = sample_faction(2507);
    faction.unlock_description = None;
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2507, faction);
    let nil: bool = env
        .eval("return C_MajorFactions.GetMajorFactionData(2507).unlockDescription == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn get_renown_levels_returns_empty_table_for_unknown_faction() {
    let env = WowLuaEnv::new().expect("env");
    let count: f64 = env
        .eval("return #C_MajorFactions.GetRenownLevels(2507)")
        .unwrap();
    assert!(count.abs() < 1e-6);
}

#[test]
fn get_renown_levels_returns_state_sequence() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .major_faction_renown_levels
        .insert(2507, sample_renown_levels(2507));
    env.exec(
        r#"
        local levels = C_MajorFactions.GetRenownLevels(2507)
        count = #levels
        firstLevel = levels[1].level
        firstMilestone = levels[1].isMilestone
        secondLevel = levels[2].level
        secondMilestone = levels[2].isMilestone
        capLevel = levels[3].level
        capLocked = levels[3].locked
        capCapstone = levels[3].isCapstone
        capFaction = levels[3].factionID
    "#,
    )
    .unwrap();
    let count: f64 = env.eval("return count").unwrap();
    let first_level: f64 = env.eval("return firstLevel").unwrap();
    let first_milestone: bool = env.eval("return firstMilestone").unwrap();
    let second_level: f64 = env.eval("return secondLevel").unwrap();
    let second_milestone: bool = env.eval("return secondMilestone").unwrap();
    let cap_level: f64 = env.eval("return capLevel").unwrap();
    let cap_locked: bool = env.eval("return capLocked").unwrap();
    let cap_capstone: bool = env.eval("return capCapstone").unwrap();
    let cap_faction: f64 = env.eval("return capFaction").unwrap();
    assert!((count - 3.0).abs() < 1e-6);
    assert!((first_level - 1.0).abs() < 1e-6);
    assert!(!first_milestone);
    assert!((second_level - 5.0).abs() < 1e-6);
    assert!(second_milestone);
    assert!((cap_level - 10.0).abs() < 1e-6);
    assert!(cap_locked);
    assert!(cap_capstone);
    assert!((cap_faction - 2_507.0).abs() < 1e-6);
}

#[test]
fn is_major_faction_is_false_when_unregistered() {
    let env = WowLuaEnv::new().expect("env");
    let result: bool = env
        .eval("return C_Reputation.IsMajorFaction(2507)")
        .unwrap();
    assert!(!result);
}

#[test]
fn is_major_faction_reads_state_table() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .major_factions
        .insert(2507, sample_faction(2507));
    let result: bool = env
        .eval("return C_Reputation.IsMajorFaction(2507)")
        .unwrap();
    assert!(result);
    let other: bool = env
        .eval("return C_Reputation.IsMajorFaction(2511)")
        .unwrap();
    assert!(!other);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn is_account_wide_reputation_is_false_by_default() {
    let env = WowLuaEnv::new().expect("env");
    let result: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(72)")
        .unwrap();
    assert!(!result);
}

#[test]
fn reputation_bar_helper_uses_renown_max_level() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .major_faction_renown_levels
        .insert(2507, sample_renown_levels(2507));
    env.exec(
        r#"
        local levels = C_MajorFactions.GetRenownLevels(2507)
        maxLevel = levels[#levels].level
    "#,
    )
    .unwrap();
    let max_level: f64 = env.eval("return maxLevel").unwrap();
    assert!((max_level - 10.0).abs() < 1e-6);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const ACCOUNT_WIDE_ROWS_LUA: &str = r#"
    A_Admin.SetReputationFactions({
        { factionID = 2507, name = "Dragonscale Expedition", reaction = 5,
          currentReactionThreshold = 0, nextReactionThreshold = 2500,
          currentStanding = 100, isAccountWide = true },
        { factionID = 2511, name = "Iskaara Tuskarr", reaction = 5,
          currentReactionThreshold = 0, nextReactionThreshold = 2500,
          currentStanding = 100 },
    })
    return C_Reputation.IsAccountWideReputation(2507),
        C_Reputation.IsAccountWideReputation(2511),
        C_Reputation.IsAccountWideReputation(9999)
"#;

/// Retail and Forever classify account-wide reputation from the supplied
/// FactionData row (R88f.A.74: missing rows return false).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn is_account_wide_reputation_reads_supplied_rows() {
    let env = WowLuaEnv::new().expect("env");
    let before: bool = env
        .eval("return C_Reputation.IsAccountWideReputation(2507)")
        .unwrap();
    let flags: (bool, bool, bool) = env.eval(ACCOUNT_WIDE_ROWS_LUA).unwrap();
    assert!(!before);
    assert_eq!(flags, (true, false, false));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_major_faction_toasts_respect_hide_flag() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MajorFactions"]);
    for hide in [true, false] {
        let mut row = sample_faction(2507);
        row.hide_renown_level_up_toast = hide;
        env.state().borrow_mut().major_factions.insert(2507, row);
        env.exec(if hide { HIDDEN_TOASTS } else { VISIBLE_TOASTS })
            .unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
const HIDDEN_TOASTS: &str = r#"
    A_Admin.SetManualClock(100)
    assert(TopBannerManager_IsIdle())
    MajorFactionUnlockToast:PlayMajorFactionUnlockToast(2507)
    assert(TopBannerManager_IsIdle(), 'hidden unlock banner')
    MajorFactionsRenownToast:OnEvent('MAJOR_FACTION_RENOWN_LEVEL_CHANGED',2507,3,2)
    A_Admin.AdvanceTime(1.1)
    assert(TopBannerManager_IsIdle(), 'hidden level banner')
"#;

#[cfg(feature = "client-wowforever")]
const VISIBLE_TOASTS: &str = r#"
    MajorFactionUnlockToast:PlayMajorFactionUnlockToast(2507)
    assert(TopBannerMgr.currentBanner.frame == MajorFactionUnlockToast)
    MajorFactionUnlockToast:StopBanner()
    assert(TopBannerManager_IsIdle())
    MajorFactionsRenownToast:OnEvent('MAJOR_FACTION_RENOWN_LEVEL_CHANGED',2507,3,2)
    A_Admin.AdvanceTime(1.1)
    assert(TopBannerMgr.currentBanner.frame == MajorFactionsRenownToast)
"#;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn toast_reward(
    id: i64,
    order: i32,
    icon: i64,
    text: &str,
    collected: Option<bool>,
) -> wow_ui_sim::c_api::c_major_factions::RenownRewardInfo {
    wow_ui_sim::c_api::c_major_factions::RenownRewardInfo {
        renown_reward_id: id,
        ui_order: order,
        is_account_unlock: false,
        item_id: None,
        spell_id: None,
        mount_id: None,
        transmog_id: None,
        transmog_set_id: None,
        title_mask_id: None,
        transmog_illusion_source_id: None,
        icon: Some(icon),
        name: Some(text.into()),
        description: Some(text.into()),
        toast_description: Some(text.into()),
        reward_type: None,
        is_collected: collected,
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn original_renown_toast_preserves_reward_order() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MajorFactions"]);
    let first = toast_reward(1641, 1, 7506241, "House Decor Available", Some(false));
    let second = toast_reward(1784, 0, 1394947, "Amani Spoils Unlocked", None);
    for (rows, expected) in [
        (
            vec![first.clone(), second.clone()],
            "House Decor Available|nAmani Spoils Unlocked",
        ),
        (
            vec![second, first],
            "Amani Spoils Unlocked|nHouse Decor Available",
        ),
    ] {
        let icon = rows[0].icon.unwrap();
        env.state()
            .borrow_mut()
            .major_faction_renown_rewards
            .insert((2696, 3), rows);
        env.exec(&format!("MajorFactionsRenownToast:SetupRewardVisuals(2696,3); assert(MajorFactionsRenownToast.RewardIcon:GetTexture()=={icon}); assert(MajorFactionsRenownToast.RewardDescription:GetText()=={expected:?})")).unwrap();
    }
    env.exec("local rows = C_MajorFactions.GetRenownRewardsForLevel(2696,3); assert(rows[1].isCollected == nil and rows[2].isCollected == false)").unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_journey_reward_cards_use_array_level_and_collection_state() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_EncounterJournal"],
        &[],
        |env, _| {
            let first = toast_reward(1641, 1, 7506241, "House Decor Available", Some(false));
            let second = toast_reward(1784, 0, 1394947, "Amani Spoils Unlocked", None);
            {
                let mut sim = env.state().borrow_mut();
                sim.major_factions.insert(2507, sample_faction(2507));
                sim.major_faction_renown_levels
                    .insert(2507, sample_renown_levels(2507));
                sim.major_faction_renown_rewards
                    .insert((2507, 2), vec![first, second]);
            }
            env.exec(JOURNEY_REWARD_CARDS).unwrap();
        },
    );
}

#[cfg(feature = "client-retail")]
const JOURNEY_REWARD_CARDS: &str = r#"
    ToggleEncounterJournal()
    local progress = EncounterJournal.JourneysFrame.JourneyProgress
    progress.majorFactionData = C_MajorFactions.GetMajorFactionData(2507)
    progress.actualLevel = 7
    progress:SetupRewardTrack()
    assert(progress.renownLevelsInfo[2].level == 5)
    assert(#progress.renownLevelsInfo[2].rewardInfo == 2)
    progress.rewardPool:ReleaseAll()
    progress:SetRewards(2)
    local cards = {}
    for card in progress.rewardPool:EnumerateActive() do
        cards[card.RewardCardName:GetText()] = card.RewardCardBGGlow:IsShown()
    end
    assert(cards['House Decor Available'] == true)
    assert(cards['Amani Spoils Unlocked'] == false)
"#;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn original_major_faction_unlock_toast_distinguishes_missing_color() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MajorFactions"]);
    let mut absent = sample_faction(2507);
    absent.faction_font_color = None;
    let zero = sample_faction_with_color(2511, 0);
    let color = sample_faction_with_color(2510, 0x12345678);
    env.state()
        .borrow_mut()
        .major_factions
        .extend([(2507, absent), (2511, zero), (2510, color)]);
    env.exec(FACTION_COLOR_TOASTS).unwrap();
    let actual: (f64, f64, f64, f64) = env
        .eval("return C_MajorFactions.GetMajorFactionData(2510).factionFontColor.color:GetRGBA()")
        .unwrap();
    let normalize = |byte: u8| {
        let value = f32::from(byte);
        f64::from(if cfg!(feature = "client-wowforever") {
            value / 255.0
        } else {
            value * (1.0_f32 / 255.0)
        })
    };
    assert_eq!(
        actual,
        (
            normalize(0x34),
            normalize(0x56),
            normalize(0x78),
            normalize(0x12)
        )
    );
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn sample_faction_with_color(id: i64, argb: u32) -> MajorFactionData {
    let mut row = sample_faction(id);
    row.faction_font_color = Some(wow_ui_sim::c_api::c_major_factions::FactionFontColor {
        base_tag: format!("Fixture-{id}"),
        argb,
    });
    row
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const FACTION_COLOR_TOASTS: &str = r#"
    local unlock, renown = MajorFactionUnlockToast, MajorFactionsRenownToast
    local function check(rgb, expected)
        for i=1,3 do assert(math.abs(rgb[i]-expected[i])<1e-6, 'wrong toast color') end
    end
    local highlight = {HIGHLIGHT_FONT_COLOR:GetRGB()}
    for _, row in ipairs({{2507,highlight}, {2511,{0,0,0}}, {2510,{52/255,86/255,120/255}}}) do
        local id, expected = row[1], row[2]
        unlock:PlayMajorFactionUnlockToast(id)
        check({unlock.FactionName:GetTextColor()}, expected)
        unlock:StopBanner()
        local faction = C_MajorFactions.GetMajorFactionData(id)
        renown:ShowRenownLevelUpToast(faction, 3)
        check({renown.RenownLabel:GetTextColor()}, expected)
        renown:StopBanner()
        if id==2507 then
            assert(faction.factionFontColor==nil, 'absent color is not a black color export')
        else
            assert(faction.factionFontColor.baseTag=='Fixture-'..id)
            if id==2511 then
                local r,g,b,a=faction.factionFontColor.color:GetRGBA()
                assert(r==0 and g==0 and b==0 and a==0, 'zero packed color is present')
            end
        end
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_journeys_progress_bar_has_no_absent_color_fallback() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_EncounterJournal"],
        &[],
        |env, _| {
            let mut absent = sample_faction(2507);
            absent.faction_font_color = None;
            let zero = sample_faction_with_color(2511, 0);
            let color = sample_faction_with_color(2510, 0x12345678);
            env.state().borrow_mut().major_factions.extend([
                (2507, absent),
                (2511, zero),
                (2510, color),
            ]);
            env.exec("ToggleEncounterJournal(); bar = EncounterJournal.JourneysFrame.JourneyOverview.OverviewProgressBar; assert(C_Texture.GetAtlasInfo('ui-journeys-renown-radial-fill')); bar:RefreshBar(C_MajorFactions.GetMajorFactionData(2511)); bar:RefreshBar(C_MajorFactions.GetMajorFactionData(2510))").unwrap();
            let err = env
                .exec("bar:RefreshBar(C_MajorFactions.GetMajorFactionData(2507))")
                .expect_err("stock bar has no fallback");
            assert!(err.to_string().contains("factionFontColor"), "{err}");
        },
    );
}
