C_AddOns.LoadAddOn('Blizzard_WorldMap')
assert(C_AddOns.IsAddOnLoaded('Blizzard_WorldMap'))
local map = WorldMapFrame
map:SetMapID(C_Map.GetBestMapForUnit('player'))
local provider = CreateFromMixins(NeighborhoodMapDataProviderMixin)
provider:OnAdded(map)
local function supply(plot, name, x, y, owner)
    A_Admin.SetHousingNeighborhoodState(string.format([[{"plots":[{"plotID":%d,"plotDataID":%d,"name":"%s","x":%f,"y":%f,"ownerType":%d}]}]], plot, plot+100, name, x, y, owner))
    provider:RefreshAllData()
end
local function check(template, plot, name, x, y)
    local pin
    for candidate in map:EnumeratePinsByTemplate(template) do pin = candidate; break end
    assert(pin and pin:GetPlotInfo().plotID == plot)
    local px, py = pin:GetPosition()
    assert(math.abs(px-x) < .00001 and math.abs(py-y) < .00001)
    local _, trackID = pin:GetSuperTrackData()
    assert(trackID == plot+100)
    pin:OnMouseEnter()
    assert(GameTooltipTextLeft1:GetText() == name)
    pin:OnMouseLeave()
end
supply(17, 'Amber Hollow 17', .25, .5, Enum.HousingPlotOwnerType.None)
check('UnoccupiedPlotPinTemplate', 17, 'Amber Hollow 17', .25, .5)
supply(29, 'Silver Grove 29', .625, .75, Enum.HousingPlotOwnerType.Self)
assert(map:GetNumActivePinsByTemplate('UnoccupiedPlotPinTemplate') == 0)
check('PlayersPlotPinTemplate', 29, 'Silver Grove 29', .625, .75)
