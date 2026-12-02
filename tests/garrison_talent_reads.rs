#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const UNKNOWN_RECORDS: &str = r#"
    local unknown = 2147483647
    assert(select('#', C_Garrison.GetTalentTreeInfo(unknown)) == 1)
    assert(select('#', C_Garrison.GetTalentInfo(unknown)) == 1)
    local tree = C_Garrison.GetTalentTreeInfo(unknown)
    assert(tree.treeID == 0 and tree.title == '' and #tree.talents == 0)
    assert(tree.featureType == 0 and tree.featureSubtype == 0)
    assert(tree.isClassAgnostic == false and tree.isThemed == false)
    local talent = C_Garrison.GetTalentInfo(unknown)
    assert(talent.id == 0 and talent.treeID == 0 and talent.name == '' and talent.description == '')
    assert(talent.tier == 0 and talent.uiOrder == 0 and talent.type == 0)
    assert(talent.talentRank == 0 and talent.talentMaxRank == 0)
    assert(talent.researchDuration == 0 and talent.startTime == 0 and talent.timeRemaining == 0)
    assert(talent.selected == false and talent.researched == false and talent.isBeingResearched == false)
    assert(#talent.researchCurrencyCosts == 0 and talent.talentAvailability == nil)
"#;

#[test]
fn unknown_garrison_talent_ids_return_initialized_records() {
    WowLuaEnv::new().unwrap().exec(UNKNOWN_RECORDS).unwrap();
}

#[cfg(feature = "client-retail")]
const CLASS_HALL_ROWS: &str = r#"
    local tree = C_Garrison.GetTalentTreeInfo(119)
    assert(tree.treeID == 119 and not tree.isClassAgnostic and #tree.talents == 13)
    local rows = {}
    for _, row in ipairs(tree.talents) do rows[row.id] = row end
    assert(rows[391].name == "Light's Favor" and rows[401].name == "Legends of the Righteous")
    local candidate = rows[393]
    local standalone = C_Garrison.GetTalentInfo(393)
    assert(candidate.treeID == 119 and standalone.treeID == 119)
    assert(candidate.tier == 1 and standalone.tier == 1)
    assert(candidate.icon == standalone.icon and candidate.uiOrder == standalone.uiOrder)
    assert(candidate.talentMaxRank == 1 and standalone.talentMaxRank == 1)
    assert(candidate.talentRank == 0 and not candidate.researched and not candidate.selected)
    local ability = C_Garrison.GetTalentInfo(1075).ability
    assert(ability.id == 1274 and ability.name == 'Forward Planning' and ability.icon == 237451)
    local socket = C_Garrison.GetTalentInfo(829).socketInfo
    assert(socket.socketType == 2 and socket.socketSubtype == 2)
"#;

#[test]
#[cfg(feature = "client-retail")]
fn class_hall_catalog_preserves_tier_and_linked_talent_data() {
    WowLuaEnv::new().unwrap().exec(CLASS_HALL_ROWS).unwrap();
}

#[cfg(feature = "client-retail")]
const RESEARCH_CLOCK: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetGarrisonTalentProgress([[{"observedAt":1700000300,"talents":{
        "1056":{"rank":0,"selected":true,"availability":0,"activeResearch":{"startTime":1700000000,"duration":900}},
        "1057":{"rank":1,"selected":false,"availability":7}}}]])
    local function firstInTree()
        for _, talent in ipairs(C_Garrison.GetTalentTreeInfo(308).talents) do
            if talent.id == 1056 then return talent end
        end
    end
    local first = firstInTree()
    assert(first.selected and not first.researched and first.isBeingResearched)
    assert(first.startTime == 1700000000 and first.researchDuration == 900 and first.timeRemaining == 600)
    local completed = C_Garrison.GetTalentInfo(1057)
    assert(completed.talentRank == 1 and completed.talentMaxRank == 1 and completed.researched and not completed.selected)
    A_Admin.AdvanceTime(599)
    assert(C_Garrison.GetTalentInfo(1056).timeRemaining == 1 and firstInTree().timeRemaining == 1)
    A_Admin.AdvanceTime(1)
    local expired = C_Garrison.GetTalentInfo(1056)
    assert(not expired.isBeingResearched and expired.startTime == 0 and expired.timeRemaining == 0)
    assert(expired.researchDuration == 3600 and not expired.researched)
    assert(#expired.researchCurrencyCosts == 2)
    assert(expired.researchCurrencyCosts[1].currencyType == 1813 and expired.researchCurrencyCosts[1].currencyQuantity == 1000)
    assert(expired.researchCurrencyCosts[2].currencyType == 1810 and expired.researchCurrencyCosts[2].currencyQuantity == 1)
"#;

#[test]
#[cfg(feature = "client-retail")]
fn garrison_talent_tree_and_standalone_reads_share_live_research_clock() {
    WowLuaEnv::new().unwrap().exec(RESEARCH_CLOCK).unwrap();
}
