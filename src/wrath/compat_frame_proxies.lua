-- Wrath-only no-op frame proxy.
--
-- Wrath UI code uses `PlayerArrowEffectFrame` as a frame object, but no vendor
-- XML creates it. A name that vendor XML creates must not get a proxy: the first
-- global keeps the name, so the proxy would hide the vendor object.

local function noopFrame()
  local t = {}
  setmetatable(t, { __index = function() return function() end end })
  return t
end

if PlayerArrowEffectFrame == nil then
  PlayerArrowEffectFrame = noopFrame()
end
