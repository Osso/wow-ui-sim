local function node(index, name, state, x, y, cost, routes)
    return { mapID=14, nodeID=900+index, name=name, atlasName='TaxiNode', textureKit='', faction=0,
        x=x, y=y, state=state, slotIndex=index, isUndiscovered=false, useSpecialIcon=false,
        isMapLayerTransition=false, cost=cost, routes=routes }
end
local state = Enum.FlightPathState
A_Admin.SetTaxiMapNodes({node(1,'Alpha',state.Current,.2,.3),
    node(2,'Beta',state.Reachable,.4,.5,40,{{sourceSlot=1,destinationSlot=2}}),
    node(3,'Gamma',state.Reachable,.6,.7,75,{{sourceSlot=1,destinationSlot=3}})})
A_Admin.SetTaxiMapID(14); A_Admin.OpenTaxiMap(Enum.UIMapSystem.World); tick()
assert(FlightMapFrame:IsVisible())
local target
for pin in FlightMapFrame:EnumeratePinsByTemplate('FlightMap_FlightPointPinTemplate') do
    if pin.taxiNodeData.slotIndex == slot then target = pin end
end
assert(target and target:IsVisible() and TaxiNodeCost(slot) == price)
local shownErrors = {}
hooksecurefunc(UIErrorsFrame, 'AddMessage', function(_, text) shownErrors[#shownErrors+1] = text end)
A_Admin.SetMoney(price - 1); tick()
target:OnClick('LeftButton'); tick()
assert(FlightMapFrame:IsVisible() and GetMoney() == price - 1 and not UnitOnTaxi('player'))
assert(#shownErrors == 1, 'unaffordable flight did not show an error: '..slot)
assert(shownErrors[1] == ERR_TAXINOTENOUGHMONEY)
A_Admin.SetMoney(price); tick()
target:OnClick('LeftButton'); tick()
assert(not FlightMapFrame:IsVisible() and GetMoney() == 0 and UnitOnTaxi('player'))
