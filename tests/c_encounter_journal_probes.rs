//! Integration tests for the encounter journal queries.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ---------------------------------------------------------------------------
// GetEncounterInfo
// ---------------------------------------------------------------------------

#[test]
fn test_get_encounter_info_known_returns_fields() {
    let env = env();
    let (name, enc_id, journal_inst_id, inst_id): (String, i64, i64, i64) = env
        .eval(
            r#"
            local name, _, eid, _, _, jiid, _, iid = EJ_GetEncounterInfo(2684)
            return name, eid, jiid, iid
            "#,
        )
        .unwrap();
    assert_eq!(name, "Plexus Sentinel");
    assert_eq!(enc_id, 2684_i64);
    assert_eq!(journal_inst_id, 1302_i64);
    assert_eq!(inst_id, 2460_i64);
}

#[test]
fn test_get_encounter_info_unknown_returns_nothing() {
    let env = env();
    let is_nil: bool = env
        .eval(
            r#"
            local name = EJ_GetEncounterInfo(99999)
            return name == nil
            "#,
        )
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_get_encounter_info_fyrakk() {
    let env = env();
    let (name, inst_id): (String, i64) = env
        .eval(
            r#"
            local name, _, _, _, _, _, _, iid = EJ_GetEncounterInfo(2519)
            return name, iid
            "#,
        )
        .unwrap();
    assert_eq!(name, "Fyrakk the Blazing");
    assert_eq!(inst_id, 2238_i64);
}

#[test]
fn test_get_encounter_info_queen_ansurek() {
    let env = env();
    let (name, inst_id): (String, i64) = env
        .eval(
            r#"
            local name, _, _, _, _, _, _, iid = EJ_GetEncounterInfo(2602)
            return name, iid
            "#,
        )
        .unwrap();
    assert_eq!(name, "Queen Ansurek");
    assert_eq!(inst_id, 2295_i64);
}

#[test]
fn test_get_encounter_info_full_tuple_count() {
    let env = env();
    let count: i64 = env
        .eval(
            r#"
            local a,b,c,d,e,f,g,h = EJ_GetEncounterInfo(2684)
            local n = 0
            for _, v in ipairs({a,b,c,d,e,f,g,h}) do n = n + 1 end
            -- count non-nil manually since select('#',...) won't work here
            local t = {a,b,c,d,e,f,g,h}
            return #t
            "#,
        )
        .unwrap();
    assert_eq!(count, 8_i64);
}

// ---------------------------------------------------------------------------
// GetInstanceInfo
// ---------------------------------------------------------------------------

#[test]
fn test_get_instance_info_known_returns_name() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            local name = EJ_GetInstanceInfo(1302)
            return name
            "#,
        )
        .unwrap();
    assert_eq!(name, "Manaforge Omega");
}

#[test]
fn test_get_instance_info_unknown_returns_nothing() {
    let env = env();
    let is_nil: bool = env
        .eval(
            r#"
            local name = EJ_GetInstanceInfo(99999)
            return name == nil
            "#,
        )
        .unwrap();
    assert!(is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_get_instance_info_links_current_dungeons_to_lfd_ids() {
    let env = env();
    // R88h254 verifies Retail normal Ara-Kara ID 2604.
    let ara_kara_id = if cfg!(feature = "retail-12-1-5") {
        2604
    } else {
        1201
    };
    env.exec(&format!("ARA_KARA_ID = {ara_kara_id}")).unwrap();
    let result: String = env
        .eval(
            r#"
            local _, _, _, _, _, _, _, _, linkDungeonID = C_EncounterJournal.GetInstanceInfo(1271)
            if linkDungeonID ~= ARA_KARA_ID then
                return "c_link=" .. tostring(linkDungeonID)
            end

            local legacyShouldDisplayDifficulty = select(9, EJ_GetInstanceInfo(1271))
            if legacyShouldDisplayDifficulty ~= false then
                return "legacy_difficulty=" .. tostring(legacyShouldDisplayDifficulty)
            end

            local legacyIsRaid = select(12, EJ_GetInstanceInfo(1271))
            if legacyIsRaid ~= false then
                return "legacy_is_raid=" .. tostring(legacyIsRaid)
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "Encounter Journal LFD link ids: {result}");
}

#[test]
fn test_get_instance_info_amirdrassil() {
    let env = env();
    let (name, bg_image): (String, i64) = env
        .eval(
            r#"
            local name, _, bg = EJ_GetInstanceInfo(1207)
            return name, bg
            "#,
        )
        .unwrap();
    assert_eq!(name, "Amirdrassil, the Dream's Hope");
    assert!(
        bg_image > 0,
        "expected Amirdrassil to expose a numeric bg fileDataID, got: {bg_image}"
    );
}

#[test]
fn test_select_instance_clears_stale_encounter_for_instance_loot() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            EJ_SelectInstance(1302)
            local instanceLoot = EJ_GetNumLoot()
            if instanceLoot <= 0 then
                return "instance_empty"
            end

            EJ_SelectEncounter(2684)
            local encounterLoot = EJ_GetNumLoot()
            if encounterLoot <= 0 then
                return "encounter_empty"
            end

            EJ_SelectInstance(1302)
            local restoredInstanceLoot = EJ_GetNumLoot()
            if restoredInstanceLoot ~= instanceLoot then
                return "stale_encounter:" .. tostring(restoredInstanceLoot) .. "/" .. tostring(instanceLoot)
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "instance loot should not use stale boss selection: {result}"
    );
}

/// In the Deadmines, Glubtok and another encounter both drop 65163. The stock loot row reads the second name with
/// the encounter index 2.
#[test]
fn an_item_of_two_encounters_is_one_loot_entry() {
    let env = env();
    env.exec(
        r#"
        EJ_SelectInstance(63)
        local seen, found = {}, nil
        for index = 1, EJ_GetNumLoot() do
            local item = C_EncounterJournal.GetLootInfoByIndex(index).itemID
            assert(not seen[item], item)
            seen[item] = true
            if item == 65163 then found = index end
        end
        assert(EJ_GetNumEncountersForLootByIndex(found) == 2)
        local first = C_EncounterJournal.GetLootInfoByIndex(found)
        local second = C_EncounterJournal.GetLootInfoByIndex(found, 2)
        assert(first.encounterID == 89 and second.encounterID == 2624, second.encounterID)
        assert(C_EncounterJournal.GetLootInfoByIndex(found, 3) == nil)

        EJ_SelectEncounter(89)
        EJ_SetDifficulty(2)
        for index = 1, EJ_GetNumLoot() do
            assert(EJ_GetNumEncountersForLootByIndex(index) == 1)
        end
        local ok, message = pcall(EJ_GetNumEncountersForLootByIndex, 9999)
        assert(not ok and message:find('Invalid Index', 1, true), message)
        ok, message = pcall(EJ_GetNumEncountersForLootByIndex)
        assert(not ok and message:find('Usage: ', 1, true), message)
        "#,
    )
    .unwrap();
}

/// Rows 10 and 829 of Retail, row 10 of Forever; the Mists table has no tuning.
#[cfg(not(any(feature = "client-wrath", vanilla_client_api)))]
#[test]
fn the_content_tuning_is_that_of_the_instance_at_the_difficulty() {
    let env = env();
    let (normal, heroic) = if cfg!(feature = "client-wowforever") {
        (5240, 0)
    } else if cfg!(feature = "client-mists") {
        (0, 0)
    } else {
        (202, 1199)
    };
    env.exec(&format!(
        r#"
        EJ_SelectInstance(63)
        EJ_SetDifficulty(1)
        assert(EJ_GetContentTuningID() == {normal}, EJ_GetContentTuningID())
        EJ_SetDifficulty(2)
        assert(EJ_GetContentTuningID() == {heroic}, EJ_GetContentTuningID())
        EJ_SetDifficulty(99)
        assert(EJ_GetContentTuningID() == 0)
        "#,
    ))
    .unwrap();
}

// Only the item tables of Retail and PTR have the items of these instances (250246, 243046).
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_magisters_terrace_loot_rows_have_item_metadata() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            EJ_SelectInstance(1300)
            local count = EJ_GetNumLoot()
            if count < 20 then
                return "count=" .. tostring(count)
            end

            for i = 1, count do
                local item = C_EncounterJournal.GetLootInfoByIndex(i)
                if not item then
                    return "missing_item:" .. tostring(i)
                end
                if item.name == nil or item.name == "" then
                    return "missing_name:" .. tostring(i) .. ":" .. tostring(item.itemID)
                end
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Magisters' Terrace loot should render concrete item rows: {result}"
    );
}

#[test]
fn test_magisters_terrace_loot_rows_are_not_marked_seasonal() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            EJ_SelectInstance(1300)
            local count = EJ_GetNumLoot()
            if count <= 0 then
                return "count=" .. tostring(count)
            end

            for i = 1, count do
                local item = C_EncounterJournal.GetLootInfoByIndex(i)
                if item.displaySeasonID ~= nil then
                    return "seasonal:" .. tostring(i) .. ":" .. tostring(item.itemID) .. ":" .. tostring(item.displaySeasonID)
                end
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "ordinary Adventure Guide loot must not be truthy seasonal loot: {result}"
    );
}

#[test]
fn test_magisters_terrace_loot_rows_have_renderable_text_and_icons() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            EJ_SelectInstance(1300)
            local count = EJ_GetNumLoot()
            if count <= 0 then
                return "count=" .. tostring(count)
            end

            for i = 1, count do
                local item = C_EncounterJournal.GetLootInfoByIndex(i)
                if type(item.itemQuality) ~= "string" or not item.itemQuality:match("^ff%x%x%x%x%x%x$") then
                    return "quality:" .. tostring(i) .. ":" .. tostring(item.itemID) .. ":" .. tostring(item.itemQuality)
                end
                if type(item.icon) ~= "number" or item.icon <= 0 then
                    return "icon:" .. tostring(i) .. ":" .. tostring(item.itemID) .. ":" .. tostring(item.icon)
                end
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Adventure Guide loot rows need color-code quality strings and renderable icons: {result}"
    );
}

// Only the item tables of Retail and PTR have the items of these instances (250246, 243046).
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_refueling_orb_uses_spell_name_icon() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            EJ_SelectInstance(1300)
            for i = 1, EJ_GetNumLoot() do
                local item = C_EncounterJournal.GetLootInfoByIndex(i)
                if item.itemID == 250246 then
                    return tostring(item.icon)
                end
            end
            return "missing"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "4914670",
        "Refueling Orb should use its matching non-generic spell icon"
    );
}

// Only the item tables of Retail and PTR have the items of these instances (250246, 243046).
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_adventure_guide_raid_loot_rows_have_item_metadata() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            for _, instanceID in ipairs({1278, 1302, 1307, 1308, 1312, 1314}) do
                EJ_SelectInstance(instanceID)
                local count = EJ_GetNumLoot()
                if count <= 0 then
                    return "count=" .. tostring(instanceID) .. ":" .. tostring(count)
                end

                for i = 1, count do
                    local item = C_EncounterJournal.GetLootInfoByIndex(i)
                    if not item then
                        return "missing_item:" .. tostring(instanceID) .. ":" .. tostring(i)
                    end
                    if item.name == nil or item.name == "" then
                        return "missing_name:" .. tostring(instanceID) .. ":" .. tostring(i) .. ":" .. tostring(item.itemID)
                    end
                end
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Adventure Guide raid loot should render concrete item rows: {result}"
    );
}

#[test]
fn test_encounter_journal_tier_selection_round_trips() {
    let env = env();
    let (initial_tier, selected_tier): (i64, i64) = env
        .eval(
            r#"
            C_EncounterJournal.InitalizeSelectedTier()
            local initialTier = EJ_GetCurrentTier()
            EJ_SelectTier(11)
            return initialTier, EJ_GetCurrentTier()
            "#,
        )
        .unwrap();
    assert_eq!(initial_tier, 10_i64);
    assert_eq!(selected_tier, 11_i64);
}

#[test]
fn test_get_section_icon_flags_returns_array_or_nil() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local flags = C_EncounterJournal.GetSectionIconFlags(820)
            if type(flags) ~= "table" then
                return "nonzero_type=" .. type(flags)
            end
            if flags[1] ~= 1 then
                return "first_flag=" .. tostring(flags[1])
            end

            local noFlags = C_EncounterJournal.GetSectionIconFlags(819)
            if noFlags ~= nil then
                return "zero_type=" .. type(noFlags)
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "section icon flag array shape: {result}");
}

// Only these clients have the spell 1217649.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn test_get_section_info_resolves_boss_spell_icon() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local section = C_EncounterJournal.GetSectionInfo(31622)
            if not section then
                return "missing_section"
            end
            if section.spellID ~= 1217649 then
                return "spell_id=" .. tostring(section.spellID)
            end

            if type(section.abilityIcon) ~= "number" or section.abilityIcon <= 0 then
                return "ability_icon=" .. tostring(section.abilityIcon)
            end

            local olderSection = C_EncounterJournal.GetSectionInfo(816)
            if olderSection.abilityIcon ~= 132368 then
                return "older_icon=" .. tostring(olderSection.abilityIcon)
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "boss spell sections should expose abilityIcon from spell data: {result}"
    );
}

/// INFERRED: a spell that the client does not have gives no icon.
#[cfg(not(feature = "retail-12-1-5"))]
#[test]
fn a_section_with_an_unknown_spell_has_no_ability_icon() {
    env()
        .exec(
            r#"
            local section = C_EncounterJournal.GetSectionInfo(9310)
            assert(section.spellID == 155565, section.spellID)
            assert(section.abilityIcon == nil, section.abilityIcon)
            "#,
        )
        .unwrap();
}

#[test]
fn encounter_journal_search_surface_is_available_and_empty() {
    let env = env();
    env.exec(
        r#"
        assert(type(EJ_EndSearch) == "function")
        assert(type(EJ_ClearSearch) == "function")
        assert(type(EJ_SetSearch) == "function")
        assert(type(EJ_GetSearchSize) == "function")
        assert(type(EJ_GetSearchProgress) == "function")
        assert(type(EJ_GetNumSearchResults) == "function")
        assert(type(EJ_GetSearchResult) == "function")
        assert(type(EJ_IsSearchFinished) == "function")

        EJ_SetSearch("fyrakk")
        EJ_EndSearch()
        EJ_ClearSearch()

        assert(EJ_GetSearchSize() == 0)
        assert(EJ_GetSearchProgress() == 0)
        assert(EJ_GetNumSearchResults() == 0)
        assert(EJ_GetSearchResult(1) == nil)
        assert(EJ_IsSearchFinished() == true)
        "#,
    )
    .unwrap();
}

#[test]
fn get_section_info_matches_section_info_shape() {
    let env = env();
    env.exec(
        r#"
        local info = C_EncounterJournal.GetSectionInfo(820)
        assert(type(info.abilityIcon) == "number", "section info should expose abilityIcon")
        assert(type(info.startsOpen) == "boolean", "section info should expose startsOpen")
        assert(info.iconFlags == nil, "section icon flags belong to GetSectionIconFlags")
        "#,
    )
    .unwrap();
}

// ---------------------------------------------------------------------------
// GetInstanceForGameMap
// ---------------------------------------------------------------------------

#[test]
fn get_instance_for_game_map_resolves_journal_instances_from_game_maps() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local function show(mapID)
                return tostring(C_EncounterJournal.GetInstanceForGameMap(mapID))
            end
            return table.concat({ show(2810), show(429), show(0), show(999999) }, " ")
            "#,
        )
        .unwrap();
    // Manaforge Omega; Dire Maul's three wings share map 429 and the lowest
    // journal instance (Capital Gardens) wins; map 0 and unknown maps give nil.
    // The clients with the old world have no journal.
    let expected = if wow_ui_sim::client_profile::ACTIVE.has_vanilla_world() {
        "nil nil nil nil"
    } else {
        "1302 230 nil nil"
    };
    assert_eq!(result, expected);
}

#[test]
fn encounter_completion_reads_supplied_map_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetEncounterJournalMapEncounters(84, {
            {encounterID=101,mapX=0.25,mapY=0.5,completed=true},
            {encounterID=202,mapX=0.75,mapY=0.5,completed=false},
        })
        assert(C_EncounterJournal.IsEncounterComplete(101) == true)
        assert(C_EncounterJournal.IsEncounterComplete(202) == false)
        assert(C_EncounterJournal.IsEncounterComplete(303) == false)
        local rows = C_EncounterJournal.GetEncountersOnMap(84)
        assert(#rows == 2 and rows[1].encounterID == 101 and rows[2].encounterID == 202)
        A_Admin.SetEncounterJournalMapEncounters(84, {
            {encounterID=202,mapX=0.75,mapY=0.5,completed=true},
        })
        assert(C_EncounterJournal.IsEncounterComplete(101) == false)
        assert(C_EncounterJournal.IsEncounterComplete(202) == true)
        assert(#C_EncounterJournal.GetEncountersOnMap(84) == 1)
    "#,
    )
    .unwrap();
}

#[test]
fn a_map_encounter_has_its_place_and_its_journal_row() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local encounter = select(3, EJ_GetEncounterInfoByIndex(1, 63))
        local journal = { EJ_GetEncounterInfo(encounter) }
        A_Admin.SetEncounterJournalMapEncounters(291, {
            {encounterID=encounter,mapX=0.25,mapY=0.5,completed=false},
        })
        assert(select("#", EJ_GetMapEncounter(291, 1)) == 0, "another map answers only the journal")
        assert(select("#", EJ_GetMapEncounter(291, 2, true)) == 0)
        assert(select("#", EJ_GetMapEncounter(291, 1, true)) == 11)
        local x, y, instance, name, _, id = EJ_GetMapEncounter(291, 1, true)
        assert(x == 0.25 and y == 0.5 and instance == journal[6])
        assert(name == journal[1] and id == encounter)
        local ok, message = pcall(EJ_GetMapEncounter, 291)
        assert(not ok)
        assert(message:find("Usage: EJ_GetMapEncounter(mapID, index, fromJournal", 1, true))
        "##,
    )
    .unwrap();
}

/// The public levels of a raid item at the four difficulties (Wowhead, 2027-01-01). The stock loot
/// row gives the link of the journal to the tooltip.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_loot_link_has_the_level_of_the_difficulty() {
    let env = env();
    env.exec(
        r#"
        EJ_SelectInstance(1314)
        local function linkOf(wanted)
            for index = 1, EJ_GetNumLoot() do
                local info = C_EncounterJournal.GetLootInfoByIndex(index)
                if info.itemID == wanted then return info.link end
            end
        end
        local function levelLine(data)
            for _, line in ipairs(data.lines) do
                local level = line.leftText and line.leftText:match('^Item Level (%d+)')
                if level then return tonumber(level) end
            end
        end
        for difficulty, expected in pairs({[17] = {4, 237, 3608}, [14] = {3, 250, 3607}, [15] = {5, 263, 3606}, [16] = {6, 276, 3605}}) do
            local context, level, tuning = unpack(expected)
            EJ_SetDifficulty(difficulty)
            local link = linkOf(249343)
            assert(link:find(':' .. context .. ':1:3524:1:28:' .. tuning .. ':', 1, true), link)
            assert(C_Item.GetDetailedItemLevelInfo(link) == level, link)
            assert(levelLine(C_TooltipInfo.GetHyperlink(link)) == level, link)
            assert(levelLine(C_TooltipInfo.GetItemByID(249343, nil, context)) == level, context)
        end
        local plain = C_EncounterJournal.GetLootInfo(249343).link
        local specialization = C_SpecializationInfo.GetSpecializationInfo(C_SpecializationInfo.GetSpecialization())
        local character = '::::::::' .. UnitLevel('player') .. ':' .. specialization
        assert(plain:find(character .. ':::1:3524:', 1, true), plain)
        assert(not plain:find(':28:', 1, true), plain)
        "#,
    )
    .expect("the levels of the difficulties");
}

/// The level of a dungeon item for a keystone of +10 and of +2 (Wowhead, 2027-01-01).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_preview_level_is_the_keystone_level_of_the_walk() {
    let env = env();
    env.exec(
        r#"
        local function level()
            return (C_Item.GetDetailedItemLevelInfo('item:273796::::::::90:70::16:1:3524'))
        end
        EJ_SelectInstance(1314)
        EJ_SetDifficulty(8)
        assert(level() == 292, level())
        C_EncounterJournal.SetPreviewMythicPlusLevel(10)
        assert(level() == 305, level())
        C_EncounterJournal.SetPreviewMythicPlusLevel(0)
        assert(level() == 292, level())
        "#,
    )
    .expect("the keystone level");
}
