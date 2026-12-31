A_Admin.ClearPremadeListings()
local ids={A_Admin.AddPremadeListing('Audit dungeon party','Two open seats',ExampleActivity.dungeon,2,5),A_Admin.AddPremadeListing('Another party','Two open seats',ExampleActivity.secondDungeon,2,5)}
PVEFrame_ShowFrame('GroupFinderFrame','LFGListPVEStub')
local s=LFGListFrame.CategorySelection
for _,b in ipairs(s.CategoryButtons) do if b:IsVisible() and b.categoryID==2 then b:Click(); break end end
tick(); s.FindGroupButton:Click(); tick(); tick()
local p=LFGListFrame.SearchPanel
for _,id in ipairs(ids) do
    local listing=assert(p.ScrollBox:FindFrameByPredicate(function(f,d) return d.resultID==id end))
    listing:Click('RightButton'); tick(); row(REPORT_GROUP_FINDER_ADVERTISEMENT):Click(); tick()
    assert(not Menu.GetManager():GetOpenMenu())
    assert(C_LFGList.GetSearchResultInfo(id)~=nil and p.totalResults==2)
end
