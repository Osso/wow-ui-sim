#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_route(env: &WowLuaEnv, route: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!("{SETUP}\n{route}")).unwrap();
}

const SETUP: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    local function clickText(text)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f:IsObjectType('Button') then
                local match = f:GetText() == text
                for _, region in ipairs({f:GetRegions()}) do
                    if region:IsObjectType('FontString') and region:GetText() == text then match = true end
                end
                if match then assert(f:IsEnabled()); f:Click('LeftButton'); return end
            end
            f = EnumerateFrames(f)
        end
        error('Menu row missing: '..tostring(text))
    end
    local function ownedPet(ordinal)
        local n = 0
        for _, row in PetJournal.ScrollBox:EnumerateFrames() do
            if row:IsVisible() and row.petID and row.owned then
                n = n + 1
                if n == ordinal then return row end
            end
        end
        error('Owned pet row missing: '..ordinal)
    end
    local function petMenu(row, text)
        row:Click('LeftButton')
        A_Admin.SetMouseOverFrame(row)
        row:Click('RightButton')
        A_Admin.AdvanceTime(.2)
        clickText(text)
        A_Admin.AdvanceTime(.3)
    end
"#;

prefork_full_ui_case! {
fn stable_toggle_moves_active_pet_and_returns_it(env: &WowLuaEnv) {
    run_route(env, STABLE);
}
}
const STABLE: &str = r#"
    A_Admin.LearnSpell(883)
    local function pet(slot, name)
        return {slotID=slot,icon=132203+slot,name=name,level=60+slot,familyName='Cat',
            specialization='Ferocity',type='Beast',petAbilities={17253},specAbilities={264667},
            displayID=1000+slot,isFavorite=false,isExotic=false,uiModelSceneID=900+slot,
            petNumber=700+slot,creatureID=800+slot,specID=70+slot}
    end
    local a,b = pet(1,'Audit Active'),pet(7,'Audit Stabled')
    A_Admin.SetActivePetList({a})
    A_Admin.SetStablePetInfo(1,a); A_Admin.SetStablePetInfo(7,b); A_Admin.SetStablePetInfo(8,nil)
    for slot=2,6 do A_Admin.SetStablePetInfo(slot,nil) end
    local updates=0
    local observer=CreateFrame('Frame')
    observer:RegisterEvent('PET_STABLE_UPDATE')
    observer:SetScript('OnEvent',function() updates=updates+1 end)
    A_Admin.FireEvent('PET_STABLE_SHOW')
    assert(StableFrame:IsVisible() and updates==0)
    assert(StableFrame.ActivePetList.pets[1].name==a.name)
    assert(StableFrame.StabledPetList.pets[1].name==b.name)
    assert(StableFrame.StabledPetList.ListCounter.Count:GetText()==STABLE_PET_COUNTER:format(2,Constants.PetConsts_PostCata.NUM_PET_SLOTS_HUNTER))
    assert(not StableFrame.PurchaseButton)
    A_Admin.AdvanceTime(.4)
    assert(updates==0)
    observer:UnregisterAllEvents()
    local toggle = StableFrame.StableTogglePetButton
    assert(toggle:IsVisible() and toggle:IsEnabled())
    toggle:Click(); A_Admin.AdvanceTime(2)
    assert(C_StableInfo.GetStablePetInfo(1) == nil, 'active slot was not emptied')
    assert(C_StableInfo.GetStablePetInfo(8).name == a.name)
    assert(C_StableInfo.GetNumStablePets() == 2 and C_StableInfo.GetNumActivePets() == 0)
    assert(StableFrame.selectedPet.slotID == 8 and toggle:IsEnabled())
    toggle:Click(); A_Admin.AdvanceTime(2)
    assert(C_StableInfo.GetStablePetInfo(1).name == a.name and C_StableInfo.GetStablePetInfo(8) == nil)
    assert(C_StableInfo.GetNumStablePets() == 1 and C_StableInfo.GetNumActivePets() == 1)
"#;

prefork_full_ui_case! {
fn create_button_conserves_reagents_and_creates_pants(env: &WowLuaEnv) {
    run_route(env, CRAFT);
}
}
const CRAFT: &str = r#"
    A_Admin.ClearBags(); A_Admin.AddBagItem(0,4,2840,28)
    A_Admin.AddBagItem(0,5,5956,1) -- the recipe requires a Blacksmith Hammer
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
    -- The page opens with the newest expansion line; these recipes are Classic ones.
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2477))
    A_Admin.AdvanceTime(.5)
    local page = ProfessionsFrame.CraftingPage
    assert(page:IsVisible())
    page:SelectRecipe(C_TradeSkillUI.GetRecipeInfo(2662)); A_Admin.AdvanceTime(.5)
    assert(page.SchematicForm:GetRecipeInfo().recipeID == 2662)
    for _, bars in ipairs({28,24}) do
        assert(C_Item.GetItemCount(2840) == bars and page.CreateButton:IsEnabled())
        page.CreateButton:Click(); A_Admin.AdvanceTime(5)
        assert(C_Item.GetItemCount(2840) == bars-4, 'Create did not consume Copper Bars')
        assert(C_Item.GetItemCount(2852) == (32-bars)/4)
        assert(page:GetCraftableCount() == (bars-4)/4)
    end
"#;

prefork_full_ui_case! {
fn original_map_pin_toggle_places_two_waypoints(env: &WowLuaEnv) {
    run_route(env, MAP);
}
}
const MAP: &str = r#"
    ToggleWorldMap(); WorldMapFrame:SetMapID(37); A_Admin.AdvanceTime(.3)
    local f = WorldMapFrame
    local button, provider
    for _, q in ipairs({f:GetChildren()}) do
        if q.OnClick == WorldMapTrackingPinButtonMixin.OnClick then button = q end
    end
    for candidate in pairs(f.dataProviders) do
        if candidate.GetPinTemplate == WaypointLocationDataProviderMixin.GetPinTemplate then provider = candidate end
    end
    assert(button and provider)
    for _, pos in ipairs({{.25,.75},{.65,.35}}) do
        assert(button:IsEnabled()); button:Click()
        local scroll = f.ScrollContainer
        A_Admin.SetMouseOverFrame(scroll)
        local scale = f:GetEffectiveScale()*scroll:GetCanvasScale()
        local x = (scroll.Child:GetLeft()+scroll.Child:GetWidth()*pos[1])*scale
        local y = (scroll.Child:GetTop()-scroll.Child:GetHeight()*pos[2])*scale
        A_Admin.SetMousePosition(x,select(2,GetPhysicalScreenSize())-y)
        assert(provider:OnCanvasClickHandler('LeftButton',pos[1],pos[2]))
        A_Admin.AdvanceTime(.3)
        local count = 0
        for pin in f:EnumeratePinsByTemplate('WaypointLocationPinTemplate') do
            local x,y = pin:GetPosition(); count = count+1
            assert(pin:IsVisible() and math.abs(x-pos[1])<.0001 and math.abs(y-pos[2])<.0001)
        end
        assert(count == 1, 'visible waypoint pin missing')
    end
"#;

prefork_full_ui_case! {
fn original_pet_drag_fills_two_battle_slots(env: &WowLuaEnv) {
    run_route(env, PET_DRAG);
}
}
const PET_DRAG: &str = r#"
    -- tooltip-320b: slots 1/2 are locked until spell 119467 is known
    -- and achievement 7433 is earned (Blizzard_PetCollection.lua:7-11).
    A_Admin.LearnSpell(119467); A_Admin.EarnAchievement(7433); A_Admin.AdvanceTime(.3)
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local first, second = ownedPet(1), ownedPet(2)
    local ids = {first.petID, second.petID}
    for slot, id in ipairs(ids) do
        local row
        for _, candidate in PetJournal.ScrollBox:EnumerateFrames() do
            if candidate.petID == id then row = candidate; break end
        end
        assert(row and row:IsVisible()); row:Click('LeftButton')
        row:GetScript('OnDragStart')(row)
        local kind,payload = GetCursorInfo()
        assert(kind=='battlepet' and payload==id, 'battle pet not on cursor')
        local plate = PetJournal.Loadout['Pet'..slot]
        local drop = plate.setButton
        assert(drop:IsVisible() and drop:IsEnabled()); drop:GetScript('OnReceiveDrag')(drop)
        A_Admin.AdvanceTime(.3)
        assert(C_PetJournal.GetPetLoadOutInfo(slot) == id and plate.petID == id)
        assert(GetCursorInfo() == nil)
    end
"#;

prefork_full_ui_case! {
fn original_pet_drag_places_two_summonpet_actions(env: &WowLuaEnv) {
    run_route(env, PET_ACTION_DRAG);
}
}
const PET_ACTION_DRAG: &str = r#"
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local first, second = ownedPet(1), ownedPet(2)
    assert(first.petID ~= second.petID)
    local dest = ActionButton3
    assert(dest:IsVisible() and dest.action)
    for _, row in ipairs({first, second}) do
        A_Admin.ClearActionBars()
        row:GetScript('OnDragStart')(row)
        local kind,id = GetCursorInfo()
        assert(kind == 'battlepet' and id == row.petID and select('#', GetCursorInfo()) == 2)
        dest:GetScript('OnReceiveDrag')(dest); A_Admin.AdvanceTime(.3)
        assert(GetCursorInfo() == nil and HasAction(dest.action))
        local actionKind, actionID = GetActionInfo(dest.action)
        assert(actionKind == 'summonpet' and actionID == id)
        assert(C_ActionBar.GetActionTexture(dest.action) and dest.icon:GetTexture())
    end
"#;

prefork_full_ui_case! {
fn original_pet_rename_persists_two_names(env: &WowLuaEnv) {
    run_route(env, PET_RENAME);
}
}
const PET_RENAME: &str = r#"
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local id = ownedPet(1).petID
    for _, name in ipairs({'Audit Squirrel','Copper Squirrel'}) do
        local row
        for _, candidate in PetJournal.ScrollBox:EnumerateFrames() do
            if candidate.petID == id then row = candidate; break end
        end
        assert(row); petMenu(row,BATTLE_PET_RENAME)
        local d = assert(StaticPopup_FindVisible('BATTLE_PET_RENAME'))
        d:GetEditBox():SetText(name); assert(d:GetButton1():IsEnabled()); d:GetButton1():Click()
        A_Admin.AdvanceTime(.3)
        local _, actual = C_PetJournal.GetPetInfoByPetID(id)
        assert(actual==name, 'rename did not persist')
        assert(PetJournalPetCard.PetInfo.name:GetText()==name)
    end
"#;

prefork_full_ui_case! {
fn original_pet_favorite_menu_toggles_state(env: &WowLuaEnv) {
    run_route(env, PET_FAVORITE);
}
}
const PET_FAVORITE: &str = r#"
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local id = ownedPet(1).petID
    assert(not C_PetJournal.PetIsFavorite(id))
    for _, value in ipairs({true,false}) do
        local row
        for _, candidate in PetJournal.ScrollBox:EnumerateFrames() do
            if candidate.petID == id then row = candidate; break end
        end
        assert(row); petMenu(row,value and BATTLE_PET_FAVORITE or BATTLE_PET_UNFAVORITE)
        assert(C_PetJournal.PetIsFavorite(id)==value, 'favorite did not change')
        assert(PetJournalPetCard.PetInfo.favorite:IsShown()==value)
    end
"#;

prefork_full_ui_case! {
fn original_backpack_checkbox_toggles_catalog_currency(env: &WowLuaEnv) {
    run_route(env, CURRENCY);
}
}
const CURRENCY: &str = r#"
    ToggleCharacter('TokenFrame'); A_Admin.AdvanceTime(.2)
    local function watched(id)
        for i=1,C_CurrencyInfo.GetCurrencyListSize() do
            local v = C_CurrencyInfo.GetBackpackCurrencyInfo(i)
            if not v then return false end
            if v.currencyTypesID==id then return true end
        end
        error('unexpected backpack size')
    end
    local function findRow(id)
        return assert(TokenFrame.ScrollBox:FindFrameByPredicate(function(_,d) return d.currencyID==id end))
    end
    for _, id in ipairs({1792,2245}) do
        findRow(id):Click()
        local checkbox=TokenFramePopup.BackpackCheckbox
        for _, value in ipairs({false,true}) do
            assert(checkbox:IsVisible() and checkbox:IsEnabled() and checkbox:GetChecked()~=value)
            assert(watched(id)~=value and findRow(id).Content.WatchedCurrencyCheck:IsShown()~=value)
            checkbox:Click(); A_Admin.AdvanceTime(.3)
            assert(watched(id)==value and checkbox:GetChecked()==value)
            assert(findRow(id).Content.WatchedCurrencyCheck:IsShown()==value)
            assert(C_CurrencyInfo.GetCurrencyInfo(id).isShowInBackpack==value)
        end
    end
"#;

prefork_full_ui_case! {
fn original_pet_collected_checkbox_changes_list(env: &WowLuaEnv) {
    run_route(env, PET_FILTER);
}
}
const PET_FILTER: &str = r#"
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local total, owned = C_PetJournal.GetNumPets()
    assert(owned > 0 and total >= owned)
    for _, value in ipairs({false,true}) do
        PetJournal.FilterDropdown:OpenMenu(); A_Admin.AdvanceTime(.2); clickText(COLLECTED)
        A_Admin.AdvanceTime(.3)
        assert(PetJournalFilterDropdown_GetCollectedFilter()==value, 'collected filter did not change')
        local expected = value and total or total-owned
        assert(C_PetJournal.GetNumPets()==expected)
        assert(PetJournal.ScrollBox:GetDataProvider():GetSize()==expected)
        local menu=Menu.GetManager():GetOpenMenu(); if menu then Menu.GetManager():CloseMenu(menu) end
    end
"#;

prefork_full_ui_case! {
fn original_toy_collected_checkbox_changes_list(env: &WowLuaEnv) {
    run_route(env, TOY_FILTER);
}
}
const TOY_FILTER: &str = r#"
    ToggleCollectionsJournal(3); A_Admin.AdvanceTime(.3)
    local total = C_ToyBox.GetNumFilteredToys()
    local owned = 0
    for i=1,total do if PlayerHasToy(C_ToyBox.GetToyFromIndex(i)) then owned=owned+1 end end
    assert(owned > 0)
    for _, value in ipairs({false,true}) do
        ToyBox.FilterDropdown:OpenMenu(); A_Admin.AdvanceTime(.2); clickText(COLLECTED)
        A_Admin.AdvanceTime(.3)
        assert(C_ToyBox.GetCollectedShown()==value, 'collected filter did not change')
        assert(C_ToyBox.GetNumFilteredToys()==(value and total or total-owned))
        local menu=Menu.GetManager():GetOpenMenu(); if menu then Menu.GetManager():CloseMenu(menu) end
    end
"#;
