A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.3) end
local function open(tab)
    ToggleCollectionsJournal(tab)
    tick()
end
local function findFrame(pred)
    local frame = EnumerateFrames()
    while frame do
        if frame:IsVisible() and pred(frame) then return frame end
        frame = EnumerateFrames(frame)
    end
    error("visible original control not found")
end
local function drop(button, kind, id)
    local dest = ActionButton3
    assert(dest and dest:IsVisible() and dest.action)
    A_Admin.ClearActionBars()
    assert(not HasAction(dest.action))
    button:GetScript("OnDragStart")(button)
    assert(GetCursorInfo() ~= nil, "pickup left cursor empty")
    dest:GetScript("OnReceiveDrag")(dest)
    tick()
    assert(GetCursorInfo() == nil, "drop left cursor occupied")
    local actualKind, actualID = GetActionInfo(dest.action)
    assert(actualKind == kind and actualID == id, tostring(actualKind)..":"..tostring(actualID))
    assert(HasAction(dest.action) and C_ActionBar.HasAction(dest.action))
    assert(C_ActionBar.GetActionTexture(dest.action) and dest.icon:GetTexture(), "missing action icon")
end
local function searchMount(text)
    assert(MountJournalSearchBox:IsVisible())
    MountJournalSearchBox:SetText(text)
    tick()
end
local function searchToy(text)
    assert(ToyBox.searchBox:IsVisible())
    ToyBox.searchBox:SetText(text)
    tick()
end
local function findPet(name)
    return findFrame(function(f)
        return f.owned and f.petID and f.dragButton and f:GetScript("OnDragStart")
            and select(8, C_PetJournal.GetPetInfoByPetID(f.petID)) == name
    end)
end
local function toyIDs()
    local ids = {}
    for _, f in ipairs({ToyBox.iconsFrame:GetChildren()}) do
        if f:IsVisible() and f.itemID and f.itemID > 0 then ids[#ids + 1] = f.itemID end
    end
    return ids
end

if FOREVER_CASE == "mount_search" then
    open(1)
    assert(MountJournal.ScrollBox:GetDataProvider():GetSize() > 1)
    searchMount("Brown Horse")
    assert(MountJournal.ScrollBox:GetDataProvider():GetSize() == 1, "known mount search left stale rows")
    assert(C_MountJournal.GetDisplayedMountID(1) == 6)
    searchMount("ZzzAuditNobody")
    assert(MountJournal.ScrollBox:GetDataProvider():GetSize() == 0, "no-match mount search left stale rows")
elseif FOREVER_CASE == "toy_search" then
    open(3)
    assert(#toyIDs() > 1)
    searchToy("Reflector")
    local ids = toyIDs()
    assert(#ids == 1 and ids[1] == 18639)
    searchToy("ZzzAuditNobody")
    assert(#toyIDs() == 0)
elseif FOREVER_CASE == "mount_drag" then
    open(1)
    for _, value in ipairs({{"Brown Horse", 458, 6}, {"Swift Palomino", 23227, 91}}) do
        local button = findFrame(function(f)
            local parent = f:GetParent()
            return f.GetScript and f:GetScript("OnDragStart") and parent and parent.DragButton == f and f:IsEnabled() and parent.index
                and C_MountJournal.GetDisplayedMountInfo(parent.index) == value[1]
        end)
        local name, spell = C_MountJournal.GetDisplayedMountInfo(button:GetParent().index)
        assert(name == value[1] and spell == value[2])
        drop(button, "summonmount", value[3])
    end
elseif FOREVER_CASE == "toy_drag" then
    open(3)
    for _, value in ipairs({{"Reflector", 18639}, {"World Enlarger", 18660}}) do
        local button
        for _, f in ipairs({ToyBox.iconsFrame:GetChildren()}) do
            if f:IsVisible() and f.itemID == value[2] and PlayerHasToy(f.itemID) then button = f end
        end
        assert(button)
        drop(button, "item", value[2])
    end
elseif FOREVER_CASE == "pet_drag" then
    open(2)
    local first
    for _, name in ipairs({"Mechanical Squirrel", "Sprite Darter Hatchling"}) do
        local button = findPet(name)
        local guid = button.petID
        assert(guid ~= first)
        first = guid
        drop(button, "summonpet", guid)
    end
elseif FOREVER_CASE == "favorite" then
    open(2)
    local function clickMenu(row, label)
        A_Admin.SetMouseOverFrame(row)
        row:Click("RightButton")
        tick()
        local menu = findFrame(function(f)
            if not (f.GetRegions and f.GetScript and f:GetScript("OnClick")) then return false end
            for _, region in ipairs({f:GetRegions()}) do
                if region.GetText and region:GetText() == label then return true end
            end
        end)
        assert(menu:IsEnabled())
        menu:Click()
        tick()
    end
    local row = findPet("Mechanical Squirrel")
    local guid = row.petID
    assert(not C_PetJournal.PetIsFavorite(guid))
    clickMenu(row, BATTLE_PET_FAVORITE)
    assert(C_PetJournal.PetIsFavorite(guid))
    clickMenu(findPet("Mechanical Squirrel"), BATTLE_PET_UNFAVORITE)
    assert(not C_PetJournal.PetIsFavorite(guid))
else
    error("unknown collection test")
end
