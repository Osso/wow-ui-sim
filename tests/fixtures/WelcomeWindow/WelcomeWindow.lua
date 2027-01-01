-- A bag addon that asks for a bag type at the first login and shows the bag as a preview.
local function CreateWindow(name)
    local window = CreateFrame("Frame", name, UIParent)
    window:SetSize(200, 100)
    window:SetPoint("CENTER")
    window:Hide()
    return window
end

local bag = CreateWindow("WelcomeWindow_Bag")
local welcome = CreateWindow("WelcomeWindow_Welcome")

function WelcomeWindow_Choose(bagType)
    WelcomeWindowDB = { bagType = bagType }
    welcome:Hide()
    bag:Hide()
end

local login = CreateFrame("Frame")
login:RegisterEvent("PLAYER_LOGIN")
login:SetScript("OnEvent", function()
    if WelcomeWindowDB then
        return
    end
    C_Timer.After(0, function()
        welcome:Show()
        bag:Show()
    end)
end)
