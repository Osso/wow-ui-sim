C_AddOns.LoadAddOn('Blizzard_HousingDashboard')
assert(C_AddOns.IsAddOnLoaded('Blizzard_HousingDashboard'))
C_AddOns.LoadAddOn('Blizzard_HousingBulletinBoard')
assert(C_AddOns.IsAddOnLoaded('Blizzard_HousingBulletinBoard'))

local teleport = CreateFromMixins(HousingTeleportToHouseMixin)
teleport.Icon = CreateFrame('Frame'):CreateTexture()
teleport.Cooldown = CreateFrame('Cooldown')
teleport:SetHouseInfo({neighborhoodGUID = 'Neighborhood-59'})
local observed
hooksecurefunc('UnitPopup_OpenMenu', function(which, context)
    if which == 'NEIGHBORHOOD_ROSTER' then observed = context.playerIsOwner end
end)
local member = CreateFromMixins(NeighborhoodRosterEntryMixin)
member.info = {playerGUID='Player-59', residentName='Neighbour', plotID=17, residentType=Enum.ResidentType.Resident}
HousingBulletinBoardFrame:GetRosterFrame().neighborhoodOwnerType = Enum.NeighborhoodOwnerType.Charter
A_Admin.SetHousingNeighborhoodState([[{"canReturnAfterVisit":false,"isOwner":false}]])
teleport:UpdateState()
assert(teleport.teleportToPlot and teleport.Icon:GetAtlas() == 'dashboard-panel-homestone-teleport-button')
member:OnClick('RightButton')
assert(observed == false)
A_Admin.SetHousingNeighborhoodState([[{"canReturnAfterVisit":true,"isOwner":true}]])
teleport:UpdateState()
assert(not teleport.teleportToPlot and teleport.Icon:GetAtlas() == 'dashboard-panel-homestone-teleport-out-button')
member:OnClick('RightButton')
assert(observed == true)
