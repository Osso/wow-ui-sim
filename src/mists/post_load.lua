-- Mists post-load workarounds that need to wrap functions defined by
-- FrameXML / Blizzard_* addons.

if Syndicator ~= nil and SYNDICATOR_CONFIG == nil then
  SYNDICATOR_CONFIG = {}
end

if rawget(_G, "__wow_sim_mists_blizzmove_startup_scan_disabled") ~= true then
  local blizzMove = rawget(_G, "BlizzMove")
  if type(blizzMove) ~= "table" and type(LibStub) == "function" then
    local ok, addon = pcall(function()
      return LibStub("AceAddon-3.0"):GetAddon("BlizzMove", true)
    end)
    if ok then
      blizzMove = addon
    end
  end

  if type(blizzMove) == "table" then
    function blizzMove:OnInitialize()
      self.initialized = true
    end

    function blizzMove:ProcessFrames(_addOnName)
    end

    function blizzMove:ADDON_LOADED(_event, _addOnName)
    end

    rawset(_G, "__wow_sim_mists_blizzmove_startup_scan_disabled", true)
  end
end

-- The community listfile has no GuildCommunities micro button art, so the vendor
-- texture names resolve to nothing. Retire this when the listfile names them.
if type(LoadMicroButtonTextures) == "function"
   and rawget(_G, "__wow_sim_mists_micro_button_textures_wrapped") ~= true then
  local original = LoadMicroButtonTextures
  local aliases = {
    GuildCommunities = "Socials",
    ["GuildCommunities-GuildColor"] = "Socials",
  }

  function LoadMicroButtonTextures(button, name, ...)
    return original(button, aliases[name] or name, ...)
  end

  if GuildMicroButton then
    LoadMicroButtonTextures(GuildMicroButton, "GuildCommunities")
  end

  rawset(_G, "__wow_sim_mists_micro_button_textures_wrapped", true)
end

local function ResizeVisibleSpellBookBottomTabs()
  if type(SpellBookFrame) ~= "table" or type(PanelTemplates_TabResize) ~= "function" then
    return
  end

  for index = 1, 5 do
    local tab = rawget(_G, "SpellBookFrameTabButton" .. index)
    if tab and tab:IsShown() then
      PanelTemplates_TabResize(tab, 0, nil, 36, SpellBookFrame.maxTabWidth or 88)
    end
  end
end

local function PatchSpellBookBottomTabSizing()
  if type(SpellBookFrame) ~= "table"
     or type(SpellBookFrame.Update) ~= "function"
     or rawget(_G, "__wow_sim_mists_spellbook_tabs_wrapped") == true then
    return
  end

  local original = SpellBookFrame.Update
  function SpellBookFrame:Update(...)
    local result = { original(self, ...) }
    ResizeVisibleSpellBookBottomTabs()
    return unpack(result)
  end

  rawset(_G, "__wow_sim_mists_spellbook_tabs_wrapped", true)
end

PatchSpellBookBottomTabSizing()
ResizeVisibleSpellBookBottomTabs()

local function LayoutSpecializationBody(frame)
  if type(frame) ~= "table" or type(frame.spellsScroll) ~= "table" then
    return
  end

  local scrollChild = frame.spellsScroll.child
  if type(scrollChild) ~= "table"
     or type(scrollChild.description) ~= "table"
     or type(scrollChild.Seperator) ~= "table" then
    return
  end

  local separator = scrollChild.Seperator
  separator:ClearAllPoints()
  separator:SetPoint("TOP", scrollChild.description, "BOTTOM", 0, -8)

  local ability1 = scrollChild.abilityButton1
  local ability2 = scrollChild.abilityButton2
  local ability3 = scrollChild.abilityButton3
  local ability4 = scrollChild.abilityButton4
  if not (ability1 and ability2 and ability3 and ability4) then
    return
  end

  ability1:ClearAllPoints()
  ability1:SetPoint("TOPLEFT", separator, "BOTTOMLEFT", -5, -18)
  ability2:ClearAllPoints()
  ability2:SetPoint("TOPLEFT", ability1, "TOPLEFT", 180, 0)
  ability3:ClearAllPoints()
  ability3:SetPoint("TOPLEFT", ability1, "BOTTOMLEFT", 0, -20)
  ability4:ClearAllPoints()
  ability4:SetPoint("TOPLEFT", ability3, "TOPLEFT", 180, 0)
end

local function PatchSpecializationBodyLayout()
  if type(PlayerTalentFrame_UpdateSpecFrame) ~= "function"
     or rawget(_G, "__wow_sim_mists_specialization_body_layout_wrapped") == true then
    return
  end

  local original = PlayerTalentFrame_UpdateSpecFrame
  function PlayerTalentFrame_UpdateSpecFrame(frame, ...)
    local result = { original(frame, ...) }
    LayoutSpecializationBody(frame)
    return unpack(result)
  end

  rawset(_G, "__wow_sim_mists_specialization_body_layout_wrapped", true)
end

PatchSpecializationBodyLayout()
LayoutSpecializationBody(rawget(_G, "PlayerTalentFrameSpecialization"))
