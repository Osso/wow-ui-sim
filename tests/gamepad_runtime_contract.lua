-- Shared Retail / Forever documented configuration and virtual output contract.
local gp = C_GamePad
assert(gp.GetDeviceMappedState() == nil)
local function config(vendor, product, label, rawIndex)
    return {
        configID = {vendorID=vendor, productID=product},
        name = label .. ' controller', labelStyle = label,
        rawButtonMappings = {{rawIndex=rawIndex, button='PAD1'}},
        rawAxisMappings = {{rawIndex=rawIndex, axis='LeftX'}},
        axisConfigs = {{axis='LeftX', scale=0.5}},
        stickConfigs = {{stick='Movement', axisX='LeftX', deadzone=0.2}},
    }
end
local first = config(1356, 1476, 'PlayStation', 1)
local second = config(1118, 654, 'Xbox', 2)
assert(gp.GetConfig(first.configID) == nil and gp.GetConfig(second.configID) == nil)
gp.SetConfig(first)
gp.SetConfig(second)
first.rawButtonMappings[1].rawIndex = 99
local readFirst = gp.GetConfig(first.configID)
local readSecond = gp.GetConfig(second.configID)
assert(readFirst.rawButtonMappings[1].rawIndex == 1 and readSecond.rawButtonMappings[1].rawIndex == 2)
assert(readFirst.labelStyle == 'PlayStation' and readSecond.labelStyle == 'Xbox')
assert(readFirst.rawAxisMappings[1].axis == 'LeftX' and readSecond.rawAxisMappings[1].rawIndex == 2)
assert(readFirst.axisConfigs[1].scale == 0.5 and readSecond.stickConfigs[1].deadzone == 0.2)
readFirst.rawAxisMappings[1].rawIndex = 99
assert(gp.GetConfig(first.configID).rawAxisMappings[1].rawIndex == 1)
assert(#gp.GetAllConfigIDs() == 2)
local function supplyDevice(id, vendor, product, red, green, blue)
    A_Admin.SetVirtualGamepad(string.format('{"id":%d,"vendorId":%d,"productId":%d,"name":"Virtual gamepad","labelStyle":"Generic","defaultLed":[%s,%s,%s]}',id,vendor,product,red,green,blue))
end
local function assertColor(red, green, blue)
    local c = gp.GetLedColor()
    local r,g,b = c:GetRGB()
    assert(r==red and g==green and b==blue)
    c.r = 99
    assert(gp.GetLedColor().r == red)
end
supplyDevice(7,1356,1476,0.1,0.2,0.3)
assert(gp.GetActiveDeviceID() == 7)
assert(gp.GetDeviceMappedState(999) == nil)
assert(gp.GetDeviceMappedState(7).labelStyle == 'Generic')
local publishedLabels = {}
local observer = CreateFrame('Frame')
observer:RegisterEvent('GAME_PAD_CONFIGS_CHANGED')
observer:SetScript('OnEvent', function(_, event)
    assert(event == 'GAME_PAD_CONFIGS_CHANGED')
    publishedLabels[#publishedLabels+1] = gp.GetDeviceMappedState(gp.GetActiveDeviceID()).labelStyle
end)
gp.ApplyConfigs()
assert(#publishedLabels == 1 and publishedLabels[1] == 'PlayStation')
assert(gp.GetDeviceMappedState(7).labelStyle == 'PlayStation')
assertColor(0.1,0.2,0.3)
gp.SetLedColor(CreateColor(0.7,0.4,0.1))
assertColor(0.7,0.4,0.1)
gp.ClearLedColor()
assertColor(0.1,0.2,0.3)
gp.SetVibration('Low', 0.25)
gp.SetVibration('High', 0.75)
assert(A_Admin.GetVirtualGamepadVibration('Low') == 0.25)
assert(A_Admin.GetVirtualGamepadVibration('High') == 0.75)
gp.StopVibration()
assert(A_Admin.GetVirtualGamepadVibration('Low') == 0 and A_Admin.GetVirtualGamepadVibration('High') == 0)
supplyDevice(19,1118,654,0.4,0.6,0.8)
assert(gp.GetActiveDeviceID() == 19 and gp.GetDeviceMappedState(7) == nil)
assert(gp.GetDeviceMappedState(19).labelStyle == 'Xbox')
assertColor(0.4,0.6,0.8)
gp.SetLedColor(CreateColor(0.9,0.1,0.2))
assertColor(0.9,0.1,0.2)
gp.ClearLedColor()
assertColor(0.4,0.6,0.8)
gp.SetVibration('Low', 0.6)
gp.SetVibration('High', 0.2)
assert(A_Admin.GetVirtualGamepadVibration('Low') == 0.6 and A_Admin.GetVirtualGamepadVibration('High') == 0.2)
gp.StopVibration()
assert(A_Admin.GetVirtualGamepadVibration('Low') == 0 and A_Admin.GetVirtualGamepadVibration('High') == 0)
gp.DeleteConfig(second.configID)
assert(gp.GetConfig(second.configID) == nil and gp.GetConfig(first.configID))
assert(#gp.GetAllConfigIDs() == 1)
assert(gp.GetDeviceMappedState(19).labelStyle == 'Xbox')
gp.ApplyConfigs()
assert(#publishedLabels == 2 and publishedLabels[2] == 'Generic')
assert(gp.GetDeviceMappedState(19).labelStyle == 'Generic')
gp.DeleteConfig(first.configID)
assert(gp.GetConfig(first.configID) == nil and #gp.GetAllConfigIDs() == 0)
