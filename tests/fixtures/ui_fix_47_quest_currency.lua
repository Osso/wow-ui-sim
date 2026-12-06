local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.4) end
local function hover(frame, name)
    assert(frame and frame:IsVisible(), 'hover target not visible')
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(frame)
    assert(frame:GetScript('OnEnter'))(frame, true)
    tick()
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines() > 0, name .. ' tooltip hidden')
    assert(GameTooltip:GetLeftLine(1):GetText() == name, name .. ' tooltip title')
end
-- Select the profile's supplied catalog rather than invent an ID.
local ids = auditForever and {515,3402} or {2245,1792}
local amounts = {4,7}
local currencies = {}
for i,id in ipairs(ids) do
    local info = assert(C_CurrencyInfo.GetCurrencyInfo(id))
    currencies[i] = {currencyID=id, name=info.name, texture=info.iconFileID, quality=info.quality, requiredAmount=amounts[i]}
end
SetCVar('instantQuestText', 1)
A_Admin.OpenMultiQuestNpc()
assert(A_Admin.SetQuestProgressRequirements(80000, {money=0, hideRequiredItems=false,
    text='Bring the requested currencies.', items={}, currencies=currencies,
    portraitDisplayID=0, portraitName='', portraitText=''}))
SelectActiveQuest(2); tick()
assert(QuestFrameProgressPanel:IsVisible())
local frame = assert(_G['QuestProgressItem'..auditIndex])
local row = currencies[auditIndex]
assert(frame.objectType=='currency' and frame.type=='required' and frame:GetID()==auditIndex)
assert(_G['QuestProgressItem'..auditIndex..'Name']:GetText()==row.name)
local info = C_QuestOffer.GetQuestRequiredCurrencyInfo(auditIndex)
assert(info.currencyID==row.currencyID and info.requiredAmount==row.requiredAmount)
hover(frame, row.name)
local data = assert(GameTooltip:GetPrimaryTooltipData())
assert(data.id==row.currencyID and data.type==Enum.TooltipDataType.Currency)
assert(C_TooltipInfo.GetCurrencyByID(row.currencyID).lines[1].leftText==row.name)
if ids[1]==2245 then
    A_Admin.CloseQuestNpc(); tick()
    A_Admin.SetQuestLogEntry(80001,'Audit reward quest',true)
    A_Admin.SetQuestLogRewardItems(80001,{{name='Copper Bar',texture='Interface\\Icons\\INV_Ingot_02',count=8,quality=1,isUsable=true,itemID=2840}})
    A_Admin.OpenMultiQuestNpc(); SelectActiveQuest(1); tick()
    local reward
    for _,button in ipairs({QuestInfoRewardsFrame:GetChildren()}) do
        if button:IsVisible() and button.type=='reward' and button.objectType=='item' then reward=button;break end
    end
    for i=1,20 do
        local button=_G['QuestInfoRewardsFrameQuestInfoItem'..i]
        if button and button:IsVisible() and button.type=='reward' then reward=button;break end
    end
    hover(reward,'Copper Bar')
    A_Admin.CloseQuestNpc(); tick()
    A_Admin.SetMoney(5000000); A_Admin.SetMerchantItems({211993,221125})
    A_Admin.SetMerchantOfferCost(1,0,{{2840,3},{6948,1}},{{row.currencyID,row.requiredAmount}})
    A_Admin.OpenMerchant(false); tick(); tick(); tick()
    hover(MerchantItem1AltCurrencyFrameItem3,row.name)
end
