#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;

const CASE: &str = r#"
    A_Admin.SetUnitObservations([[{"units":{
        "player":{"showName":true,"widgetSet":17,"widgetsOnly":true,"pvpClassification":2,"mercenary":true,"pvpSanctuary":false,"chromieTimeId":3,"inPartyShard":true},
        "target":{"showName":false,"widgetSet":42,"widgetsOnly":false,"pvpClassification":1,"mercenary":false,"pvpSanctuary":true,"chromieTimeId":4,"inPartyShard":false}}}]])
    assert(UnitShouldDisplayName('player') and not UnitShouldDisplayName('target'))
    assert(UnitNameplateShowsWidgetsOnly('player') and not UnitNameplateShowsWidgetsOnly('target'))
    assert(UnitWidgetSet('player') == 17 and UnitWidgetSet('target') == 42)
    assert(UnitPvpClassification('player') == 2 and UnitPvpClassification('target') == 1)
    assert(UnitIsMercenary('player') and not UnitIsMercenary('target'))
    assert(not UnitIsPVPSanctuary('player') and UnitIsPVPSanctuary('target'))
    assert(UnitChromieTimeID('player') == 3 and UnitChromieTimeID('target') == 4)
    assert(UnitInPartyShard('player') and not UnitInPartyShard('target'))
    local reason = Enum.PhaseReason.Sharding
    assert(PartyUtil.GetPhasedReasonString(reason, 'target') == PARTY_PLAYER_SHARDED_TARGET_NOT_IN_PARTY_PHASE)
    A_Admin.SetUnitObservations([[{"units":{"player":{"inPartyShard":false},"target":{"inPartyShard":true}}}]])
    assert(PartyUtil.GetPhasedReasonString(reason, 'target') == PARTY_PLAYER_SHARDED_NOT_IN_PARTY_SHARD)
    assert(not UnitNameplateShowsWidgetsOnly('player') and UnitWidgetSet('player') == nil)
    assert(UnitPvpClassification('player') == nil and not UnitIsMercenary('player'))
"#;

#[cfg(feature = "client-retail")]
const DIFFICULTY_CASE: &str = r#"
    A_Admin.SetUnitObservations([[{"units":{"player":{"questTrivialRange":7,"scalingQuestTrivialRange":5},"target":{"questTrivialRange":9,"scalingQuestTrivialRange":2}}}]])
    assert(UnitQuestTrivialLevelRange('player') == 7 and UnitQuestTrivialLevelRange('target') == 9)
    assert(UnitQuestTrivialLevelRangeScaling('player') == 5 and UnitQuestTrivialLevelRangeScaling('target') == 2)
    local playerLevel = UnitEffectiveLevel('player')
    assert(DifficultyUtil.GetRelativeDifficultyColor(playerLevel, playerLevel-6) == QuestDifficultyColors.standard)
    assert(DifficultyUtil.GetScalingQuestDifficultyColor(playerLevel-4) == QuestDifficultyColors.standard)
    A_Admin.SetUnitObservations([[{"units":{"player":{"questTrivialRange":5,"scalingQuestTrivialRange":2}}}]])
    assert(DifficultyUtil.GetRelativeDifficultyColor(playerLevel, playerLevel-6) == QuestDifficultyColors.trivial)
    assert(DifficultyUtil.GetScalingQuestDifficultyColor(playerLevel-4) == QuestDifficultyColors.trivial)
"#;

#[test]
fn supplied_unit_presentation_feeds_phase_consumer() {
    with_blizzard_addon_closure(&["Blizzard_FrameXMLUtil"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
        env.exec(CASE).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn supplied_quest_ranges_drive_difficulty_color() {
    with_blizzard_addon_closure(&["Blizzard_FrameXMLBase", "Blizzard_FrameXMLUtil"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
        env.exec(DIFFICULTY_CASE).unwrap();
    });
}
