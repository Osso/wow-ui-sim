-- A ghost comes back at the spirit healer NPC (`StaticPopup.lua:2187-2292`).
A_Admin.SetManualClock(100)
UnghostCount = 0
local watcher = CreateFrame("Frame")
watcher:RegisterEvent("PLAYER_UNGHOST")
watcher:SetScript("OnEvent", function() UnghostCount = UnghostCount + 1 end)
local function become_ghost()
    A_Admin.SetPlayerHealth(0, 650)
    RepopMe()
    assert(UnitIsGhost("player"))
end
local function assert_alive()
    assert(UnitHealth("player") == 650 and not UnitIsDeadOrGhost("player"), "the healer revives")
end
local function healer_window(name)
    return _G[assert(StaticPopup_Visible(name), name .. " must open")]
end

assert(not CheckSpiritHealerDist())
become_ghost()
AcceptXPLoss()
assert(UnitIsGhost("player"), "no healer is near")
A_Admin.SetResSicknessDuration("10 Min")
A_Admin.SetSpiritHealer(true)
local window = healer_window("XP_LOSS")
A_Admin.AdvanceTime(.1)
assert(window:IsShown() and CheckSpiritHealerDist())
A_Admin.SetSpiritHealer(false)
A_Admin.AdvanceTime(.1)
assert(not window:IsShown() and UnitIsGhost("player"), "the player walked away")

for _, name in ipairs({ "XP_LOSS", "XP_LOSS_NO_SICKNESS", "XP_LOSS_NO_DURABILITY" }) do
    if not UnitIsGhost("player") then become_ghost() end
    A_Admin.SetResSicknessDuration(name ~= "XP_LOSS_NO_SICKNESS" and "10 Min" or nil)
    A_Admin.SetSpiritHealer(true)
    if name == "XP_LOSS_NO_DURABILITY" then
        StaticPopup_Hide("XP_LOSS")
        StaticPopup_Show(name, "10 Min").data = "10 Min"
    end
    window = healer_window(name)
    window.button1:Click()
    assert(window:IsShown() and UnitIsGhost("player"), "the window asks again")
    window.button1:Click()
    assert(not window:IsShown() and not CheckSpiritHealerDist())
    assert_alive()
end
