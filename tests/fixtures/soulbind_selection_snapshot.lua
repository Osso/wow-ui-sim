A_Admin.SetManualClock(100)
A_Admin.SetCovenantRenown(1,1,{{level=1,locked=false,isMilestone=false,isCapstone=false}},false,false)
local function node(id, column, state, conduit, rank, spell)
    return ('{"ID":%d,"row":0,"column":%d,"spellID":%d,"icon":135891,"state":%d,"conduitID":%d,"conduitRank":%d,"conduitType":1,"parentNodeIDs":[]}'):format(id,column,spell,state,conduit,rank)
end
function SupplySelectionSnapshot(allowed, firstState, secondState, installed)
    local nodes = node(501,0,firstState,installed and 61 or 0,installed and 1 or 0,35395)..','..
        node(502,2,secondState,installed and 62 or 0,installed and 2 or 0,116)
    A_Admin.SetSoulbindView(([[{"activeId":1,"canModify":true,"canSwitchActiveBranch":%s,
        "activatableIds":[2,3],"conduitCollectionCount":4,
        "trees":{"1":{"editable":true,"nodes":[%s],"selectionPaths":{
            "501":{"501":3,"502":1},"502":{"501":1,"502":3}}}},
        "conduits":{
        "61":{"rank":1,"qualityByRank":{"1":2},"spellIds":{"1":35395},"hyperlinks":{"1":"|Hspell:35395|h[Crusader Strike]|h"},"itemLevel":145,"conduitType":1,"itemId":6948,"specSetId":1,"specIds":[70]},
        "62":{"rank":2,"qualityByRank":{"2":4},"spellIds":{"2":116},"hyperlinks":{"2":"|Hspell:116|h[Frostbolt]|h"},"itemLevel":158,"conduitType":1,"itemId":117,"specSetId":1,"specIds":[70]}}}]]):format(tostring(allowed),nodes))
end
function OpenSelectionViewer()
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Soulbind)
    assert(SoulbindViewer:IsVisible())
    return SoulbindViewer
end
