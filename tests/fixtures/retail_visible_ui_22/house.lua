local function plots()
    return {
        { mapPosition = { x = 0.35, y = 0.46 }, ownerType = Enum.HousingPlotOwnerType.None,
          plotID = plotID, plotCost = 100000 },
        { mapPosition = { x = 0.62, y = 0.52 }, ownerType = Enum.HousingPlotOwnerType.Friend,
          plotID = 2, ownerName = "Simfriend" },
    }
end
local function neighborhood(guid, name, uiMapID, textureSuffix)
    return { neighborhoodGUID = guid, neighborhoodName = name,
             neighborhoodType = Enum.NeighborhoodType.Public,
             neighborhoodOwnerType = Enum.NeighborhoodOwnerType.None,
             suggestionReason = Enum.HouseFinderSuggestionReason.None,
             uiMapID = uiMapID, textureSuffix = textureSuffix, factionMatches = true,
             plots = plots() }
end
A_Admin.SetHouseFinderNeighborhoods({
    neighborhood("neighborhood-dawnmeadow", "Dawnmeadow", 1, "elwynn"),
    neighborhood("neighborhood-umber-grove", "Umber Grove", 2248, "durotar"),
})
assert(C_AddOns.LoadAddOn('Blizzard_HousingHouseFinder')); ShowUIPanel(HouseFinderFrame); tick(); local f=HouseFinderFrame; assert(f:IsVisible(),'finder hidden'); local ref=f.NeighborhoodListFrame.RefreshButton; print('REFRESH',ref:IsVisible(),ref:IsEnabled()); assert(ref:IsEnabled() and ref:IsVisible()); ref:Click(); local rows={ neighborhood('neighborhood-dawnmeadow','Dawnmeadow',1,'elwynn'), neighborhood('neighborhood-umber-grove','Umber Grove',2248,'durotar') }; A_Admin.FireEvent('NEIGHBORHOOD_LIST_UPDATED',Enum.HousingResult.Success,rows); A_Admin.FireEvent('HOUSE_FINDER_NEIGHBORHOOD_DATA_RECIEVED',plots()); for i=1,6 do tick() end; print('MAP',f.HouseFinderMapCanvasFrame:IsVisible(),f.LoadingSpinnerMap:IsVisible()); local pool=assert(f.HouseFinderMapCanvasFrame.pinPools.HouseFinderPlotForSalePinTemplate); local pin; for v in pool:EnumerateActive() do pin=v; break end; print('PIN',pin,pin and pin:IsVisible(),pin and pin:IsShown()); assert(pin and pin:IsVisible(),'pin hidden'); pin:OnClick('LeftButton'); tick(); local d=f.PlotInfoFrame; local b=d.VisitHouseButton; print('VISIT',d:IsVisible(),b:IsVisible(),b:IsEnabled(),d.plotInfo.plotID,d.neighborhoodGUID,d.LoadingSpinnerVisitButton:IsVisible()); assert(d:IsVisible() and b:IsVisible() and b:IsEnabled()); assert(d.plotInfo.plotID==plotID and d.neighborhoodGUID=='neighborhood-dawnmeadow' and not d.LoadingSpinnerVisitButton:IsVisible()); b:Click(); tick()
assert(f:IsVisible() and not b:IsEnabled() and d.LoadingSpinnerVisitButton:IsVisible() and not d.ReservationError:IsVisible())
