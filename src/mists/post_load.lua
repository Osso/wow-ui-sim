-- Mists post-load workarounds that need to wrap functions defined by
-- FrameXML / Blizzard_* addons.

if Syndicator ~= nil and SYNDICATOR_CONFIG == nil then
  SYNDICATOR_CONFIG = {}
end

if type(FogOfWarFrameMixin) ~= "table" then
  FogOfWarFrameMixin = {}

  function FogOfWarFrameMixin:OnLoad()
    if type(self.RegisterEvent) == "function" then
      self:RegisterEvent("FOG_OF_WAR_UPDATED")
    end
  end

  function FogOfWarFrameMixin:OnEvent(event, ...)
    if event == "FOG_OF_WAR_UPDATED" then
      self:TryFindingBestFogOfWarID(true)
    end
  end

  function FogOfWarFrameMixin:SetFogOfWarID(fogOfWarID, forceUpdate)
    if self.fogOfWarID ~= fogOfWarID or forceUpdate then
      self.fogOfWarID = fogOfWarID
      self:UpdateFogOfWar()
    end
  end

  function FogOfWarFrameMixin:OnUiMapChanged(_uiMapID)
    self:TryFindingBestFogOfWarID()
  end

  function FogOfWarFrameMixin:UpdateFogOfWar()
    local fogOfWarInfo = nil
    if self.fogOfWarID ~= nil and C_FogOfWar ~= nil and type(C_FogOfWar.GetFogOfWarInfo) == "function" then
      fogOfWarInfo = C_FogOfWar.GetFogOfWarInfo(self.fogOfWarID)
    end

    if type(fogOfWarInfo) == "table" then
      if type(self.SetFogOfWarBackgroundAtlas) == "function" then
        self:SetFogOfWarBackgroundAtlas(fogOfWarInfo.backgroundAtlas)
      end
      if type(self.SetFogOfWarMaskAtlas) == "function" then
        self:SetFogOfWarMaskAtlas(fogOfWarInfo.maskAtlas)
      end
      if type(self.SetMaskScalar) == "function" then
        self:SetMaskScalar(fogOfWarInfo.maskScalar)
      end
      if type(self.Show) == "function" then
        self:Show()
      end
    elseif type(self.Hide) == "function" then
      self:Hide()
    end
  end

  function FogOfWarFrameMixin:TryFindingBestFogOfWarID(forceUpdate)
    if type(self.GetUiMapID) ~= "function" then
      return
    end
    local uiMapID = self:GetUiMapID()
    if uiMapID == nil or C_FogOfWar == nil or type(C_FogOfWar.GetFogOfWarForMap) ~= "function" then
      return
    end
    self:SetFogOfWarID(C_FogOfWar.GetFogOfWarForMap(uiMapID), forceUpdate)
  end

  function FogOfWarFrameMixin:OnShow()
    self:TryFindingBestFogOfWarID()
  end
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

if type(ToggleStoreUI) == "function"
   and rawget(_G, "__wow_sim_mists_store_toggle_wrapped") ~= true then
  local function syncStoreFrameVisibility(shown)
    rawset(_G, "__wow_sim_mists_store_shown", shown and true or false)
    pcall(LoadAddOn, "Blizzard_CatalogShop")
    local catalogFrame = rawget(_G, "CatalogShopFrame")
    if catalogFrame and type(catalogFrame.SetShown) == "function" then
      catalogFrame:SetShown(shown and true or false)
    end
  end

  local originalStoreFrameIsShown = StoreFrame_IsShown
  function StoreFrame_IsShown()
    if rawget(_G, "__wow_sim_mists_store_shown") == true then
      return true
    end
    return originalStoreFrameIsShown and originalStoreFrameIsShown() or false
  end

  function ToggleStoreUI()
    local wasShown = rawget(_G, "__wow_sim_mists_store_shown") == true
    syncStoreFrameVisibility(not wasShown)
    if type(UpdateMicroButtons) == "function" then
      UpdateMicroButtons()
    end
  end

  if StoreMicroButton and type(StoreMicroButton.SetScript) == "function" then
    StoreMicroButton:SetScript("OnClick", function(self)
      return ToggleStoreUI()
    end)
  end
  if type(StoreMicroButtonMixin) == "table" then
    StoreMicroButtonMixin.OnClick = function(self)
      return ToggleStoreUI()
    end
  end

  if type(SetStoreUIShown) == "function" then
    function SetStoreUIShown(shown, ...)
      syncStoreFrameVisibility(shown)
      if type(UpdateMicroButtons) == "function" then
        UpdateMicroButtons()
      end
    end
  end

  rawset(_G, "__wow_sim_mists_store_toggle_wrapped", true)
end

local function HideDuplicateCharacterFrameTitle()
  if type(CharacterFrame) ~= "table" then
    return
  end

  local directTitle = CharacterFrame.TitleText
  local titleContainer = CharacterFrame.TitleContainer
  local containerTitle = type(titleContainer) == "table" and titleContainer.TitleText or nil
  if directTitle ~= nil and containerTitle ~= nil and directTitle ~= containerTitle
     and type(containerTitle.Hide) == "function" then
    containerTitle:Hide()
  end
end

HideDuplicateCharacterFrameTitle()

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

local function PatchMistsCollectionsJournal()
  if type(CollectionsJournal) ~= "table"
     or rawget(_G, "__wow_sim_mists_collections_journal_patched") == true then
    return
  end

  local wardrobeTab = rawget(_G, "CollectionsJournalTab5")
  if wardrobeTab and wardrobeTab.Hide then
    wardrobeTab:Hide()
    if wardrobeTab.Disable then
      wardrobeTab:Disable()
    end
  end
  rawset(_G, "CollectionsJournalTab5", nil)
  rawset(_G, "WardrobeCollectionFrame", nil)
  rawset(_G, "WardrobeFrame", nil)

  PanelTemplates_SetNumTabs(CollectionsJournal, 4)
  if CollectionsJournal.selectedTab and CollectionsJournal.selectedTab > 4 then
    PanelTemplates_SetTab(CollectionsJournal, 1)
  end

  local titles = {
    [1] = MOUNTS,
    [2] = PET_JOURNAL,
    [3] = TOY_BOX,
    [4] = HEIRLOOMS,
  }

  function CollectionsJournal_ValidateTab(tabNum)
    return type(tabNum) == "number" and tabNum >= 1 and tabNum <= 4
  end

  function CollectionsJournal_UpdateSelectedTab(self)
    local selected = CollectionsJournal_GetTab(self)
    if not CollectionsJournal_ValidateTab(selected) then
      PanelTemplates_SetTab(self, 1)
      selected = 1
    end

    MountJournal:SetShown(selected == 1)
    PetJournal:SetShown(selected == 2)
    ToyBox:SetShown(selected == 3)
    HeirloomsJournal:SetShown(selected == 4)
    self:SetTitle(titles[selected] or COLLECTIONS)

    if EventRegistry and EventRegistry.TriggerEvent then
      EventRegistry:TriggerEvent("CollectionsJournal.TabSet", CollectionsJournal, selected)
    end
  end

  rawset(_G, "__wow_sim_mists_collections_journal_patched", true)
end

PatchMistsCollectionsJournal()
