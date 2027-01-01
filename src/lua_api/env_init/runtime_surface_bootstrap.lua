-- Single publication-scoped exemption inventory; modeled Store catalog registration is separate.
-- Modern Retail-family profiles expose plain C_* tables (W4): no diagnostic
-- metatable and no publication-scoped exemption fields on them.
local classicCombat, forever, vanilla, modeledStoreCatalog,
  modeledStoreVas, retirePveFrameBridge, retireGlueOwnerDefaults,
  plainNamespaces, callWithoutTaint = ...
local strictNamespaces = {}
if classicCombat then
  strictNamespaces.C_CombatText = true
  strictNamespaces.C_SpellActivationOverlay = true
end
if forever then
  strictNamespaces.C_PlayerChoice = true
  strictNamespaces.C_RecentAllies = true
  strictNamespaces.C_PlayerMentorship = true
  strictNamespaces.C_SocialUI = true
  strictNamespaces.C_Flyout = true
end
if vanilla then
  strictNamespaces.C_LootHistory = true
  strictNamespaces.C_ProductChoice = true
  strictNamespaces.C_Engraving = true
end
for name in pairs(strictNamespaces) do
  local namespace = rawget(_G, name)
  if namespace == nil then
    namespace = {}
    rawset(_G, name, namespace)
  end
  if not plainNamespaces then
    rawset(namespace, "__wow_strict_namespace", true)
  end
end

local function __wow_noop()
end

-- WoW exposes debug.iscfunction (not a stock Lua 5.1 function): true for native
-- (C) functions, false for Lua closures. Back it with debug.getinfo's "what"
-- field (what == "C" for native functions).
if debug and rawget(debug, "iscfunction") == nil and type(debug.getinfo) == "function" then
  function debug.iscfunction(fn)
    if type(fn) ~= "function" then
      return false
    end
    local info = debug.getinfo(fn, "S")
    return info ~= nil and info.what == "C"
  end
end

local __wow_namespace_names = setmetatable({}, { __mode = "k" })
local __wow_namespace_mt = {
  __index = function(t, key)
    if rawget(t, "__wow_strict_namespace") then
      return nil
    end
    local removedMap = rawget(_G, "__wow_namespace_removed_keys")
    local removed = rawget(t, "__wow_ptr_removed_keys")
      or (type(removedMap) == "table" and removedMap[t])
      or rawget(t, "__wow_removed_keys")
    if type(removed) == "table" and removed[key] then
      return nil
    end
    __wow_log_nil_symbol_access(__wow_namespace_names[t], key)
    return nil
  end,
}

function __wow_log_nil_symbol_access(container, key)
  if type(__wow_record_nil_symbol_access) ~= "function" then
    return
  end

  local loggedNilSymbols = rawget(_G, "__wow_logged_nil_symbols")
  if type(loggedNilSymbols) ~= "table" then
    loggedNilSymbols = {}
    rawset(_G, "__wow_logged_nil_symbols", loggedNilSymbols)
  end
  local cacheKey = tostring(container) .. "\001" .. tostring(key)
  if loggedNilSymbols[cacheKey] then
    return
  end
  loggedNilSymbols[cacheKey] = true

  local source
  local line
  for level = 2, 8 do
    local info = debug.getinfo(level, "Sl")
    if info ~= nil and type(info.source) == "string" and info.source:sub(1, 1) == "@" then
      if info.source:find("runtime_surface_bootstrap.lua", 1, true) == nil then
        source = info.source
        line = info.currentline
        break
      end
    end
  end

  __wow_record_nil_symbol_access(container, key, source, line)
end

local function __wow_attach_namespace_name(namespace, name)
  if type(namespace) ~= "table" then
    return namespace
  end
  if plainNamespaces then
    return namespace
  end
  if name ~= nil then
    __wow_namespace_names[namespace] = name
  end
  local mt = getmetatable(namespace)
  if mt == nil then
    setmetatable(namespace, __wow_namespace_mt)
  elseif mt.__index == nil then
    setmetatable(namespace, __wow_namespace_mt)
  end
  return namespace
end

-- Shared by explicit namespace initializers in the later workaround bootstrap.
function __wow_namespace(defaults)
  return __wow_attach_namespace_name(defaults or {})
end

local function __wow_merge_namespace(existing, defaults)
  local namespace = type(existing) == "table" and existing or {}
  for key, value in pairs(defaults or {}) do
    if rawget(namespace, key) == nil then
      rawset(namespace, key, value)
    end
  end
  if not plainNamespaces then
    local mt = getmetatable(namespace)
    if mt == nil or mt.__index == nil then
      setmetatable(namespace, getmetatable(__wow_namespace()))
    end
  end
  return namespace
end

local __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY = 5
local __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE = 3
local __WOW_PURCHASE_ELIGIBILITY_OK = 0
local __WOW_VAS_SERVICE_NAME_CHANGE = 0
local __WOW_VAS_SERVICE_CHARACTER_TRANSFER = 4
local __WOW_VAS_SERVICE_GUILD_TRANSFER = 8

local function __wow_restore_secure_enum(enumName, values)
  local secureenv = rawget(_G, "__secureenv")
  if type(secureenv) ~= "table" then
    return
  end

  local enum = rawget(secureenv, "Enum")
  if type(enum) ~= "table" then
    enum = {}
    rawset(secureenv, "Enum", enum)
  end

  if rawget(enum, enumName) == nil then
    rawset(enum, enumName, values)
  end
end

__wow_restore_secure_enum("BattlepayCardType", {
  SmallCard = 0,
  MediumCard = 1,
  LargeHorizontalCard = 2,
  LargeVeritcalCard = 3,
  FullCardWithBuyButton = 4,
  MediumCardWithBuyButton = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
  LargeHorizontalCardWithBuyButton = 6,
  LargeVeritcalCardWithBuyButton = 7,
  FullCardWithNydusLinkButton = 8,
  LargeVeritcalPageableCardWithBuyButton = 9,
})
__wow_restore_secure_enum("BattlepayProductDecorator", {
  Boost = 0,
  Expansion = 1,
  WoWToken = 2,
  VasService = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
})
__wow_restore_secure_enum("PurchaseEligibility", {
  Ok = __WOW_PURCHASE_ELIGIBILITY_OK,
  PartiallyOwned = 1,
  Owned = 2,
  ExpansionTooLow = 3,
  ExpansionTooHigh = 4,
  MissingRequiredDeliverable = 5,
})
__wow_restore_secure_enum("VasServiceType", {
  NameChange = __WOW_VAS_SERVICE_NAME_CHANGE,
  FactionChange = 1,
  AppearanceChange = 2,
  RaceChange = 3,
  CharacterTransfer = __WOW_VAS_SERVICE_CHARACTER_TRANSFER,
  FactionTransfer = 5,
  GuildNameChange = 6,
  GuildFactionChange = 7,
  GuildTransfer = __WOW_VAS_SERVICE_GUILD_TRANSFER,
  GuildFactionTransfer = 9,
})

local function __wow_seed_namespace_names()
  for key, value in pairs(_G) do
    if type(key) == "string" and key:match("^C_[A-Za-z0-9_]+$") and type(value) == "table" then
      __wow_attach_namespace_name(value, key)
    end
  end
end

local __wow_store_state = rawget(_G, "__wow_store_state")
if type(__wow_store_state) ~= "table" then
  local featuredGroupID = 501
  local featuredEntryID = 1003
  local featuredProductID = 2003
  local vasServiceType = __WOW_VAS_SERVICE_NAME_CHANGE
  local vasDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE
  local fullCardWithBuy = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY
  local purchasable = __WOW_PURCHASE_ELIGIBILITY_OK
  local regionUS = REGION_US or 1

  local featuredEntry = {
    entryID = featuredEntryID,
    productID = featuredProductID,
    sharedData = {
      name = "Apprentice Rider Bundle",
      description = "A seeded store product used for simulator storefront coverage.",
      tooltip = "A seeded store product used for simulator storefront coverage.",
      texture = "Interface\\Icons\\Ability_Mount_RidingHorse",
      productDecorator = vasDecorator,
      cardType = fullCardWithBuy,
      buyableHere = true,
      eligibility = purchasable,
      flags = 0,
      currentDollars = 10,
      currentCents = 0,
      normalDollars = 10,
      normalCents = 0,
      deliverables = {},
      cards = {},
      vasServiceType = vasServiceType,
      canChangeAccount = true,
      canChangeBNetAccount = true,
      boostType = nil,
      instructions = "",
    },
  }

  __wow_store_state = {
    available = true,
    bnetGuid = 3001,
    gameAccounts = { "WoW2", "WoW3" },
    localAccounts = { WoW1 = 1001 },
    remoteAccounts = { WoW2 = 2002, WoW3 = 2003 },
    realms = {
      { virtualRealmAddress = 101, realmName = "Azeroth" },
      { virtualRealmAddress = 202, realmName = "Kalimdor" },
    },
    characters = {
      [101] = {
        { guid = 501001, name = "Simhero", realmName = "Azeroth", wowAccount = 1001, guildMaster = true },
        { guid = 501002, name = "Simshaman", realmName = "Azeroth", wowAccount = 1001, guildMaster = false },
      },
      [202] = {
        { guid = 602001, name = "KalimdorMage", realmName = "Kalimdor", wowAccount = 2002, guildMaster = false },
      },
    },
    productGroups = {
      { groupID = featuredGroupID, parentGroupID = 0 },
    },
    productGroupInfo = {
      [featuredGroupID] = {
        groupName = "Featured",
        texture = "Interface\\Icons\\INV_Misc_Coin_01",
        flags = 0,
        disabledTooltip = nil,
        displayType = 0,
      },
    },
    productsByGroup = {
      [featuredGroupID] = { featuredEntryID },
    },
    entriesByID = {
      [featuredEntryID] = featuredEntry,
    },
    productsByID = {
      [featuredProductID] = featuredEntry,
    },
    currencyInfo = {
      sharedData = {
        regionID = regionUS,
        requireLicenseAccept = false,
        browseHasStar = false,
        hideBrowseNotice = false,
        hideConfirmationBrowseNotice = false,
        licenseAcceptText = "",
        formatShort = "%s",
        formatLong = "%s",
      },
    },
  }
  rawset(_G, "__wow_store_state", __wow_store_state)
end

local function __wow_store_character_by_guid(guid)
  for _, realmCharacters in pairs(__wow_store_state.characters) do
    for _, character in ipairs(realmCharacters) do
      if character.guid == guid then
        return character
      end
    end
  end
  return nil
end

local function __wow_store_frame()
  local frame = rawget(_G, "StoreFrame")
  if frame ~= nil then
    return frame
  end

  local secureenv = rawget(_G, "__secureenv")
  if type(secureenv) == "table" then
    return rawget(secureenv, "StoreFrame")
  end
  return nil
end

-- Cleanup removes this public secure-only binding. Populate only an existing
-- registration; when absent, keep this compatibility table local to bootstrap.
local C_StoreSecure = rawget(_G, "C_StoreSecure")
if type(C_StoreSecure) == "table" then
  C_StoreSecure = __wow_merge_namespace(C_StoreSecure, {})
else
  C_StoreSecure = {}
end
-- Retail catalog, availability, currency and list methods use the c_api Store model.
if not modeledStoreCatalog then
C_StoreSecure.IsAvailable = function()
  return __wow_store_state.available == true
end
C_StoreSecure.HasPurchaseList = function()
  return true
end
C_StoreSecure.HasProductList = function()
  return true
end
C_StoreSecure.HasDistributionList = function()
  return true
end
C_StoreSecure.GetCurrencyID = function()
  return 1
end
C_StoreSecure.GetCurrencyInfo = function()
  return __wow_store_state.currencyInfo
end
C_StoreSecure.GetPurchaseList = function()
  if StoreFrame and type(StoreFrame.IsShown) == "function" and StoreFrame:IsShown() then
    A_Admin.FireEvent("STORE_PURCHASE_LIST_UPDATED")
  end
  return true
end
C_StoreSecure.GetProductList = function()
  local storeFrame = __wow_store_frame()
  local storeShown = storeFrame and type(storeFrame.IsShown) == "function" and storeFrame:IsShown()
  if storeShown then
    A_Admin.FireEvent("STORE_PRODUCTS_UPDATED")
    A_Admin.FireEvent("PRODUCT_DISTRIBUTIONS_UPDATED")
    if type(StoreFrame_OnEvent) == "function" then
      StoreFrame_OnEvent(storeFrame, "STORE_PRODUCTS_UPDATED")
    elseif type(StoreFrame_UpdateSelectedCategory) == "function" then
      StoreFrame_UpdateSelectedCategory()
      if type(StoreFrame_SetCategory) == "function" then
        StoreFrame_SetCategory(true)
      end
    end
  end
  return true
end
end
if not modeledStoreCatalog then
C_StoreSecure.GetProductGroupInfo = function(groupID)
  return __wow_store_state.productGroupInfo[groupID]
end
C_StoreSecure.GetProducts = function(groupID)
  return __wow_store_state.productsByGroup[groupID] or {}
end
C_StoreSecure.GetEntryInfo = function(entryID)
  return __wow_store_state.entriesByID[entryID]
end
C_StoreSecure.GetProductInfo = function(productID)
  return __wow_store_state.productsByID[productID]
end
end
if not modeledStoreVas then
C_StoreSecure.GetWoWAccountGUIDFromName = function(accountName, isLocalAccount)
  if isLocalAccount then
    return __wow_store_state.localAccounts[accountName]
  end
  return __wow_store_state.remoteAccounts[accountName]
end
C_StoreSecure.ValidateBnetTransfer = function(_email)
  A_Admin.FireEvent("VAS_TRANSFER_VALIDATION_UPDATE", false)
end
C_StoreSecure.GetBnetTransferInfo = function()
  return __wow_store_state.bnetGuid, __wow_store_state.gameAccounts
end
C_StoreSecure.GetRealmList = function()
  return __wow_store_state.realms
end
C_StoreSecure.GetVASRealmList = function()
  return __wow_store_state.realms
end
C_StoreSecure.GetCharactersForRealm = function(virtualRealmAddress, guildOnly)
  local allCharacters = __wow_store_state.characters[virtualRealmAddress] or {}
  if not guildOnly then
    return allCharacters
  end

  local guildCharacters = {}
  for _, character in ipairs(allCharacters) do
    if character.guildMaster then
      table.insert(guildCharacters, character)
    end
  end
  return guildCharacters
end
C_StoreSecure.GetCharacterInfoByGUID = function(guid)
  return __wow_store_character_by_guid(guid)
end
C_StoreSecure.GetEligibleRacesForVASService = function(_guid, _serviceType)
  return {
    { raceID = 1, raceName = "Human", isAlliedRace = false },
    { raceID = 29, raceName = "Void Elf", isAlliedRace = true },
  }
end
C_StoreSecure.GetVASGuildMasterInfoForCharacterByGUID = function(guid)
  if guid == 501001 then
    return {
      guildName = "Simulator Guild",
      guildMasterName = "Simleader",
    }
  end
  return nil
end
C_StoreSecure.GetVasServiceType = function(productID)
  local product = C_StoreSecure.GetProductInfo(productID)
  return product and product.sharedData and product.sharedData.vasServiceType or nil
end
end
if not modeledStoreCatalog then
C_StoreSecure.IsRegionLocked = function()
  return false
end
C_StoreSecure.GetLastProductListResponseError = function()
  return 0
end
end
if not modeledStoreVas then
C_StoreSecure.RequestRealmGuildMasterInfo = function(virtualRealmAddress)
  A_Admin.FireEvent("STORE_GUILD_MASTER_INFO_RECEIVED", virtualRealmAddress)
end
-- Wrath, Era and Anniversary: no native evidence. Forever has the request model
-- (c_store_secure_vas/shop_queries.rs); Mists does not have the function (answer 434).
if vanilla or not classicCombat then
C_StoreSecure.RequestCharacterGuildFollowInfo = function(guid, _virtualRealmAddress)
  A_Admin.FireEvent("STORE_GUILD_FOLLOW_INFO_RECEIVED", guid, { transferredRealm = "Kalimdor" })
end
end
end
if not modeledStoreVas then
C_StoreSecure.GetUnrevokedBoostInfo = function()
  return "Level 70 Character Boost", "Simhero", "Azeroth"
end
end
if not modeledStoreCatalog then
C_StoreSecure.RequestAllDynamicPriceInfo = __wow_noop
C_StoreSecure.HasDynamicPriceData = function()
  return true
end
C_StoreSecure.IsDynamicBundle = function()
  return false
end
end

local __wow_store_secure_state = {
  failure_code = nil,
  failure_reason = nil,
  confirmation_product_id = nil,
  confirmation_wallet_name = "Blizzard Balance",
  confirmation_current_dollars = 10,
  confirmation_current_cents = 0,
  completion_product_id = nil,
  completion_guid = nil,
  completion_realm_name = nil,
  completion_should_handle = false,
  purchase_in_progress = false,
  pre_generated_external_transaction_id = false,
}

local __wow_store_products = {
  [2003] = {
    productID = 2003,
    sharedData = {
      name = "Apprentice Rider Bundle",
      description = "Simulator store product.",
      tooltip = "",
      texture = "Interface\\Icons\\INV_Misc_Note_02",
      productDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
      vasServiceType = __WOW_VAS_SERVICE_NAME_CHANGE,
      cardType = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
      flags = 0,
      eligibility = __WOW_PURCHASE_ELIGIBILITY_OK,
      buyableHere = true,
      currentDollars = 10,
      currentCents = 0,
      normalDollars = 10,
      normalCents = 0,
      instructions = "",
      canChangeAccount = true,
      canChangeBNetAccount = true,
      canChangeRealm = true,
      deliverables = {},
      cards = {},
    },
  },
  [189] = {
    productID = 189,
    sharedData = {
      name = "Character Transfer",
      description = "Simulator character transfer.",
      tooltip = "",
      texture = "Interface\\Icons\\INV_Misc_Note_02",
      productDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
      vasServiceType = __WOW_VAS_SERVICE_CHARACTER_TRANSFER,
      cardType = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
      flags = 0,
      eligibility = __WOW_PURCHASE_ELIGIBILITY_OK,
      buyableHere = true,
      currentDollars = 25,
      currentCents = 0,
      normalDollars = 25,
      normalCents = 0,
      instructions = "",
      canChangeAccount = true,
      canChangeBNetAccount = true,
      canChangeRealm = true,
      deliverables = {},
      cards = {},
    },
  },
  [239] = {
    productID = 239,
    sharedData = {
      name = "Character Transfer Bundle",
      description = "Simulator transfer bundle.",
      tooltip = "",
      texture = "Interface\\Icons\\INV_Misc_Note_02",
      productDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
      vasServiceType = __WOW_VAS_SERVICE_CHARACTER_TRANSFER,
      cardType = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
      flags = 0,
      eligibility = __WOW_PURCHASE_ELIGIBILITY_OK,
      buyableHere = true,
      currentDollars = 25,
      currentCents = 0,
      normalDollars = 25,
      normalCents = 0,
      instructions = "",
      canChangeAccount = true,
      canChangeBNetAccount = true,
      canChangeRealm = true,
      deliverables = {},
      cards = {},
    },
  },
  [476] = {
    productID = 476,
    sharedData = {
      name = "Guild Transfer",
      description = "Simulator guild transfer.",
      tooltip = "",
      texture = "Interface\\Icons\\INV_Misc_Note_02",
      productDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
      vasServiceType = __WOW_VAS_SERVICE_GUILD_TRANSFER,
      cardType = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
      flags = 0,
      eligibility = __WOW_PURCHASE_ELIGIBILITY_OK,
      buyableHere = true,
      currentDollars = 35,
      currentCents = 0,
      normalDollars = 35,
      normalCents = 0,
      instructions = "",
      canChangeAccount = true,
      canChangeBNetAccount = true,
      canChangeRealm = true,
      deliverables = {},
      cards = {},
    },
  },
  [477] = {
    productID = 477,
    sharedData = {
      name = "Guild Transfer Bundle",
      description = "Simulator guild transfer bundle.",
      tooltip = "",
      texture = "Interface\\Icons\\INV_Misc_Note_02",
      productDecorator = __WOW_BATTLEPAY_DECORATOR_VAS_SERVICE,
      vasServiceType = __WOW_VAS_SERVICE_GUILD_TRANSFER,
      cardType = __WOW_BATTLEPAY_CARD_MEDIUM_WITH_BUY,
      flags = 0,
      eligibility = __WOW_PURCHASE_ELIGIBILITY_OK,
      buyableHere = true,
      currentDollars = 35,
      currentCents = 0,
      normalDollars = 35,
      normalCents = 0,
      instructions = "",
      canChangeAccount = true,
      canChangeBNetAccount = true,
      canChangeRealm = true,
      deliverables = {},
      cards = {},
    },
  },
}

local function __wow_store_realm_name(address)
  if address == 101 then
    return "Azeroth"
  elseif address == 102 or address == 202 then
    return "Kalimdor"
  end
  return tostring(address or "")
end

local function __wow_store_product(productID)
  return __wow_store_products[tonumber(productID) or -1]
end

if rawget(C_StoreSecure, "_state") == nil then
  C_StoreSecure._state = __wow_store_secure_state
end
if not modeledStoreCatalog then
function C_StoreSecure.HasPurchaseInProgress()
  return __wow_store_secure_state.purchase_in_progress
end
end
if not modeledStoreVas then
function C_StoreSecure.GetFailureInfo()
  return __wow_store_secure_state.failure_code, __wow_store_secure_state.failure_reason
end
function C_StoreSecure.AckFailure()
  __wow_store_secure_state.failure_code = nil
  __wow_store_secure_state.failure_reason = nil
end
function C_StoreSecure.ClearPreGeneratedExternalTransactionID()
  __wow_store_secure_state.pre_generated_external_transaction_id = false
end
function C_StoreSecure.OpenNydusLink(productID)
  local normalized = tonumber(productID) or 0
  if normalized == 1003 then
    normalized = 2003
  end
  local product = __wow_store_product(normalized)
  if product then
    __wow_store_secure_state.confirmation_product_id = normalized
    __wow_store_secure_state.confirmation_wallet_name = "Blizzard Balance"
    __wow_store_secure_state.confirmation_current_dollars = product.sharedData.currentDollars
    __wow_store_secure_state.confirmation_current_cents = product.sharedData.currentCents
  end
end
function C_StoreSecure.GetConfirmationInfo()
  return __wow_store_secure_state.confirmation_product_id, __wow_store_secure_state.confirmation_wallet_name, nil, nil, __wow_store_secure_state.confirmation_current_dollars, __wow_store_secure_state.confirmation_current_cents
end
function C_StoreSecure.GetVASCompletionInfo()
  return __wow_store_secure_state.completion_product_id, __wow_store_secure_state.completion_guid, __wow_store_secure_state.completion_realm_name, __wow_store_secure_state.completion_should_handle
end
function C_StoreSecure.PurchaseVASProduct(productID, guid, _name, _oldGuildName, _newGuildMasterGuid, realmValue, _wowAccountGuid, _bnetAccountGuid, _transferFactionChangeBundle, _isGuildFollow)
  if __wow_store_secure_state.completion_product_id and __wow_store_secure_state.pre_generated_external_transaction_id then
    __wow_store_secure_state.failure_code = Enum.StoreError.Other
    __wow_store_secure_state.failure_reason = "DuplicateVASPurchase"
    return false
  end

  local product = __wow_store_product(productID)
  if not product then
    __wow_store_secure_state.failure_code = Enum.StoreError.Other
    __wow_store_secure_state.failure_reason = "UnknownVASProduct"
    return false
  end

  __wow_store_secure_state.confirmation_product_id = productID
  __wow_store_secure_state.confirmation_wallet_name = "Blizzard Balance"
  __wow_store_secure_state.confirmation_current_dollars = product.sharedData.currentDollars
  __wow_store_secure_state.confirmation_current_cents = product.sharedData.currentCents
  __wow_store_secure_state.completion_product_id = productID
  __wow_store_secure_state.completion_guid = guid
  __wow_store_secure_state.completion_realm_name = __wow_store_realm_name(realmValue)
  __wow_store_secure_state.completion_should_handle = C_StoreGlue.GetDisconnectOnLogout()
  __wow_store_secure_state.purchase_in_progress = true
  __wow_store_secure_state.pre_generated_external_transaction_id = true
  __wow_store_secure_state.failure_code = nil
  __wow_store_secure_state.failure_reason = nil
  return true
end
if rawget(C_StoreSecure, "PurchaseProduct") == nil then
  function C_StoreSecure.PurchaseProduct(productID)
    return C_StoreSecure.PurchaseVASProduct(productID, 0, nil, nil, nil, 101, nil, nil, false, false)
  end
end
if rawget(C_StoreSecure, "PurchaseProductConfirm") == nil then
  function C_StoreSecure.PurchaseProductConfirm(confirm, _dollars, _cents)
    if confirm and __wow_store_secure_state.completion_product_id then
      __wow_store_secure_state.purchase_in_progress = false
      A_Admin.FireEvent("STORE_VAS_PURCHASE_COMPLETE")
    end
    return true
  end
end
end

if not retirePveFrameBridge and rawget(_G, "PVEFrame_ToggleFrame") == nil then
  function PVEFrame_ToggleFrame(...)
    local loadAddOn = C_AddOns and C_AddOns.LoadAddOn
    if type(loadAddOn) == "function" then
      pcall(loadAddOn, "Blizzard_GroupFinder")
    end

    local loaded = rawget(_G, "PVEFrame_ToggleFrame")
    if type(loaded) == "function" and loaded ~= PVEFrame_ToggleFrame then
      return loaded(...)
    end
  end
end

AUTOCOMPLETE_LIST = AUTOCOMPLETE_LIST or {}
AUTOCOMPLETE_LIST.ADDFRIEND = AUTOCOMPLETE_LIST.ADDFRIEND or {}
if not retireGlueOwnerDefaults and type(setprinthandler) ~= "function" then
  function setprinthandler() end
end

local __global_mt = getmetatable(_G) or {}
local __prev_index = __global_mt.__index
local __prev_newindex = __global_mt.__newindex
local function __wow_preserve_nil_global(key)
  if type(key) ~= "string" then
    return false
  end
  return key:match("^SLASH_[A-Z0-9_]+%d+$") ~= nil
      or key:match("^EMOTE%d+_CMD%d+$") ~= nil
      or key:match("^EMOTE%d+_TOKEN$") ~= nil
end
-- The client has these values before any addon runs: creating one on first
-- read must not give it the reader's taint.
local function __wow_publish_default_global(t, key)
  local value = nil
  if type(key) == "string" and key:match("^ERR_") then
    value = key
  end
  if value ~= nil then
    callWithoutTaint(rawset, t, key, value)
  end
  return value
end
__global_mt.__index = function(t, key)
  local value = nil
  if __prev_index ~= nil then
    if type(__prev_index) == "function" then
      value = __prev_index(t, key)
    else
      value = __prev_index[key]
    end
  end
  if value ~= nil then
    return value
  end
  local absentNamespaces = rawget(t, "__wow_absent_namespaces")
  if type(absentNamespaces) == "table" and rawget(absentNamespaces, key) then
    return nil
  end
  if __wow_preserve_nil_global(key) then
    return nil
  end

  value = __wow_publish_default_global(t, key)
  if value ~= nil then
    return value
  end
  local isNamespace = type(key) == "string" and key:sub(1, 2) == "C_"
  if isNamespace or debug.isglobalindex() then
    __wow_log_nil_symbol_access("_G", key)
  end
  return nil
end
local __wow_record_public_global_publication = rawget(_G, "__wow_record_public_global_publication")
rawset(_G, "__wow_record_public_global_publication", nil)

local function __wow_record_public_global_assignment(t, key, value)
  if t ~= _G or type(key) ~= "string" or value == nil or key:sub(1, 2) == "C_" then
    return
  end
  if type(__wow_record_public_global_publication) == "function" then
    __wow_record_public_global_publication(key)
  end
end

__global_mt.__newindex = function(t, key, value)
  local taint = debug and debug.getstacktaint and debug.getstacktaint()
  if __prev_newindex ~= nil then
    if type(__prev_newindex) == "function" then
      __prev_newindex(t, key, value)
    else
      __prev_newindex[key] = value
      if taint and type(__sim_mark_slot_taint) == "function" then
        __sim_mark_slot_taint(__prev_newindex, key, taint)
      end
    end
  else
    rawset(t, key, value)
    if taint and type(__sim_mark_slot_taint) == "function" then
      __sim_mark_slot_taint(t, key, taint)
    end
  end
  __wow_record_public_global_assignment(t, key, value)
end
setmetatable(_G, __global_mt)
__wow_seed_namespace_names()
