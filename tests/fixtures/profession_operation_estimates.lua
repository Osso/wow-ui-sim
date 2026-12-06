assert(C_AddOns.LoadAddOn('Blizzard_ProfessionsTemplates'))
local form = Mixin({}, ProfessionsRecipeSchematicFormMixin)
assert(debug.getinfo(form.GetRecipeOperationInfo,'S').source:find('Blizzard_ProfessionsRecipeSchematicForm.lua',1,true))
local function craftRecord(id, skill, quality)
    return string.format([[{"recipeID":%d,"baseDifficulty":50,"bonusDifficulty":1,"baseSkill":%d,"bonusSkill":3,"isQualityCraft":true,"quality":%d,"craftingQuality":%d,"craftingQualityID":11,"craftingDataID":40,"lowerSkillThreshold":10,"upperSkillTreshold":80,"guaranteedCraftingQualityID":11,"bonusStats":[],"concentrationCurrencyID":5,"concentrationCost":10,"ingenuityRefund":2}]],id,skill,quality,quality)
end
local function gatheringRecord(id, skill)
    return string.format([[{"spellID":%d,"maxDifficulty":90,"baseSkill":%d,"bonusSkill":3,"bonusStats":[]}]],id,skill)
end
local function formFor(id, orderID, concentration)
    form.currentRecipeInfo = {recipeID=id,qualityIDs={11,22}}
    form.recipeSchematic = {recipeType=Enum.TradeskillRecipeType.Item,hasCraftingOperationInfo=true}
    local tx = CreateProfessionsRecipeTransaction({recipeID=id,reagentSlotSchematics={}})
    form.transaction = tx
    if orderID then tx:SetRecraftAllocationOrderID(orderID) else tx:SetRecraftAllocation('Item-A') end
    tx:SetApplyConcentration(concentration)
    return tx
end
for _,case in ipairs({{2662,41,1,'601'},{2660,72,2,'602'}}) do
    local id,skill,quality,orderID = unpack(case)
    local tx = formFor(id,nil,false)
    A_Admin.SetCraftingOperationInfo(id,tx:CreateCraftingReagentInfoTbl(),tx:GetAllocationItemGUID(),false,craftRecord(id,skill,quality))
    assert(form:GetRecipeOperationInfo().baseSkill == skill, "item estimate")
    assert(form:GetOutputOverrideQualityID() == form.currentRecipeInfo.qualityIDs[quality])
    tx = formFor(id,orderID,true)
    A_Admin.SetCraftingOperationInfoForOrder(id,tx:CreateCraftingReagentInfoTbl(),orderID,false,craftRecord(id,skill+9,quality))
    assert(form:GetRecipeOperationInfo().baseSkill == skill+9, "order estimate")
    assert(not tx:IsApplyingConcentration())
    form.recipeSchematic.recipeType = Enum.TradeskillRecipeType.Gathering
    A_Admin.SetGatheringOperationInfo(id,gatheringRecord(id,skill+20))
    assert(form:GetRecipeOperationInfo().baseSkill == skill+20, "gathering estimate")
end
