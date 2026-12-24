// The Wrath cache has no Blizzard_SharedMapDataProviders.
#![cfg(not(feature = "client-wrath"))]

use std::path::PathBuf;

use crate::common::blizzard_addon_harness::{
    build_blizzard_addon_closure_env, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::loader::{
    BlizzardAddonOverride, discover_blizzard_addons_for_screen, find_toc_file,
};
#[cfg(feature = "client-retail")]
use wow_ui_sim::loader::{
    discover_all_blizzard_addons, discover_blizzard_startup_addons_for_screen, load_startup_addon,
    register_load_with_addons,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

#[path = "common/blizzard_addon_manifest.rs"]
mod blizzard_addon_manifest;
#[path = "common/toc_layout.rs"]
mod toc_layout;

#[cfg(feature = "client-retail")]
#[test]
fn original_area_label_tracks_loaded_pet_team_level() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_WorldMap"],
        &[],
        |env, _| {
            env.exec(PET_MAP_LABEL_SETUP).unwrap();
            for level in [2, 15] {
                let mut sim = env.state().borrow_mut();
                for pet in &mut sim.world.pets {
                    pet.level = level;
                }
                drop(sim);
                env.exec(&format!("CheckPetAreaLabel({level})")).unwrap();
            }
        },
    );
}

#[cfg(feature = "client-retail")]
const PET_MAP_LABEL_SETUP: &str = r#"
    SetCVar('showTamers', true)
    A_Admin.SetMapLevels(84, 0, 0, 10, 20)
    local label = CreateFrame('Frame', nil, UIParent, 'AreaLabelFrameTemplate')
    local map = {IsCanvasMouseFocus = function() return true end,
       GetMapID = function() return 13 end,
       GetNormalizedCursorPosition = function() return 0.435, 0.755 end}
    label.dataProvider = {GetMap = function() return map end}
    -- tooltip-320b: slots 1/2 are locked until spell 119467 is known
    -- and achievement 7433 is earned (Blizzard_PetCollection.lua:7-11).
    A_Admin.LearnSpell(119467); A_Admin.EarnAchievement(7433)
    local ids = C_PetJournal.GetOwnedPetIDs()
    C_PetJournal.SetPetLoadOutInfo(1, ids[1])
    C_PetJournal.SetPetLoadOutInfo(2, ids[2])
    assert(C_PetJournal.GetPetLoadOutInfo(1) == ids[1])
    assert(C_PetJournal.GetPetLoadOutInfo(2) == ids[2])
    function CheckPetAreaLabel(level)
        label:OnUpdate()
        local color = level < 10 and GetRelativeDifficultyColor(level, 12) or QuestDifficultyColors.difficult
        assert(label.Description:GetText() == WORLD_MAP_WILDBATTLEPET_LEVEL..RGBTableToColorCode(color)..'(10-20)'..FONT_COLOR_CODE_CLOSE)
    end
"#;

const ROOT_ADDON: &str = "Blizzard_SharedMapDataProviders";
const IMPLICIT_DEPENDENCIES: &[&str] = &[
    "Blizzard_SharedXML",
    "Blizzard_MapCanvas",
    "Blizzard_ChatFrameBase",
];
const ADDON_OVERRIDES: &[BlizzardAddonOverride<'static>] = &[BlizzardAddonOverride {
    addon: ROOT_ADDON,
    extra_roots: IMPLICIT_DEPENDENCIES,
}];

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn map_data_providers_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_SharedMapDataProviders")
}

fn map_data_providers_toc() -> PathBuf {
    find_toc_file(&map_data_providers_dir()).expect("Blizzard_SharedMapDataProviders TOC resolves")
}

const PROVIDER_MIXINS: &[&str] = &[
    "AreaLabelDataProviderMixin",
    "AreaPOIDataProviderMixin",
    "AreaPOIEventDataProviderMixin",
    "BattlefieldFlagDataProviderMixin",
    "BonusObjectiveDataProviderMixin",
    "ClickToZoomDataProviderMixin",
    "ContentTrackingDataProviderMixin",
    "ContributionCollectorDataProviderMixin",
    "DeathMapDataProviderMixin",
    "DelveEntranceDataProviderMixin",
    "DigSiteDataProviderMixin",
    "DragonridingRaceDataProviderMixin",
    "DungeonEntranceDataProviderMixin",
    "EncounterJournalDataProviderMixin",
    "FlightPointDataProviderMixin",
    "FogOfWarDataProviderMixin",
    "GarrisonPlotDataProviderMixin",
    "GossipDataProviderMixin",
    "GroupMembersDataProviderMixin",
    "InvasionDataProviderMixin",
    "MapExplorationDataProviderMixin",
    "MapHighlightDataProviderMixin",
    "MapLinkDataProviderMixin",
    "NeighborhoodMapDataProviderMixin",
    "PetTamerDataProviderMixin",
    "PlunderstormCircleDataProviderMixin",
    "QuestBlobDataProviderMixin",
    "QuestDataProviderMixin",
    "QuestOfferDataProviderMixin",
    "QuestSessionDataProviderMixin",
    "ScenarioDataProviderMixin",
    "SelectableGraveyardDataProviderMixin",
    "SuperTrackWaypointDataProviderMixin",
    "VehicleDataProviderMixin",
    "VignetteDataProviderMixin",
    "WaypointLocationDataProviderMixin",
    "WorldQuestDataProviderMixin",
    "ZoneLabelDataProviderMixin",
];

const SHARED_PIN_MIXINS: &[&str] = &[
    "BaseMapPoiPinMixin",
    "AreaPOIPinMixin",
    "AreaPOIEventPinMixin",
    "BattlefieldFlagMixin",
    "BonusObjectivePinMixin",
    "ContentTrackingPinMixin",
    "ContributionCollectorPinMixin",
    "DelveEntrancePinMixin",
    "DigSitePinMixin",
    "DragonridingRacePinMixin",
    "DungeonEntrancePinMixin",
    "EncounterJournalPinMixin",
    "EncounterMapTrackingPinMixin",
    "FlightPointPinMixin",
    "FogOfWarPinMixin",
    "GarrisonPlotPinMixin",
    "GossipPinMixin",
    "IconWithHeightIndicatorMapPinMixin",
    "MapExplorationPinMixin",
    "MapHighlightPinMixin",
    "MapLinkPinMixin",
    "PetTamerPinMixin",
    "PlunderstormInnerCirclePinMixin",
    "PlunderstormOuterCirclePinMixin",
    "QuestBlobPinMixin",
    "QuestPinMixin",
    "ScenarioBlobPinMixin",
    "ScenarioPinMixin",
    "SelectableGraveyardPinMixin",
    "SuperTrackWaypointPinMixin",
    "SuperTrackablePinMixin",
    "ThreatObjectivePinMixin",
    "VehiclePinMixin",
    "VignettePinMixin",
    "WaypointLocationPinMixin",
    "WorldQuestPinMixin",
];

/// Forever's Mainline TOC line 29 excludes EncounterJournalDataProvider.xml for camelot.
const FOREVER_ABSENT_MIXINS: &[&str] = &[
    "EncounterJournalDataProviderMixin",
    "EncounterJournalPinMixin",
    "EncounterMapTrackingPinMixin",
];

/// No file of the Mists, Era or Anniversary UI defines these. Their
/// Blizzard_SharedMapDataProviders_Mists.toc and _Classic.toc do not list the files.
const CLASSIC_ABSENT_MIXINS: &[&str] = &[
    "AreaPOIEventDataProviderMixin",
    "ContentTrackingDataProviderMixin",
    "DelveEntranceDataProviderMixin",
    "DragonridingRaceDataProviderMixin",
    "NeighborhoodMapDataProviderMixin",
    "PlunderstormCircleDataProviderMixin",
    "QuestOfferDataProviderMixin",
    "QuestSessionDataProviderMixin",
    "SuperTrackWaypointDataProviderMixin",
    "WaypointLocationDataProviderMixin",
    "AreaPOIEventPinMixin",
    "ContentTrackingPinMixin",
    "DelveEntrancePinMixin",
    "DragonridingRacePinMixin",
    "EncounterMapTrackingPinMixin",
    "IconWithHeightIndicatorMapPinMixin",
    "PlunderstormInnerCirclePinMixin",
    "PlunderstormOuterCirclePinMixin",
    "SuperTrackWaypointPinMixin",
    "SuperTrackablePinMixin",
    "ThreatObjectivePinMixin",
    "WaypointLocationPinMixin",
];

/// The Era and Anniversary _Classic.toc also omits QuestBlobDataProvider.xml and
/// ScenarioDataProvider.xml, which the Mists TOC lists.
const VANILLA_ABSENT_MIXINS: &[&str] = &[
    "QuestBlobDataProviderMixin",
    "ScenarioDataProviderMixin",
    "QuestBlobPinMixin",
    "ScenarioBlobPinMixin",
    "ScenarioPinMixin",
];

fn is_absent_on_active_client(mixin: &str) -> bool {
    if toc_layout::forever() {
        return FOREVER_ABSENT_MIXINS.contains(&mixin);
    }
    toc_layout::classic_cache()
        && (CLASSIC_ABSENT_MIXINS.contains(&mixin)
            || (!toc_layout::mists() && VANILLA_ABSENT_MIXINS.contains(&mixin)))
}

fn load_map_data_providers_closure() -> WowLuaEnv {
    let (env, _) =
        build_blizzard_addon_closure_env(&blizzard_ui_dir(), &[ROOT_ADDON], ADDON_OVERRIDES);
    env.apply_post_load_workarounds();
    env
}

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const TAXI_MAP_ADDON_OVERRIDES: &[BlizzardAddonOverride<'static>] = &[
    BlizzardAddonOverride {
        addon: "Blizzard_FlightMap",
        extra_roots: &[
            "Blizzard_FrameXML",
            "Blizzard_UIParentPanelManager",
            "Blizzard_SharedXML",
        ],
    },
    BlizzardAddonOverride {
        addon: "Blizzard_WorldMap",
        extra_roots: &[
            "Blizzard_FrameXML",
            "Blizzard_UIParentPanelManager",
            "Blizzard_SharedXML",
        ],
    },
];

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CONTRIBUTION_COLLECTOR_INPUT_LUA: &str = r#"
A_Admin.SetContributionCollectors({
    { mapID=2248, areaPoiID=901, collectorCreatureID=301, name="Collector Alpha", atlasName="TaxiNode", x=0.2, y=0.3,
      contributions={{ contributionID=401, name="Contribution Alpha", state=1, amount=0.5,
        nextStateTime=123.5, startTime=100, description="Alpha description",
        result=Enum.ContributionResult.Success, orderIndex=1, active=false, rewardQuestID=0,
        buffs={12345},
        appearance={ stateName="Progress", stateColor={r=0.2, g=0.4, b=0.6}, tooltipLine="%.0f%%",
          tooltipUseTimeRemaining=false, statusBarAtlas="Status", borderAtlas="Border", bannerAtlas="Banner" } }} },
    { mapID=2248, areaPoiID=902, collectorCreatureID=302, name="Collector Beta", atlasName="TaxiNode", x=0.7, y=0.8,
      contributions={{ contributionID=402, name="Contribution Beta", state=2, amount=0.75,
        nextStateTime=234.5, startTime=200, description="Beta description",
        result=Enum.ContributionResult.FailedConditionCheck, orderIndex=2, active=false,
        rewardQuestID=0 }} },
    { mapID=9999, areaPoiID=903, collectorCreatureID=303, name="Other Map", atlasName="TaxiNode", x=0.5, y=0.5 },
})
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CONTRIBUTION_COLLECTOR_REFRESH_LUA: &str = r#"
WorldMapFrame:SetMapID(2249)
local provider = CreateFromMixins(ContributionCollectorDataProviderMixin)
WorldMapFrame:AddDataProvider(provider)
WorldMapFrame:SetMapID(2248)
local names, areas = {}, {}
for pin in WorldMapFrame:EnumeratePinsByTemplate("ContributionCollectorPinTemplate") do
    names[pin.name] = pin.collectorCreatureID
    areas[pin.name] = pin.poiInfo.areaPoiID
end
return WorldMapFrame:GetNumActivePinsByTemplate("ContributionCollectorPinTemplate"),
       names["Collector Alpha"], names["Collector Beta"], names["Other Map"] ~= nil,
       areas["Collector Alpha"], areas["Collector Beta"]
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CONTRIBUTION_COLLECTOR_GETTERS_LUA: &str = r#"
local ids = { C_ContributionCollector.GetManagedContributionsForCreatureID(301) }
local state, amount, nextStateTime, startTime = C_ContributionCollector.GetState(ids[1])
local appearance = C_ContributionCollector.GetContributionAppearance(ids[1], state)
local buffs = { C_ContributionCollector.GetBuffs(ids[1]) }
return ids[1], C_ContributionCollector.GetName(ids[1]), state, amount, nextStateTime, startTime,
       appearance.stateName, appearance.tooltipLine, #buffs, buffs[1]
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const TAXI_MAP_NODE_INPUT_LUA: &str = r#"
A_Admin.SetTaxiMapNodes({
    { mapID=2248, nodeID=101, name="Node Alpha", atlasName="TaxiNode", textureKit="", faction=0,
      x=0.25, y=0.75, state=2, slotIndex=1, isUndiscovered=false,
      useSpecialIcon=false, isMapLayerTransition=false },
    { mapID=2248, nodeID=102, name="Node Beta", atlasName="TaxiNode", textureKit="", faction=0,
      x=0.75, y=0.25, state=2, slotIndex=2, isUndiscovered=false,
      useSpecialIcon=false, isMapLayerTransition=false },
    { mapID=9999, nodeID=103, name="Other Map", atlasName="TaxiNode", textureKit="", faction=0,
      x=0.5, y=0.5, state=2, slotIndex=3, isUndiscovered=false,
      useSpecialIcon=false, isMapLayerTransition=false },
})
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const TAXI_MAP_REFRESH_LUA: &str = r#"
FlightMapFrame:SetMapID(TEST_TAXI_MAP)
WorldMapFrame:SetMapID(TEST_TAXI_MAP)

local flightProvider = CreateFromMixins(FlightMap_FlightPathDataProviderMixin)
FlightMapFrame:AddDataProvider(flightProvider)
flightProvider:RefreshAllData()

local sharedProvider = CreateFromMixins(FlightPointDataProviderMixin)
WorldMapFrame:AddDataProvider(sharedProvider)
sharedProvider:RefreshAllData()

local flightPins, sharedPins = {}, {}
for pin in FlightMapFrame:EnumeratePinsByTemplate("FlightMap_FlightPointPinTemplate") do
    flightPins[pin.taxiNodeData.name] = true
end
for pin in WorldMapFrame:EnumeratePinsByTemplate("FlightPointPinTemplate") do
    sharedPins[pin.poiInfo.name] = true
end

return FlightMapFrame:GetNumActivePinsByTemplate("FlightMap_FlightPointPinTemplate"),
       flightPins["Node Alpha"] == true, flightPins["Node Beta"] == true,
       WorldMapFrame:GetNumActivePinsByTemplate("FlightPointPinTemplate"),
       sharedPins["Node Alpha"] == true, sharedPins["Node Beta"] == true,
       C_TaxiMap.ShouldMapShowTaxiNodes(TEST_TAXI_ZONE), C_TaxiMap.ShouldMapShowTaxiNodes(9999),
       C_TaxiMap.ShouldMapShowTaxiNodes(7777)
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn load_taxi_map_addon_closure() -> (WowLuaEnv, Vec<String>) {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let (map_id, zone_id) = if cfg!(feature = "client-wowforever") {
        (1436, 1426)
    } else {
        (2248, 1)
    };
    env.exec(&format!("TEST_TAXI_MAP={map_id}; TEST_TAXI_ZONE={zone_id}"))
        .unwrap();
    let input = TAXI_MAP_NODE_INPUT_LUA.replace("2248", &map_id.to_string());
    env.exec(&input)
        .expect("supply taxi nodes before loading the UI consumers");
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &[
            "Blizzard_GameTooltip",
            "Blizzard_FlightMap",
            "Blizzard_WorldMap",
        ],
        TAXI_MAP_ADDON_OVERRIDES,
    );
    env.apply_post_load_workarounds();
    (env, loaded)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn world_map_taxi_pins_apply_projection_and_art_priority() {
    let (env, _) = load_taxi_map_addon_closure();
    env.exec(WORLD_TAXI_PROJECTION).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const WORLD_TAXI_PROJECTION: &str = r#"
local map = TEST_TAXI_MAP
WorldMapFrame:SetMapID(map)
local provider = CreateFromMixins(FlightPointDataProviderMixin)
WorldMapFrame:AddDataProvider(provider)
local function node(slot, x, y)
    return {mapID=map,nodeID=900+slot,name='Node '..slot,atlasName='Ignored',textureKit='',
        faction=0,x=x,y=y,state=2,slotIndex=slot,isUndiscovered=false,
        useSpecialIcon=false,isMapLayerTransition=false}
end
for _, delta in ipairs({.0625, .125}) do
    local a,b,c = node(1,.25,.75),node(2,.75,.25),node(3,.9375,.0625)
    a.isUndiscovered=true; a.useSpecialIcon=true
    b.useSpecialIcon=true; b.textureKit="FlightMaster_VindicaarArgus"
    c.faction=UnitFactionGroup('player')=='Horde' and 1 or 2
    for _, n in ipairs({a,b,c}) do n.worldMapXOffset=delta; n.worldMapYOffset=delta end
    local d,e,f,g = node(4,.2,.2),node(5,.2,.2),node(6,.2,.2),node(7,.2,.2)
    d.worldMapNodeFlag=false; e.worldMapConditionMet=false
    f.projectionMapID=0; g.projectionStatus=1
    A_Admin.SetTaxiMapNodes({a,b,c,d,e,f,g})
    local data = C_TaxiMap.GetTaxiNodesForMap(map)
    assert(#data==3, 'world projection must reject four independent candidates')
    local fields={nodeID=true,position=true,name=true,atlasName=true,faction=true,textureKit=true,isUndiscovered=true}
    for _, n in ipairs(data) do
        local count=0; for k in pairs(n) do assert(fields[k], k); count=count+1 end
        assert(count==7)
    end
    provider:RefreshAllData()
    local pins={}
    for pin in WorldMapFrame:EnumeratePinsByTemplate('FlightPointPinTemplate') do pins[pin.poiInfo.nodeID]=pin end
    assert(WorldMapFrame:GetNumActivePinsByTemplate('FlightPointPinTemplate')==3)
    local factionAtlas=c.faction==1 and 'TaxiNode_Horde' or 'TaxiNode_Alliance'
    for i, atlas in ipairs({'TaxiNode_Undiscovered','TaxiNode_Special',factionAtlas}) do
        local pin=assert(pins[900+i]); local n=({a,b,c})[i]; local x,y=pin:GetPosition()
        assert(pin.poiInfo.atlasName==atlas and pin.poiInfo.isUndiscovered==(i==1))
        assert(x==n.x+delta and y==n.y-delta)
    end
    assert(pins[902].Texture:GetAtlas()=="FlightMaster_VindicaarArgus-TaxiNode_Special")
    local flight=C_TaxiMap.GetAllTaxiNodes(map)
    assert(#flight==7 and flight[1].position.x==a.x and flight[2].position.y==b.y)
    assert(TaxiNodePosition(1)==a.x and select(2,TaxiNodePosition(2))==b.y)
end
A_Admin.SetTaxiMapNodes({}); provider:RefreshAllData()
assert(type(C_TaxiMap.GetTaxiNodesForMap(map))=='table' and #C_TaxiMap.GetTaxiNodesForMap(map)==0)
assert(WorldMapFrame:GetNumActivePinsByTemplate('FlightPointPinTemplate')==0)
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn flight_map_hover_displays_profile_rounded_fares() {
    let (env, _) = load_taxi_map_addon_closure();
    let expected = if cfg!(feature = "client-wowforever") {
        (5, 16777217)
    } else {
        (4, 16777216)
    };
    env.exec(&format!(
        "ExpectedHalf={}; ExpectedPrecision={}",
        expected.0, expected.1
    ))
    .unwrap();
    env.exec(FLIGHT_MAP_FARES).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const FLIGHT_MAP_FARES: &str = r#"
local map=TEST_TAXI_MAP
FlightMapFrame:SetMapID(map)
local provider=CreateFromMixins(FlightMap_FlightPathDataProviderMixin)
FlightMapFrame:AddDataProvider(provider)
local function node(slot,cost)
    return {mapID=map,nodeID=900+slot,name='Node '..slot,atlasName='TaxiNode',textureKit='',
        faction=0,x=.125*slot,y=.25,state=slot==1 and 0 or 1,slotIndex=slot,isUndiscovered=false,
        useSpecialIcon=false,isMapLayerTransition=false,cost=cost,routes={{sourceSlot=1,destinationSlot=slot}}}
end
SetCVar('colorblindMode','0')
for _, row in ipairs({{4.5,ExpectedHalf},{16777217,ExpectedPrecision},{0,0},{nil,0}}) do
    A_Admin.SetTaxiMapNodes({node(1,0),node(2,row[1])}); provider:RefreshAllData()
    local target
    for pin in FlightMapFrame:EnumeratePinsByTemplate('FlightMap_FlightPointPinTemplate') do
        if pin.taxiNodeData.slotIndex==2 then target=pin end
    end
    assert(target and select('#',TaxiNodeCost(2))==1 and TaxiNodeCost(2)==row[2])
    target:OnMouseEnter()
    assert(GameTooltipTextLeft1:GetText()=='Node 2')
    if row[2]>0 then
        assert(GameTooltip:NumLines()==2 and GameTooltipTextLeft2:GetText()==MoneyFormatterUtil.FormatMoney(row[2], GameTooltipMoneyFormat))
    else assert(GameTooltip:NumLines()==1) end
    target:OnMouseLeave()
    A_Admin.SetTaxiMapNodes({node(1,0)})
    assert(not pcall(TaxiNodeCost,2) and not pcall(TaxiNodeCost,0))
    assert(not pcall(target.OnMouseEnter,target), 'stale consumer slot must reject')
end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const GOSSIP_MAP_OVERRIDES: &[BlizzardAddonOverride<'static>] = &[BlizzardAddonOverride {
    addon: "Blizzard_WorldMap",
    extra_roots: &["Blizzard_FrameXML", "Blizzard_UIParentPanelManager"],
}];

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const GOSSIP_MAP_REFRESH_LUA: &str = r#"
local provider = CreateFromMixins(GossipDataProviderMixin)
WorldMapFrame:AddDataProvider(provider)
local function readGossipPin(mapID)
    WorldMapFrame:SetMapID(mapID)
    provider:RefreshAllData()
    local pin = WorldMapFrame:EnumeratePinsByTemplate("GossipPinTemplate")()
    if not pin then return 0, "", -1, -1 end
    local x, y = pin:GetPosition()
    return WorldMapFrame:GetNumActivePinsByTemplate("GossipPinTemplate"), pin.poiInfo.name, x, y
end
local countA, nameA, xA, yA = readGossipPin(2248)
local infoA = C_GossipInfo.GetPoiInfo(2248, 401)
local countB, nameB, xB, yB = readGossipPin(84)
local infoB = C_GossipInfo.GetPoiInfo(84, 402)
return countA, nameA, xA, yA, infoA.atlasName, infoA.textureIndex,
       countB, nameB, xB, yB, infoB.atlasName, infoB.textureIndex
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn load_gossip_map_addon_closure() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    env.exec(
        "A_Admin.SetGossipPoi(2248, 401, 'North Gossip', 0.2, 0.8, 'TaxiNode', 3); A_Admin.SetGossipPoi(84, 402, 'South Gossip', 0.7, 0.3, 'TaxiNode', 7)",
    )
    .expect("supply map-specific gossip POIs before loading Blizzard consumers");
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_SharedMapDataProviders", "Blizzard_WorldMap"],
        GOSSIP_MAP_OVERRIDES,
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_FrameXML"));
    assert!(loaded.iter().any(|name| name == ROOT_ADDON));
    assert!(loaded.iter().any(|name| name == "Blizzard_WorldMap"));
    env.apply_post_load_workarounds();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn gossip_map_provider_refreshes_the_supplied_poi_for_each_map() {
    let env = load_gossip_map_addon_closure();
    let observed: (
        i32,
        String,
        f64,
        f64,
        String,
        i32,
        i32,
        String,
        f64,
        f64,
        String,
        i32,
    ) = env
        .eval(GOSSIP_MAP_REFRESH_LUA)
        .expect("original gossip provider should refresh pins on the real WorldMapFrame");
    assert_eq!(
        observed,
        (
            1,
            "North Gossip".into(),
            0.2,
            0.8,
            "TaxiNode".into(),
            3,
            1,
            "South Gossip".into(),
            0.7,
            0.3,
            "TaxiNode".into(),
            7
        )
    );
}

#[cfg(feature = "client-retail")]
const ENCOUNTER_MAP_INPUT_LUA: &str = r#"
A_Admin.SetEncounterJournalMapEncounters(2248, {
    { encounterID = 2519, mapX = 0.2, mapY = 0.8, completed = true },
})
A_Admin.SetEncounterJournalMapEncounters(84, {
    { encounterID = 2602, mapX = 0.7, mapY = 0.3, completed = false },
})
"#;

#[cfg(feature = "client-retail")]
const ENCOUNTER_MAP_REFRESH_LUA: &str = r#"
assert(CanShowEncounterJournal(), "encounter journal gate must be true")
assert(not Kiosk.IsEnabled() and C_AdventureJournal.CanBeShown())
assert(AdventureGuideUtil.IsAvailable())
local provider = CreateFromMixins(EncounterJournalDataProviderMixin)
WorldMapFrame:SetMapID(2248)
WorldMapFrame:AddDataProvider(provider)
local function observe(mapID)
    WorldMapFrame:SetMapID(mapID)
    provider:RefreshAllData()
    local pins = WorldMapFrame:EnumeratePinsByTemplate("EncounterJournalPinTemplate")
    local pin = pins()
    if not pin then return 0, -1, -1, false end
    local x, y = pin:GetPosition()
    return WorldMapFrame:GetNumActivePinsByTemplate("EncounterJournalPinTemplate"),
           x, y, pin.DefeatedOpacity:IsShown()
end
local countA, xA, yA, completeA = observe(2248)
local countB, xB, yB, completeB = observe(84)
return countA, xA, yA, completeA, countB, xB, yB, completeB,
       C_EncounterJournal.IsEncounterComplete(999999)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn adventure_guide_availability_controls_original_encounter_map_pins() {
    let env = load_encounter_journal_map_addon_closure();
    let (shown, unavailable, hidden, restored): (i64, bool, i64, i64) = env
        .eval(
            r#"
            assert(not Kiosk.IsEnabled())
            assert(AdventureGuideUtil.IsAvailable())
            local provider = CreateFromMixins(EncounterJournalDataProviderMixin)
            WorldMapFrame:SetMapID(2248)
            WorldMapFrame:AddDataProvider(provider)
            provider:RefreshAllData()
            local shown = WorldMapFrame:GetNumActivePinsByTemplate("EncounterJournalPinTemplate")
            A_Admin.SetAdventureJournalCanBeShown(false)
            local unavailable = AdventureGuideUtil.IsAvailable()
            assert(not CanShowEncounterJournal())
            provider:RefreshAllData()
            local hidden = WorldMapFrame:GetNumActivePinsByTemplate("EncounterJournalPinTemplate")
            A_Admin.SetAdventureJournalCanBeShown(true)
            assert(AdventureGuideUtil.IsAvailable())
            provider:RefreshAllData()
            local restored = WorldMapFrame:GetNumActivePinsByTemplate("EncounterJournalPinTemplate")
            return shown, unavailable, hidden, restored
        "#,
        )
        .expect("the original Adventure Guide gate controls encounter map pins");
    assert!(shown > 0);
    assert!(!unavailable);
    assert_eq!(hidden, 0);
    assert_eq!(restored, shown);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_adventure_guide_availability_controls_original_microbutton() {
    let ui = blizzard_ui_dir();
    let (env, loaded) = build_blizzard_addon_closure_env(
        &ui,
        &["Blizzard_FrameXMLUtil", "Blizzard_MicroMenu"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
    assert!(loaded.iter().any(|name| name == "Blizzard_MicroMenu"));
    env.exec(
        r#"
        assert(AdventureGuideUtil.IsAvailable())
        EJMicroButton:UpdateDisplay()
        assert(EJMicroButton:IsEnabled())
        A_Admin.SetAdventureJournalCanBeShown(false)
        assert(not AdventureGuideUtil.IsAvailable())
        EJMicroButton:UpdateDisplay()
        assert(not EJMicroButton:IsEnabled())
        A_Admin.SetAdventureJournalCanBeShown(true)
        assert(AdventureGuideUtil.IsAvailable())
        EJMicroButton:UpdateDisplay()
        assert(EJMicroButton:IsEnabled())
    "#,
    )
    .expect("the original Forever microbutton follows Adventure Guide availability");
}

#[cfg(feature = "client-retail")]
fn load_encounter_journal_map_addon_closure() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    env.exec(ENCOUNTER_MAP_INPUT_LUA)
        .expect("supply encounter map rows before startup and provider loading");
    load_normal_game_startup_addons(&env, &ui);
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &[
            "Blizzard_SharedMapDataProviders",
            "Blizzard_WorldMap",
            "Blizzard_ContentTracking",
        ],
        GOSSIP_MAP_OVERRIDES,
    );
    assert!(loaded.iter().any(|name| name == ROOT_ADDON));
    assert!(loaded.iter().any(|name| name == "Blizzard_WorldMap"));
    env.apply_post_load_workarounds();
    env
}

#[cfg(feature = "client-retail")]
fn load_normal_game_startup_addons(env: &WowLuaEnv, ui: &std::path::Path) {
    let addons = discover_all_blizzard_addons(ui);
    register_load_with_addons(&env.loader_env(), &addons);
    let startup = discover_blizzard_startup_addons_for_screen(ui, ScreenKind::Game);
    for addon in startup {
        let loaded = env
            .state()
            .borrow()
            .addons
            .iter()
            .any(|entry| entry.folder_name == addon.name && entry.loaded);
        if !loaded {
            load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
                .unwrap_or_else(|error| panic!("startup {}: {error}", addon.name));
        }
        if addon.name == "Blizzard_EnvironmentCleanup" {
            env.restore_post_cleanup_globals();
        }
    }
    env.sync_string_metatable_to_global_string();
}

#[cfg(feature = "client-retail")]
#[test]
fn encounter_journal_provider_positions_supplied_encounter_pins() {
    let env = load_encounter_journal_map_addon_closure();
    let pins: (i32, f64, f64, bool, i32, f64, f64, bool, bool) = env
        .eval(ENCOUNTER_MAP_REFRESH_LUA)
        .expect("original encounter-journal provider should position map pins");
    assert_eq!(pins, (1, 0.2, 0.8, true, 1, 0.7, 0.3, false, false));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn contribution_collector_provider_refreshes_pins_from_supplied_records() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    env.exec(CONTRIBUTION_COLLECTOR_INPUT_LUA)
        .expect("supply contribution collectors before loading the UI consumer");
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_SharedMapDataProviders", "Blizzard_WorldMap"],
        TAXI_MAP_ADDON_OVERRIDES,
    );
    env.apply_post_load_workarounds();
    assert_contribution_addons_loaded(&loaded);
    assert_contribution_pins(&env);
    assert_contribution_getters(&env);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_contribution_addons_loaded(loaded: &[String]) {
    for addon in [
        "Blizzard_FrameXML",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_WorldMap",
    ] {
        assert!(
            loaded.iter().any(|name| name == addon),
            "{addon} was not loaded"
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_contribution_pins(env: &WowLuaEnv) {
    let pins: (i32, i32, i32, bool, i32, i32) = env
        .eval(CONTRIBUTION_COLLECTOR_REFRESH_LUA)
        .expect("original contribution collector provider should refresh on WorldMapFrame");
    assert_eq!(pins, (2, 301, 302, false, 901, 902));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_contribution_getters(env: &WowLuaEnv) {
    let getters: (i32, String, i32, f64, f64, f64, String, String, i32, i32) = env
        .eval(CONTRIBUTION_COLLECTOR_GETTERS_LUA)
        .expect("supplied contribution getters should expose the collector records");
    assert_eq!(
        getters,
        (
            401,
            "Contribution Alpha".to_string(),
            1,
            0.5,
            123.5,
            100.0,
            "Progress".to_string(),
            "%.0f%%".to_string(),
            1,
            12345,
        )
    );
}

// INFERRED R88cr: Forever uses the mainline SoftCursor addon through FrameXML.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn taxi_map_providers_refresh_pins_from_supplied_nodes() {
    let (env, loaded) = load_taxi_map_addon_closure();
    for addon in [
        "Blizzard_UIParentPanelManager",
        "Blizzard_FrameXML",
        "Blizzard_SharedXML",
        "Blizzard_FlightMap",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_WorldMap",
    ] {
        assert!(
            loaded.iter().any(|name| name == addon),
            "{addon} was not loaded"
        );
    }
    if cfg!(feature = "client-wowforever") {
        assert!(
            loaded
                .iter()
                .any(|name| name == "Blizzard_GamepadSoftCursor"),
            "Forever FrameXML must load its mainline SoftCursor dependency"
        );
    }
    let observed: (i32, bool, bool, i32, bool, bool, bool, bool, bool) = env
        .eval(TAXI_MAP_REFRESH_LUA)
        .expect("original taxi map data providers should refresh on real map canvases");
    assert_eq!(observed, (2, true, true, 2, true, true, true, false, false));
}

post_wrath_ui_fixture! {
#[test]
fn find_toc_file_resolves_mainline_variant() {
    let resolved =
        find_toc_file(&map_data_providers_dir()).expect("SharedMapDataProviders TOC resolves");
    assert_eq!(
        resolved.file_name().and_then(|name| name.to_str()),
        Some(toc_layout::expected_toc_name("Blizzard_SharedMapDataProviders").as_str()),
        "find_toc_file resolves the active profile's SharedMapDataProviders TOC: Retail ships \
         `_Mainline.toc`, Mists `_Mists.toc`, and Era/Anniversary the `_Classic` companion"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_declares_load_on_demand_with_no_dependencies() {
    let toc = TocFile::from_file(&map_data_providers_toc()).expect("TOC parses");

    assert!(
        toc.is_load_on_demand(),
        "TOC must declare `## LoadOnDemand: 1` — the addon is loaded by the \
         WorldMapFrame and FlightMapFrame addons via explicit \
         C_AddOns.LoadAddOn(\"Blizzard_SharedMapDataProviders\") calls right \
         before they call `:AddDataProvider(CreateFromMixins(<ProviderMixin>))`. \
         Eager loading would inflate the working-set with ~90 mixin tables and \
         pin pool memory for data providers no map currently uses"
    );
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    assert!(!toc.is_glue_only());

    assert!(
        toc.dependencies().is_empty(),
        "TOC must declare zero hard Dependencies — the addon's mixins reference \
         globals (MapCanvasDataProviderMixin / MapCanvasPinMixin / \
         CVarMapCanvasDataProviderMixin / CreateFromMixins / \
         CreateAndInitFromMixin) that are guaranteed to be present at \
         load-on-demand time because the calling addon (Blizzard_WorldMap) is \
         already loaded with its own dependency graph satisfied. The lazy-load \
         pattern relies on the consumer's deps being live, NOT on this addon \
         declaring them"
    );
    assert!(toc.optional_deps().is_empty());
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_declares_account_saved_variable_for_glow_hub_quest_acknowledgements() {
    let toc = TocFile::from_file(&map_data_providers_toc()).expect("TOC parses");

    let saved = toc.saved_variables();
    if toc_layout::classic_cache() {
        assert!(
            saved.is_empty(),
            "the classic data-provider TOC declares no account SavedVariables. Got: {saved:?}"
        );
        assert!(toc.saved_variables_per_character().is_empty());
        return;
    }
    assert_eq!(
        saved.len(),
        1,
        "TOC must declare exactly 1 account-level SavedVariable — the GLOW_HUB \
         quest acknowledgement set is a per-account flag map keyed by quest ID, \
         remembering which level-up zone hub quests the player has dismissed the \
         glowing-pin tutorial highlight on. Got: {saved:?}"
    );
    assert_eq!(
        saved[0], "GLOW_HUB_QUESTS_ACKNOWLEDGED",
        "SavedVariable name must be exactly GLOW_HUB_QUESTS_ACKNOWLEDGED — \
         consumed by QuestDataProvider.lua's glow-hub pin highlight logic to \
         persist dismissal across sessions"
    );
    assert!(toc.saved_variables_per_character().is_empty());
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_lacks_screen_loads_only_in_game_screen() {
    let toc = TocFile::from_file(&map_data_providers_toc()).expect("TOC parses");

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "TOC must allow Game screen — `## AllowLoad: game` explicitly grants \
         in-game loads. Map data providers are in-game only because the \
         WorldMapFrame addon that consumes them is itself an in-game addon"
    );

    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        assert!(
            !toc.allows_screen(screen),
            "Glue screen {screen:?} must NOT be allowed — `## AllowLoad: game` \
             excludes glue screens, and the data-provider mixins reference \
             in-game-only globals (MapCanvasDataProviderMixin lives in \
             Blizzard_MapCanvas, an in-game addon)"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_raw_bytes_pin_lod_with_account_sv_and_mainline_game_type() {
    let raw = std::fs::read_to_string(map_data_providers_toc())
        .expect("SharedMapDataProviders TOC reads utf-8");

    if toc_layout::mists() {
        assert!(raw.contains("## Title: Blizzard_SharedMapDataProviders"));
        assert!(raw.contains("## Author: Blizzard Entertainment"));
        assert!(raw.contains("## LoadOnDemand: 1"));
        assert!(raw.contains("## AllowLoad: game"));
        assert!(raw.contains("## AllowLoadGameType: mists"));
        assert!(!raw.contains("## Version"));
    } else if toc_layout::classic_cache() {
        assert!(raw.contains("## Title: Blizzard Shared Map Data Providers"));
        assert!(raw.contains("## Author: Blizzard Entertainment"));
        assert!(raw.contains("## Version: 1.0"));
        assert!(raw.contains("## LoadOnDemand: 1"));
        assert!(raw.contains("## AllowLoad: game"));
        assert!(raw.contains("## AllowLoadGameType: vanilla, tbc"));
    } else {
        assert!(raw.contains("## Title: Blizzard Shared Map Data Providers"));
        assert!(raw.contains("## Author: Blizzard Entertainment"));
        assert!(raw.contains("## Version: 1.0"));
        assert!(raw.contains("## LoadOnDemand: 1"));
        assert!(raw.contains("## AllowLoad: game"));
        assert!(raw.contains("## AllowLoadGameType: mainline"));
        assert!(raw.contains("## SavedVariables: GLOW_HUB_QUESTS_ACKNOWLEDGED"));
    }
    assert!(!raw.contains("## SavedVariablesPerCharacter"));
    assert!(!raw.contains("## Dependencies"));
    assert!(!raw.contains("## RequiredDep"));
    assert!(!raw.contains("## OptionalDep"));
    assert!(!raw.contains("## DefaultState"));
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_body_lists_initialization_files_before_data_provider_xml_pairs() {
    let raw = std::fs::read_to_string(map_data_providers_toc()).expect("TOC reads utf-8");

    let body_lines: Vec<&str> = raw
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .collect();

    let first_three = &body_lines[..3];
    if toc_layout::classic_cache() {
        assert_eq!(
            first_three,
            [
                "SharedMapPoiTemplates.xml",
                "QuestDataProvider.xml",
                "GroupMembersDataProvider.xml",
            ],
            "the classic data-provider TOC starts with the shared POI templates and the quest \
             providers, without the mainline MapPinTags/FrameCloneManager prelude"
        );
        return;
    }
    assert_eq!(
        first_three,
        [
            "MapPinTags.lua",
            "FrameCloneManager.lua",
            "SharedMapPoiTemplates.xml",
        ],
        "TOC body MUST start with these 3 entries in order: (1) MapPinTags.lua \
         declares `_G.MapPinTags = EnumUtil.MakeEnum(\"QuestOffer\", \"Event\", \
         \"FlightPoint\", \"WorldQuest\", \"BonusObjective\", \
         \"IsSuppressible\")` — the enum every PinMixin's GetPinTags() returns \
         entries from. (2) FrameCloneManager.lua declares `_G.FrameCloneManager` \
         table with framePool/regionPool — used by WorldMapFrame's data provider \
         loop to clone pin-template frames cheaply. (3) SharedMapPoiTemplates.xml \
         registers the BaseMapPoi virtual templates that PinMixin XMLs inherit \
         from. Reordering would break: data provider XMLs reference \
         `inherits=\"BaseMapPoiTemplate\"` from SharedMapPoiTemplates.xml; \
         PinMixin OnLoad reads MapPinTags constants. Got: {first_three:?}"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_body_count_breakdown_matches_filesystem_layout() {
    let toc = TocFile::from_file(&map_data_providers_toc()).expect("TOC parses");

    let lua_count = toc
        .files
        .iter()
        .filter(|f| f.extension().is_some_and(|ext| ext == "lua"))
        .count();
    let xml_count = toc
        .files
        .iter()
        .filter(|f| f.extension().is_some_and(|ext| ext == "xml"))
        .count();

    if toc_layout::classic_cache() {
        if toc_layout::mists() {
            assert_eq!((lua_count, xml_count), (2, 32), "pinned Mists data-provider counts");
        } else {
            assert_eq!((lua_count, xml_count), (1, 30), "pinned Era/Anniversary data-provider counts");
        }
        return;
    }
    assert!(
        lua_count >= 5,
        "TOC must list at least 5 .lua entries: MapPinTags, FrameCloneManager, \
         AreaPOIEventDataProvider, QuestOfferDataProvider, QuestSessionDataProvider, \
         SuperTrackWaypointDataProvider, NeighborhoodMapDataProvider. Most \
         data-provider .lua files are loaded indirectly via their XML's `<Script \
         file=\"X.lua\"/>` directives, so the TOC body lists XMLs and the .lua \
         load via XML chaining. Got lua_count={lua_count}"
    );
    assert!(
        xml_count >= 30,
        "TOC must list at least 30 .xml entries — one per data provider widget \
         family (QuestDataProvider, ContentTrackingDataProvider, \
         GroupMembersDataProvider, etc.). Got xml_count={xml_count}"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn lod_addon_dragged_into_game_eager_discovery_via_worldmap_required_dep() {
    let ui = blizzard_ui_dir();

    let game_addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    let game_found = game_addons
        .iter()
        .any(|(name, _)| name == "Blizzard_SharedMapDataProviders");
    assert!(
        game_found,
        "Blizzard_SharedMapDataProviders MUST appear in Game-screen eager \
         discovery despite its `## LoadOnDemand: 1` flag — \
         Blizzard_WorldMap_Mainline.toc declares `## RequiredDep: \
         Blizzard_MapCanvas, Blizzard_SharedMapDataProviders, \
         Blizzard_HelpPlate` and Blizzard_WorldMap is itself eager (no LoD), \
         which drags this LoD addon in as a hard dependency of an eager addon. \
         The discovery pass at src/loader/mod.rs follows RequiredDep edges from \
         eager addons even into LoD targets to prevent the eager addon from \
         crashing on missing globals at parse time"
    );

    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        let found = addons
            .iter()
            .any(|(name, _)| name == "Blizzard_SharedMapDataProviders");
        assert!(
            !found,
            "Blizzard_SharedMapDataProviders must be excluded from eager \
             discovery on {screen:?} — `## AllowLoad: game` blocks glue \
             screens, and Blizzard_WorldMap (the eager dependent) is itself \
             Game-only. Without WorldMap to drag it in, the LoD addon stays \
             out of the eager pool"
        );
    }
}
}

#[test]
fn explicit_load_emits_no_addon_specific_lua_errors() {
    let env = load_map_data_providers_closure();

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let relevant: Vec<&String> = errors
        .iter()
        .filter(|e| {
            e.contains("Blizzard_SharedMapDataProviders")
                || e.contains("DataProvider.lua")
                || e.contains("DataProvider.xml")
                || e.contains("MapPinTags")
                || e.contains("FrameCloneManager")
                || e.contains("BaseMapPoiPin")
        })
        .collect();
    assert!(
        relevant.is_empty(),
        "Explicit LoadOnDemand load must emit zero addon-specific Lua errors. \
         Got:\n  {}",
        relevant
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}

post_wrath_ui_fixture! {
#[test]
fn is_addon_loaded_transitions_false_to_true_after_explicit_load() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);

    let before: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_SharedMapDataProviders')")
        .expect("pre-load IsAddOnLoaded probe succeeds");
    assert!(
        !before,
        "C_AddOns.IsAddOnLoaded must be false before explicit load — \
         LoadOnDemand=1 keeps the addon out of the eager pool"
    );

    load_blizzard_addon_closure_into_env(&env, &ui, &[ROOT_ADDON], ADDON_OVERRIDES);

    let after: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_SharedMapDataProviders')")
        .expect("post-load IsAddOnLoaded probe succeeds");
    assert!(
        after,
        "C_AddOns.IsAddOnLoaded must be true after explicit load — the AddOn \
         state machine flips loaded=true after executing the body"
    );
}
}

// These clients have no MapPinTags.lua.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn map_pin_tags_enum_published_with_six_canonical_keys() {
    let env = load_map_data_providers_closure();

    let kind: String = env
        .eval("return type(MapPinTags)")
        .expect("MapPinTags type probe");
    assert_eq!(
        kind, "table",
        "_G.MapPinTags must be an enum table — MapPinTags.lua line 1 declares \
         `MapPinTags = EnumUtil.MakeEnum(\"QuestOffer\", \"Event\", \
         \"FlightPoint\", \"WorldQuest\", \"BonusObjective\", \
         \"IsSuppressible\")`. Every PinMixin's GetPinTags() returns one of \
         these tags so the WorldMap suppression logic can hide pins of a given \
         tag at a given zoom level"
    );

    for tag in [
        "QuestOffer",
        "Event",
        "FlightPoint",
        "WorldQuest",
        "BonusObjective",
        "IsSuppressible",
    ] {
        let id_kind: String = env
            .eval(&format!("return type(MapPinTags.{tag})"))
            .unwrap_or_else(|_| panic!("MapPinTags.{tag} probe failed"));
        assert_eq!(
            id_kind, "number",
            "MapPinTags.{tag} must be a numeric enum value — EnumUtil.MakeEnum \
             assigns sequential ids starting at 1"
        );
    }
}

// These clients have no FrameCloneManager.lua.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn frame_clone_manager_published_as_table_with_init_method() {
    let env = load_map_data_providers_closure();

    let kind: String = env
        .eval("return type(FrameCloneManager)")
        .expect("FrameCloneManager probe");
    assert_eq!(
        kind, "table",
        "_G.FrameCloneManager must be a table — FrameCloneManager.lua line 1 \
         declares `FrameCloneManager = {{}}` and adds Init/Acquire/Release methods. \
         WorldMapFrame's pin-spawn loop calls FrameCloneManager:Acquire(\
         template) to clone pin-template frames out of a shared pool, avoiding \
         per-pin CreateFrame allocations"
    );

    let init_kind: String = env
        .eval("return type(FrameCloneManager.Init)")
        .expect("FrameCloneManager.Init probe");
    assert_eq!(
        init_kind, "function",
        "FrameCloneManager.Init must be a function — initializes the framePool \
         via CreateFramePool. Without Init, the pool wouldn't exist on first \
         Acquire call"
    );
}

#[test]
fn publishes_profile_selected_data_provider_mixin_tables_for_widget_families() {
    let env = load_map_data_providers_closure();
    let provider_mixins = PROVIDER_MIXINS
        .iter()
        .copied()
        .filter(|mixin| !is_absent_on_active_client(mixin));

    for mixin in provider_mixins {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|_| panic!("{mixin} probe failed"));
        assert_eq!(
            kind, "table",
            "_G.{mixin} must be a table — every WorldMapFrame data-provider \
             registration calls AddDataProvider(CreateFromMixins(<Mixin>)). \
             Missing any one means that widget family fails to register"
        );
    }
}

#[test]
fn publishes_pin_mixin_tables_for_per_widget_pins() {
    let env = load_map_data_providers_closure();
    let pin_mixins = SHARED_PIN_MIXINS
        .iter()
        .copied()
        .filter(|mixin| !is_absent_on_active_client(mixin));

    for mixin in pin_mixins {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|_| panic!("{mixin} probe failed"));
        assert_eq!(
            kind, "table",
            "_G.{mixin} must be a table — pin templates set `mixin=\"{mixin}\"` \
             in their XML, which the loader resolves at template-registration \
             time. Missing any one breaks the corresponding XML template parse"
        );
    }
}

#[test]
fn base_map_poi_pin_mixin_create_subpin_helper_returns_table() {
    let env = load_map_data_providers_closure();

    let kind: String = env
        .eval("return type(BaseMapPoiPinMixin.CreateSubPin)")
        .expect("CreateSubPin probe");
    assert_eq!(
        kind, "function",
        "BaseMapPoiPinMixin:CreateSubPin must be a function — declared in \
         SharedMapPoiTemplates.lua line 3, used by sibling pin mixins to create \
         frame-level-tagged sub-pins (e.g., \
         FlightPointPinMixin = BaseMapPoiPinMixin:CreateSubPin(\
         \"PIN_FRAME_LEVEL_FLIGHT_POINT\")). Returns CreateFromMixins(self, \
         {{pinFrameLevel = pinFrameLevel}}) — a copy of self with pinFrameLevel \
         pinned"
    );

    let result_kind: String = env
        .eval("return type(BaseMapPoiPinMixin:CreateSubPin('PIN_FRAME_LEVEL_TEST'))")
        .expect("CreateSubPin invocation probe");
    assert_eq!(
        result_kind, "table",
        "BaseMapPoiPinMixin:CreateSubPin('PIN_FRAME_LEVEL_TEST') must return a \
         table — the sub-pin is itself a CreateFromMixins descendant of \
         BaseMapPoiPinMixin and inherits all base methods"
    );
}

#[test]
fn quest_data_provider_mixin_inherits_map_canvas_data_provider_mixin() {
    let env = load_map_data_providers_closure();

    let inherits: bool = env
        .eval(
            "return type(QuestDataProviderMixin) == 'table' and \
             type(QuestDataProviderMixin.OnAdded) == 'function'",
        )
        .expect("QuestDataProviderMixin inheritance probe");
    assert!(
        inherits,
        "QuestDataProviderMixin must inherit OnAdded from \
         MapCanvasDataProviderMixin via CreateFromMixins. OnAdded is the \
         lifecycle hook called by the WorldMap framework when the provider \
         attaches to a map; without inheritance the data provider couldn't \
         register itself with the WorldMap event router"
    );
}

#[test]
fn glow_hub_quests_acknowledged_saved_var_resolves_after_load() {
    let env = load_map_data_providers_closure();

    let kind: String = env
        .eval("return type(GLOW_HUB_QUESTS_ACKNOWLEDGED)")
        .expect("GLOW_HUB_QUESTS_ACKNOWLEDGED probe");
    assert!(
        kind == "table" || kind == "nil",
        "_G.GLOW_HUB_QUESTS_ACKNOWLEDGED must be either a table (SV restored or \
         seeded by addon code) or nil (SV restoration deferred / disabled). The \
         addon body itself does not seed the table — it relies on the SV runtime \
         materializing the table from the saved blob OR the consumer code \
         creating it on first write. Either state is valid at post-load probe \
         time. Got: {kind}"
    );
}

#[test]
fn shared_map_poi_templates_register_in_template_registry_not_global_frames() {
    let env = load_map_data_providers_closure();

    let kind: String = env
        .eval("return type(BaseMapPoiTemplate)")
        .expect("BaseMapPoiTemplate global probe");
    assert_eq!(
        kind, "nil",
        "_G.BaseMapPoiTemplate must be nil — virtual XML templates live in the \
         template registry only, never in `_G`. PinMixin XMLs reference them \
         via `inherits=\"BaseMapPoiTemplate\"` which the XML loader resolves at \
         parse time against the registry. A non-nil result here would mean the \
         loader is leaking virtual templates into the global namespace"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LINKED_AREA_POI_CONSUMER: &str = r#"
    local hub = CreateFromMixins(MapCanvasPinMixin, BaseMapPoiPinMixin, QuestHubPinMixin)
    hub.poiInfo = {areaPoiID = 101}
    hub.linkedAreaPOIPins = {}
    local function areaPin(id)
        local pin = CreateFromMixins(MapCanvasPinMixin, BaseMapPoiPinMixin)
        pin.poiInfo = {areaPoiID = id}
        pin:AddTag(MapPinTags.IsSuppressible)
        pin:AddTag(MapPinTags.AreaPOI)
        return pin
    end
    return hub:IsLinkedPin(areaPin(202)), hub:IsLinkedPin(areaPin(303))
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn quest_hub_pin_uses_current_supplied_area_poi_relations() {
    let env = load_map_data_providers_closure();
    for (related, expected) in [(202, (true, false)), (303, (false, true))] {
        let mut sim = env.state().borrow_mut();
        sim.quest_hub_related_area_pois
            .insert(101, [related].into_iter().collect());
        sim.quest_hub_related_quests
            .insert(101, [202, 303].into_iter().collect());
        drop(sim);
        let actual: (bool, bool) = env
            .eval(LINKED_AREA_POI_CONSUMER)
            .expect("original hub pin linkage");
        assert_eq!(actual, expected);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_supplied_calendar_time(env: &WowLuaEnv, day: u8, hour: u8) {
    env.state().borrow_mut().calendar_now = wow_ui_sim::c_api::c_calendar::CivilDateTime {
        year: 2026,
        month: 4,
        day,
        hour,
        minute: 0,
    };
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn quest_hub_glow_uses_supplied_weekly_reset_boundary() {
    let env = load_map_data_providers_closure();
    set_supplied_calendar_time(&env, 14, 6);
    env.exec(
        r#"
        A_Admin.SetWeeklyResetSchedule(3, 7)
        pin = CreateFrame("Button")
        Mixin(pin, QuestHubPinMixin, QuestHubPinGlowMixin)
        pin.relatedQuests = {{ questID = 80592 }}
        GLOW_HUB_QUESTS_ACKNOWLEDGED[80592] = 0
        assert(C_DateAndTime.GetSecondsUntilWeeklyReset() == 3600)
        assert(C_DateAndTime.GetSecondsUntilDailyReset() == 3600)
        assert(pin:GetHighlightType() == MapPinHighlightType.ImportantHubQuestHighlight,
            "quest must glow before the supplied Tuesday reset")
        "#,
    )
    .expect("loaded QuestHubPinGlowMixin should use the supplied weekly reset");

    set_supplied_calendar_time(&env, 15, 8);
    env.exec(
        r#"
        A_Admin.SetWeeklyResetSchedule(4, 9)
        assert(C_DateAndTime.GetSecondsUntilWeeklyReset() == 3600)
        assert(C_DateAndTime.GetSecondsUntilDailyReset() == 3600)
        assert(pin:GetHighlightType() == MapPinHighlightType.ImportantHubQuestHighlight,
            "quest must glow before the changed Wednesday reset")
        "#,
    )
    .expect("loaded QuestHubPinGlowMixin should use the changed reset input");
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn empty_contribution_id_list_adds_no_map_tooltip_rows() {
    let env = load_map_data_providers_closure();

    let line_count: i32 = env
        .eval(
            r#"
            assert(type(ContributionCollectorPinMixin.AddContributionsToTooltip) == "function")
            C_ContributionCollector.GetContributionAppearance = function()
                return { stateColor = HIGHLIGHT_FONT_COLOR }
            end

            local tooltip = { lineCount = 0 }
            function tooltip:AddLine(...)
                self.lineCount = self.lineCount + 1
            end

            ContributionCollectorPinMixin:AddContributionsToTooltip(
                tooltip,
                C_ContributionCollector.GetManagedContributionsForCreatureID(123456))
            return tooltip.lineCount
            "#,
        )
        .expect("original contribution-map tooltip consumer should run");

    assert_eq!(
        line_count, 0,
        "an empty managed-contribution result must not create a blank tooltip row"
    );
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn world_map_provider_pins_keep_original_backref_ownership() {
    let ui = blizzard_ui_dir();
    let (env, loaded) = build_blizzard_addon_closure_env(
        &ui,
        blizzard_addon_manifest::WORLD_MAP_SMOKE_ROOTS,
        &[
            BlizzardAddonOverride {
                addon: "Blizzard_SharedMapDataProviders",
                // These two owners are needed while provider Lua chunks load.
                extra_roots: &["Blizzard_SharedXML", "Blizzard_ChatFrameBase"],
            },
            BlizzardAddonOverride {
                addon: "Blizzard_WorldMap",
                // FogOfWarFrameTemplate must exist before WorldMap acquires its pin.
                extra_roots: &["Blizzard_UIPanels_Game"],
            },
        ],
    );

    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "Retail WorldMap fixture emitted Lua errors: {:?}",
        env.state().borrow().lua_errors,
    );

    for addon in [
        "Blizzard_MapCanvas",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_WorldMap",
    ] {
        assert!(
            loaded.iter().any(|loaded_name| loaded_name == addon),
            "WorldMap's Retail dependency closure must load {addon}"
        );
    }

    let (highlight_stays_unassociated, exploration_has_original_owner): (bool, bool) = env
        .eval(
            r#"
            local function find_provider(mixin)
                for provider in pairs(WorldMapFrame.dataProviders) do
                    if provider.OnAdded == mixin.OnAdded then
                        return provider
                    end
                end
            end

            local highlightProvider = assert(find_provider(MapHighlightDataProviderMixin))
            local explorationProvider = assert(find_provider(MapExplorationDataProviderMixin))

            local highlightPin = assert(highlightProvider.pin)
            local highlightWasUnassociated = highlightPin:GetDataProvider() == nil
            WorldMapFrame:RemoveDataProvider(highlightProvider)
            WorldMapFrame:AddDataProvider(highlightProvider)
            local highlightStayedUnassociated = highlightProvider.pin:GetDataProvider() == nil

            local explorationPin = assert(explorationProvider.pin)
            local explorationWasOwned = explorationPin:GetDataProvider() == explorationProvider
            WorldMapFrame:RemoveDataProvider(explorationProvider)
            WorldMapFrame:AddDataProvider(explorationProvider)
            local explorationStayedOwned = explorationProvider.pin:GetDataProvider() == explorationProvider

            return highlightWasUnassociated and highlightStayedUnassociated,
                explorationWasOwned and explorationStayedOwned
            "#,
        )
        .expect("original WorldMap provider attachment and pin acquisition should run");

    assert!(highlight_stays_unassociated);
    assert!(exploration_has_original_owner);

    env.apply_post_load_workarounds();

    let new_highlight_stays_unassociated: bool = env
        .eval(
            r#"
            local provider = CreateFromMixins(MapHighlightDataProviderMixin)
            WorldMapFrame:AddDataProvider(provider)
            local staysUnassociated = provider.pin:GetDataProvider() == nil
            WorldMapFrame:RemoveDataProvider(provider)
            return staysUnassociated
            "#,
        )
        .expect("original AddDataProvider callback and pin acquisition should run");

    assert!(
        new_highlight_stays_unassociated,
        "MapCanvasMixin:AddDataProvider must not assign a back-reference that the original provider does not set"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_scenario_provider_projects_supplied_map_icons() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &[
            "Blizzard_WorldMap",
            "Blizzard_FrameXML",
            "Blizzard_UIParentPanelManager",
        ],
        &[],
        |env, _| {
            for (map, x, y) in [(84, 0.25, 0.5), (2248, 0.75, 0.125)] {
                supply_scenario_map_icon(env, map, x, y);
                let script = format!("local mapID = {map}\n{}", SCENARIO_ICON_TEST);
                let (actual_x, actual_y): (f64, f64) = env.eval(&script).unwrap();
                assert!((actual_x - x).abs() < 1e-6 && (actual_y - y).abs() < 1e-6);
            }
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_scenario_map_icon(env: &WowLuaEnv, map: i32, x: f64, y: f64) {
    use wow_ui_sim::lua_api::state::{ScenarioMapIcon, ScenarioMapPois};
    let mut sim = env.state().borrow_mut();
    sim.scenario.in_scenario = true;
    sim.scenario_presentation.map_pois.insert(
        map,
        ScenarioMapPois {
            icons: vec![ScenarioMapIcon {
                x,
                y,
                atlas: "TaxiNode".into(),
                description: "An objective".into(),
            }],
            ..Default::default()
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const SCENARIO_ICON_TEST: &str = r#"
    WorldMapFrame:SetMapID(mapID)
    local provider
    for candidate in pairs(WorldMapFrame.dataProviders) do
        if candidate.blobPin then provider = candidate; break end
    end
    assert(provider, 'scenario provider selected by WorldMap')
    provider:RefreshAllData()
    local pin = WorldMapFrame:EnumeratePinsByTemplate('ScenarioPinTemplate')()
    assert(pin, 'scenario provider must place the supplied icon')
    return pin:GetPosition()
"#;
