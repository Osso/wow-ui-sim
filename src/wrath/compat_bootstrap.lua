-- Wrath-era global aliases and stubs.
-- Loaded only when the client-wrath feature is active.
-- All definitions are guarded by nil-checks so later Blizzard Lua can override.

-- ─── Lua 5.0-era string/math aliases ────────────────────────────────────────
-- These lived as top-level globals in Wrath but retail removed them.

if gsub == nil and string ~= nil then gsub = string.gsub end
if strfind == nil and string ~= nil then strfind = string.find end
if strlower == nil and string ~= nil then strlower = string.lower end
if strupper == nil and string ~= nil then strupper = string.upper end
if strlen == nil and string ~= nil then strlen = string.len end
-- strsub and strconcat are registered from Rust (missing_surface.rs)
if strchar == nil and string ~= nil then strchar = string.char end
if strbyte == nil and string ~= nil then strbyte = string.byte end
if strrep == nil and string ~= nil then strrep = string.rep end
if strrev == nil and string ~= nil then strrev = string.reverse end
-- Lua 4 math globals: angles are in degrees. Later clients define them in
-- Blizzard_SharedXMLBase/Compat.lua; 3.x has them natively (INFERRED: its UI
-- calls `sin(elapsed*360)` and puts all of them in RestrictedEnvironment.lua).
abs = abs or math.abs
acos = acos or function(x) return math.deg(math.acos(x)) end
asin = asin or function(x) return math.deg(math.asin(x)) end
atan = atan or function(x) return math.deg(math.atan(x)) end
atan2 = atan2 or function(y, x) return math.deg(math.atan2(y, x)) end
ceil = ceil or math.ceil
cos = cos or function(x) return math.cos(math.rad(x)) end
deg = deg or math.deg
exp = exp or math.exp
floor = floor or math.floor
frexp = frexp or math.frexp
ldexp = ldexp or math.ldexp
log = log or math.log
log10 = log10 or math.log10
max = max or math.max
min = min or math.min
mod = mod or math.fmod
rad = rad or math.rad
random = random or math.random
sin = sin or function(x) return math.sin(math.rad(x)) end
sqrt = sqrt or math.sqrt
tan = tan or function(x) return math.tan(math.rad(x)) end
if rawget(_G, "PI") == nil then PI = math.pi end

-- Math aliases with the semantics of later clients' `Compat.lua`: angles are degrees.
local math = math
local mathAliases = {
  acos = function(x) return math.deg(math.acos(x)) end,
  asin = function(x) return math.deg(math.asin(x)) end,
  atan = function(x) return math.deg(math.atan(x)) end,
  atan2 = function(x, y) return math.deg(math.atan2(x, y)) end,
  cos = function(x) return math.cos(math.rad(x)) end,
  sin = function(x) return math.sin(math.rad(x)) end,
  tan = function(x) return math.tan(math.rad(x)) end,
  deg = math.deg,
  exp = math.exp,
  frexp = math.frexp,
  ldexp = math.ldexp,
  log = math.log,
  log10 = math.log10,
  rad = math.rad,
}
for name, alias in pairs(mathAliases) do
  if rawget(_G, name) == nil then _G[name] = alias end
end

-- strjoin and strsplit are registered from Rust (utility_system_spell).
-- strconcat is registered from Rust (missing_surface.rs).

-- ─── Wrath-only API stubs ────────────────────────────────────────────────────

if BNGetMaxPlayersInConversation == nil then
  function BNGetMaxPlayersInConversation()
    return 10
  end
end

-- World map player arrow. The client draws a model that it owns; the simulator
-- shows the minimap arrow texture in a frame of the same role (INFERRED).
if CreateWorldMapArrowFrame == nil then
  function CreateWorldMapArrowFrame(parent)
    if PlayerArrowFrame then return end
    local arrow = CreateFrame("Frame", "PlayerArrowFrame", parent)
    arrow:SetSize(32, 32)
    arrow:SetFrameLevel(parent:GetFrameLevel() + 20)
    local texture = arrow:CreateTexture("PlayerArrowFrameTexture", "OVERLAY")
    texture:SetAllPoints()
    texture:SetTexture("Interface\\Minimap\\MinimapArrow")
    arrow:Hide()
  end

  function PositionWorldMapArrowFrame(point, relativeTo, relativePoint, x, y)
    PlayerArrowFrame:ClearAllPoints()
    PlayerArrowFrame:SetPoint(point, relativeTo, relativePoint, x, y)
  end

  function ShowWorldMapArrowFrame(show)
    PlayerArrowFrame:SetShown(show and true or false)
  end

  -- Refreshes the facing of the client's model. A texture has nothing to refresh.
  function UpdateWorldMapArrowFrames()
  end
end

-- Scales the 1024x768 full-screen world map to fit the screen (INFERRED).
if SetupFullscreenScale == nil then
  function SetupFullscreenScale(frame)
    frame:SetScale(math.min(UIParent:GetWidth() / 1024, UIParent:GetHeight() / 768))
  end
end

if FCF_DockUpdate == nil then
  function FCF_DockUpdate()
  end
end

if FillLocalizedClassList == nil then
  function FillLocalizedClassList(classTable)
    if type(classTable) ~= "table" then
      return
    end
    -- Populate with minimal wrath class stubs so iterators don't crash.
    local classes = {
      "WARRIOR", "PALADIN", "HUNTER", "ROGUE", "PRIEST",
      "SHAMAN", "MAGE", "WARLOCK", "DRUID", "DEATHKNIGHT",
    }
    for _, class in ipairs(classes) do
      if classTable[class] == nil then
        classTable[class] = class
      end
    end
  end
end

if GetActionBarPage == nil then
  function GetActionBarPage()
    return 1
  end
end

if GetArenaTeam == nil then
  function GetArenaTeam()
    return nil
  end
end

if GetAvailableRoles == nil then
  function GetAvailableRoles()
    return false, false, false
  end
end

if GetCompanionInfo == nil then
  function GetCompanionInfo()
    return nil
  end
end

if GetCurrentMultisampleFormat == nil then
  function GetCurrentMultisampleFormat()
    return 0
  end
end

if GetCurrentResolution == nil then
  function GetCurrentResolution()
    return 1
  end
end

if GetExistingLocales == nil then
  function GetExistingLocales()
    return "enUS"
  end
end

if GetGMTicket == nil then
  function GetGMTicket()
    return nil
  end
end

if GetMasterLootCandidate == nil then
  function GetMasterLootCandidate()
    return nil
  end
end

if GetModifiedClick == nil then
  function GetModifiedClick()
    return nil
  end
end

if GetNumBattlegroundTypes == nil then
  function GetNumBattlegroundTypes()
    return 0
  end
end

if GetNumTrackingTypes == nil then
  function GetNumTrackingTypes()
    return 0
  end
end

if GetNumVoiceSessions == nil then
  function GetNumVoiceSessions()
    return 0
  end
end

if GetNumWorldStateUI == nil then
  function GetNumWorldStateUI()
    return 0
  end
end

if GetPVPYesterdayStats == nil then
  function GetPVPYesterdayStats()
    return 0, 0
  end
end


if GetRefreshRates == nil then
  -- Vararg of available refresh rate ints. Return one (60Hz).
  function GetRefreshRates()
    return 60
  end
end

if GetRuneType == nil then
  function GetRuneType()
    return 1
  end
end

if GetScreenResolutions == nil then
  -- Vararg of "WxH" strings.
  function GetScreenResolutions()
    return "1024x768"
  end
end

if GetTextHeight == nil then
  function GetTextHeight()
    return 12
  end
end

if GetTrackingTexture == nil then
  function GetTrackingTexture()
    return nil
  end
end

if GetZonePVPInfo == nil then
  function GetZonePVPInfo()
    return nil
  end
end

-- The paperdoll is a 3D pet model. Model rendering is a permanent gap.
if SetPetStablePaperdoll == nil then
  function SetPetStablePaperdoll()
  end
end

if HasPetUI == nil then
  function HasPetUI()
    return false, false
  end
end

if IsListedInLFR == nil then
  function IsListedInLFR()
    return false
  end
end

if IsPartyLeader == nil then
  function IsPartyLeader()
    if type(UnitIsGroupLeader) == "function" then
      return UnitIsGroupLeader("party1")
    end
    return false
  end
end

if IsPetAttackAction == nil then
  function IsPetAttackAction()
    return false
  end
end

if IsStereoVideoAvailable == nil then
  function IsStereoVideoAvailable()
    return false
  end
end

if IsVoiceChatAllowedByServer == nil then
  function IsVoiceChatAllowedByServer()
    return false
  end
end

-- QuestDifficultyColors is supplied by Wrath FrameXML/Constants.lua
-- (VERIFIED, clean-room Q6); no simulator table is defined here.

if RegisterForSave == nil then
  function RegisterForSave()
  end
end

local selectedGuildRosterIndex = 0

if SetGuildRosterSelection == nil then
  function SetGuildRosterSelection(index)
    selectedGuildRosterIndex = tonumber(index) or 0
  end
end

if GetGuildRosterSelection == nil then
  function GetGuildRosterSelection()
    return selectedGuildRosterIndex
  end
end

if SetMaxBytes == nil then
  function SetMaxBytes()
  end
end

if SetPlayerTextureWidth == nil then
  function SetPlayerTextureWidth()
  end
end

if debuginfo == nil then
  function debuginfo()
    return ""
  end
end

-- ─── Additional Wrath-only stubs (batch 3.3b) ────────────────────────────────

if strmatch == nil and string ~= nil then strmatch = string.match end

if Blizzard_CombatLog_RefreshGlobalLinks == nil then
  function Blizzard_CombatLog_RefreshGlobalLinks()
  end
end

if GetActionBarToggles == nil then
  function GetActionBarToggles()
    return false, false, false, false, false, false
  end
end

if GetActiveVoiceChannel == nil then
  function GetActiveVoiceChannel()
    return nil
  end
end

if GetAdjustedSkillPoints == nil then
  function GetAdjustedSkillPoints(level)
    return level
  end
end

if GetCVarMin == nil then
  function GetCVarMin()
    return 0
  end
end

if GetMultiCastBarOffset == nil then
  function GetMultiCastBarOffset()
    return 0
  end
end

if GetMultisampleFormats == nil then
  -- Wrath caller iterates select("#", ...) in steps of 3 expecting
  -- (colorBits, depthBits, multiSample) triples. We have none — return nothing.
  function GetMultisampleFormats()
  end
end


if GetPVPLifetimeStats == nil then
  function GetPVPLifetimeStats()
    return 0, 0, 0
  end
end

if GetPVPSessionStats == nil then
  function GetPVPSessionStats()
    return 0, 0
  end
end

if GetVoiceCurrentSessionID == nil then
  function GetVoiceCurrentSessionID()
    return nil
  end
end

if GetVoiceSessionInfo == nil then
  function GetVoiceSessionInfo()
    return nil
  end
end

if InitWorldMapPing == nil then
  function InitWorldMapPing()
  end
end

if IsEquippedAction == nil then
  function IsEquippedAction()
    return false
  end
end

if IsRaidOfficer == nil then
  function IsRaidOfficer()
    return false
  end
end

function IsUsableAction(action)
  return C_ActionBar.IsUsableAction(action)
end

if IsVoiceChatEnabled == nil then
  function IsVoiceChatEnabled()
    return false
  end
end

-- Frame proxy stubs moved to compat_frame_proxies.lua (wrath-only — these
-- conflict with real frames defined by Blizzard_SharedXML under mists).

-- ─── Additional Wrath-only stubs (batch 3.3c) ────────────────────────────────

if rawget(_G, "Blizzard_CombatLog_Update_QuickButtons") == nil then
  function Blizzard_CombatLog_Update_QuickButtons()
    return nil
  end
end

if rawget(_G, "GetCVarMax") == nil then
  function GetCVarMax(name)
    return 1
  end
end

if rawget(_G, "GetHonorCurrency") == nil then
  function GetHonorCurrency()
    return 0
  end
end

if rawget(_G, "GetNumVoiceSessionMembersBySessionID") == nil then
  function GetNumVoiceSessionMembersBySessionID(id)
    return 0
  end
end

if rawget(_G, "GetPVPRankInfo") == nil then
  function GetPVPRankInfo(rank, faction)
    return "", 0
  end
end

if rawget(_G, "IsConsumableAction") == nil then
  function IsConsumableAction(slot)
    return false
  end
end

if rawget(_G, "UnitCharacterPoints") == nil then
  function UnitCharacterPoints(unit)
    return 0, 0
  end
end

-- Phase 4.1: globals that surfaced after the previous batches landed.

if rawget(_G, "FCF_GetCurrentChatFrame") == nil then
  function FCF_GetCurrentChatFrame()
    return rawget(_G, "DEFAULT_CHAT_FRAME")
  end
end

if rawget(_G, "GetArenaCurrency") == nil then
  function GetArenaCurrency()
    return 0
  end
end

if rawget(_G, "GetTabardCreationCost") == nil then
  function GetTabardCreationCost()
    return 0
  end
end

if rawget(_G, "GetTerrainMip") == nil then
  function GetTerrainMip()
    return 0
  end
end

if rawget(_G, "GetVideoCaps") == nil then
  -- Returns a table of capability flags in real wrath. Empty table is a safe
  -- fallback — callers do `caps.foo` lookups that all return nil.
  function GetVideoCaps()
    return {}
  end
end

if rawget(_G, "IsStackableAction") == nil then
  function IsStackableAction(slot)
    return false
  end
end

if rawget(_G, "UnitPVPRank") == nil then
  function UnitPVPRank(unit)
    return 0
  end
end

if rawget(_G, "GetActionText") == nil then
  function GetActionText(slot)
    return ""
  end
end

if rawget(_G, "GetCurrentArenaSeason") == nil then
  function GetCurrentArenaSeason()
    return 8 -- UNVERIFIED fixture; 0 shows the off-season notice
  end
end

if rawget(_G, "GetCurrentMapDungeonLevel") == nil then
  function GetCurrentMapDungeonLevel()
    return 0, 0
  end
end

if rawget(_G, "GetPVPRankProgress") == nil then
  function GetPVPRankProgress()
    return 0
  end
end

if rawget(_G, "DungeonUsesTerrainMap") == nil then
  function DungeonUsesTerrainMap()
    return false
  end
end

if rawget(_G, "GetPreviousArenaSeason") == nil then
  function GetPreviousArenaSeason()
    return 7
  end
end

-- ─── CVar defaults for wrath options panels ──────────────────────────────────
-- Wrath FrameXML/AudioOptionsPanels.lua reads `voiceChatMode` via
-- BlizzardOptionsPanel_GetCVarSafe and immediately does `voiceChatMode + 1`
-- for tooltip-key composition, with no nil guard. Real WoW ships a CVar
-- default of "0"; the simulator's CVar registry doesn't include wrath-era
-- audio CVars, so the local goes nil and arithmetic errors out. Seed the
-- value here so the panel loads cleanly.
if type(SetCVar) == "function" and (GetCVar == nil or GetCVar("voiceChatMode") == nil) then
  SetCVar("voiceChatMode", "0")
end

-- Battle.net character blocks and guild members' last-online time are not modeled.
if rawget(_G, "BNGetNumBlockedToons") == nil then
  function BNGetNumBlockedToons() return 0 end
end

if rawget(_G, "BNGetSelectedToonBlock") == nil then
  function BNGetSelectedToonBlock() return 0 end
end

if rawget(_G, "GetGuildRosterLastOnline") == nil then
  -- years, months, days, hours; the panel then shows "< an hour".
  function GetGuildRosterLastOnline() return 0, 0, 0, 0 end
end

-- Other players' Raid Browser listings are not modeled: a search finds nobody.
if rawget(_G, "SearchLFGJoin") == nil then
  local joinedID
  function SearchLFGJoin(_, id) joinedID = id end
  function SearchLFGLeave() joinedID = nil end
  function SearchLFGGetJoinedID() return joinedID end
  function SearchLFGGetNumResults() return 0, 0 end
  function SearchLFGGetResults() end
  function SearchLFGGetPartyResults() end
  function SearchLFGGetEncounterResults() end
  function SearchLFGSort() end
  function RefreshLFGList() end
end

-- Wintergrasp battle times and battlemaster windows are not modeled; the
-- battleground list keeps its one order.
if rawget(_G, "GetWintergraspWaitTime") == nil then
  function GetWintergraspWaitTime() return 9000 end
  function CanQueueForWintergrasp() return false end
  function SortBGList() end
  function CloseBattlefield() end
end
