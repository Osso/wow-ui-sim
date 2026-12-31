local function __wow_noop()
end

local function __wow_merge_namespace(existing, defaults)
  local namespace = existing
  if type(namespace) ~= "table" then
    namespace = {}
  end
  for key, value in pairs(defaults or {}) do
    if rawget(namespace, key) == nil then
      namespace[key] = value
    end
  end
  return namespace
end

local __wow_housing_entry_type = Enum.HousingCatalogEntryType and Enum.HousingCatalogEntryType.Decor or 0
local __wow_housing_all_category_id = Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID

local __wow_housing_seeded_entries = {
  [1001] = {
    recordID = 1001,
    entryType = __wow_housing_entry_type,
    itemID = 1001,
    name = "Sunspire Chair",
    asset = nil,
    iconTexture = nil,
    iconAtlas = nil,
    uiModelSceneID = nil,
    categoryIDs = { __wow_housing_all_category_id, 101 },
    subcategoryIDs = { 1001 },
    dataTagsByID = {},
    size = Enum.HousingCatalogEntrySize and Enum.HousingCatalogEntrySize.Small or 2,
    placementCost = 1,
    totalNumStored = 1,
    remainingRedeemable = 0,
    totalNumPlaced = 1,
    destroyableInstanceCount = 1,
    isUniqueTrophy = false,
    isAllowedOutdoors = true,
    isAllowedIndoors = true,
    canCustomize = true,
    isPrefab = false,
    quality = 2,
    firstAcquisitionBonus = 0,
    sourceText = "",
  },
  [1002] = {
    recordID = 1002,
    entryType = __wow_housing_entry_type,
    itemID = 1002,
    name = "Azure Reading Lamp",
    asset = nil,
    iconTexture = nil,
    iconAtlas = nil,
    uiModelSceneID = nil,
    categoryIDs = { __wow_housing_all_category_id, 101 },
    subcategoryIDs = { 1002 },
    dataTagsByID = {},
    size = Enum.HousingCatalogEntrySize and Enum.HousingCatalogEntrySize.Small or 2,
    placementCost = 1,
    totalNumStored = 1,
    remainingRedeemable = 0,
    totalNumPlaced = 1,
    destroyableInstanceCount = 1,
    isUniqueTrophy = false,
    isAllowedOutdoors = true,
    isAllowedIndoors = true,
    canCustomize = true,
    isPrefab = false,
    quality = 2,
    firstAcquisitionBonus = 0,
    sourceText = "",
  },
}

local __wow_housing_seeded_variants = {
  [1001] = {
    [1] = { variantID = 1, productID = 91001, name = "Sunspire Chair", numStored = 1 },
    [2] = { variantID = 2, productID = 91002, name = "Azure Upholstery", numStored = 0 },
  },
  [1002] = {
    [1] = { variantID = 1, productID = 91003, name = "Azure Reading Lamp", numStored = 1 },
  },
}

local __wow_housing_seeded_featured_small_products = {
  {
    entryID = 1001,
    entryVariantID = { recordID = 1001, entryType = __wow_housing_entry_type, variantIdentifier = 1 },
    productID = 91001,
    price = 100,
    originalPrice = nil,
    canPreview = true,
  },
  {
    entryID = 1002,
    entryVariantID = { recordID = 1002, entryType = __wow_housing_entry_type, variantIdentifier = 1 },
    productID = 91003,
    price = 125,
    originalPrice = nil,
    canPreview = true,
  },
}


local __wow_housing_seeded_market_state = {
  [1001] = { price = 100, productID = 91001, bundleIDs = { 5001 }, isInCart = false, cartCount = 0, wasViewedInStore = false },
  [1002] = { price = 125, productID = 91003, bundleIDs = { 5001 }, isInCart = false, cartCount = 0, wasViewedInStore = false },
}

local CatalogShopConstants = rawget(_G, "CatalogShopConstants") or {
  ProductType = {
    Bundle = 1,
    Decor = 2,
  },
  CategoryLinks = {
    Featured = "featured",
    Housing = "housing",
  },
}
_G.CatalogShopConstants = CatalogShopConstants

local __wow_housing_seeded_product_infos = {
  [2003] = {
    catalogShopProductID = 2003,
    name = "Apprentice Rider Bundle",
    type = "Bundle",
    description = "A seeded store product used for simulator storefront coverage.",
    iconTexture = "Interface\\Icons\\Ability_Mount_RidingHorse",
    isFullyOwned = false,
    isPurchasePending = false,
    refundable = false,
    price = "10",
    originalPrice = "10",
    discountPercentage = 0,
    itemID = 0,
    mountID = 0,
    mountTypeName = "",
    speciesID = 0,
    transmogSetID = 0,
    itemModifiedAppearanceID = 0,
    subItems = {},
    subItemsLoaded = true,
    backgroundTexture = "shop-bg-map-blue",
    foregroundTexture = nil,
    smallCardBGTexture = nil,
    smallCardFGTexture = nil,
    wideCardBGTexture = nil,
    wideCardFGTexture = nil,
    previewIconTexture = nil,
    optionalWideCardBackgroundTexture = nil,
    isBundle = true,
    bundleChildrenSize = 2,
    licenseTermType = 0,
    licenseTermDuration = 0,
    virtualCurrencies = {},
    isHidden = false,
    hasPendingOrders = false,
    numBundleDetailCards = 2,
    isDynamicallyDiscounted = false,
    shouldShowOriginalPrice = false,
    wideCardBGOverrideProductURL = nil,
    previewBGOverrideProductURL = nil,
    previewSmallBGOverrideProductURL = nil,
    decorQuantity = nil,
    isVCProduct = false,
    containsHousingItem = true,
    creatureDisplayInfoIDs = {},
    spellVisualIDs = {},
    itemModifiedAppearanceIDs = {},
    mainHandItemModifiedAppearanceID = nil,
    offHandItemModifiedAppearanceID = nil,
    decorFileDataID = nil,
    houseTextureAtlas = nil,
    productType = 1,
    productIDList = { 20031, 20032 },
  },
  [20031] = {
    catalogShopProductID = 20031,
    name = "Apprentice Rider Saddle",
    type = "Decor",
    description = "Bundle child decor.",
    iconTexture = "Interface\\Icons\\INV_Misc_QuestionMark",
    isFullyOwned = false,
    isPurchasePending = false,
    refundable = false,
    price = "5",
    originalPrice = "5",
    discountPercentage = 0,
    itemID = 0,
    mountID = 0,
    mountTypeName = "",
    speciesID = 0,
    transmogSetID = 0,
    itemModifiedAppearanceID = 0,
    subItems = {},
    subItemsLoaded = true,
    backgroundTexture = "shop-bg-map-blue",
    foregroundTexture = nil,
    smallCardBGTexture = nil,
    smallCardFGTexture = nil,
    wideCardBGTexture = nil,
    wideCardFGTexture = nil,
    previewIconTexture = nil,
    optionalWideCardBackgroundTexture = nil,
    isBundle = false,
    bundleChildrenSize = 0,
    licenseTermType = 0,
    licenseTermDuration = 0,
    virtualCurrencies = {},
    isHidden = false,
    hasPendingOrders = false,
    numBundleDetailCards = 0,
    isDynamicallyDiscounted = false,
    shouldShowOriginalPrice = false,
    wideCardBGOverrideProductURL = nil,
    previewBGOverrideProductURL = nil,
    previewSmallBGOverrideProductURL = nil,
    decorQuantity = nil,
    isVCProduct = false,
    containsHousingItem = true,
    creatureDisplayInfoIDs = {},
    spellVisualIDs = {},
    itemModifiedAppearanceIDs = {},
    mainHandItemModifiedAppearanceID = nil,
    offHandItemModifiedAppearanceID = nil,
    decorFileDataID = 91001,
    houseTextureAtlas = nil,
    productType = 2,
  },
  [20032] = {
    catalogShopProductID = 20032,
    name = "Apprentice Rider Bridle",
    type = "Decor",
    description = "Bundle child decor.",
    iconTexture = "Interface\\Icons\\INV_Misc_QuestionMark",
    isFullyOwned = false,
    isPurchasePending = false,
    refundable = false,
    price = "5",
    originalPrice = "5",
    discountPercentage = 0,
    itemID = 0,
    mountID = 0,
    mountTypeName = "",
    speciesID = 0,
    transmogSetID = 0,
    itemModifiedAppearanceID = 0,
    subItems = {},
    subItemsLoaded = true,
    backgroundTexture = "shop-bg-map-blue",
    foregroundTexture = nil,
    smallCardBGTexture = nil,
    smallCardFGTexture = nil,
    wideCardBGTexture = nil,
    wideCardFGTexture = nil,
    previewIconTexture = nil,
    optionalWideCardBackgroundTexture = nil,
    isBundle = false,
    bundleChildrenSize = 0,
    licenseTermType = 0,
    licenseTermDuration = 0,
    virtualCurrencies = {},
    isHidden = false,
    hasPendingOrders = false,
    numBundleDetailCards = 0,
    isDynamicallyDiscounted = false,
    shouldShowOriginalPrice = false,
    wideCardBGOverrideProductURL = nil,
    previewBGOverrideProductURL = nil,
    previewSmallBGOverrideProductURL = nil,
    decorQuantity = nil,
    isVCProduct = false,
    containsHousingItem = true,
    creatureDisplayInfoIDs = {},
    spellVisualIDs = {},
    itemModifiedAppearanceIDs = {},
    mainHandItemModifiedAppearanceID = nil,
    offHandItemModifiedAppearanceID = nil,
    decorFileDataID = 91002,
    houseTextureAtlas = nil,
    productType = 2,
  },
}


local __wow_housing_theme_set_names = {
  [1] = "Sunspire",
}

local function __wow_catalog_shop_emit_seeded_refresh(session_id)
  local frame = rawget(_G, "CatalogShopFrame")
  if type(frame) ~= "table" then
    return
  end

  frame.shoppingSessionUUIDStr = session_id

  local on_event = frame.OnEvent_CatalogShop
  if type(on_event) ~= "function" and type(frame.GetScript) == "function" then
    on_event = frame:GetScript("OnEvent")
  end

  if type(on_event) ~= "function" then
    return
  end

  on_event(frame, "CATALOG_SHOP_DATA_REFRESH", session_id)
  on_event(frame, "CATALOG_SHOP_FETCH_SUCCESS", session_id)

  local category_ids = C_CatalogShop and C_CatalogShop.GetAvailableCategoryIDs and C_CatalogShop.GetAvailableCategoryIDs() or nil
  local initial_category_id = type(category_ids) == "table" and category_ids[1] or nil
  if initial_category_id ~= nil and type(frame.OnCategorySelected) == "function" then
    frame:OnCategorySelected(initial_category_id)
  end
end

local __wow_housing_customize_mode_selected_decor = {
  decorGUID = "Decor-Selection-1001",
  decorID = 1001,
  name = "Sunspire Chair",
  isLocked = false,
  canBeCustomized = true,
  canBeRemoved = true,
  isAllowedOutdoors = true,
  isAllowedIndoors = true,
  isRefundable = false,
  dyeSlots = {},
  dataTagsByID = {},
  size = Enum.HousingCatalogEntrySize and Enum.HousingCatalogEntrySize.Small or 2,
}

local __wow_housing_decor_info_by_guid
local __wow_housing_decor_state
local __wow_housing_preview = false
if legacy then
  __wow_housing_decor_info_by_guid = {
    ["Decor-Selection-1001"] = {
      decorGUID = "Decor-Selection-1001",
      decorID = 1001,
      name = "Sunspire Chair",
      isLocked = false,
      canBeCustomized = true,
      canBeRemoved = true,
      isAllowedOutdoors = true,
      isAllowedIndoors = true,
      isRefundable = false,
      dyeSlots = {},
      dataTagsByID = {},
      size = Enum.HousingCatalogEntrySize and Enum.HousingCatalogEntrySize.Small or 2,
    },
    ["Decor-Selection-2001"] = {
      decorGUID = "Decor-Selection-2001",
      decorID = 2001,
      name = "Azure Reading Lamp",
      isLocked = false,
      canBeCustomized = true,
      canBeRemoved = true,
      isAllowedOutdoors = true,
      isAllowedIndoors = true,
      isRefundable = false,
      dyeSlots = {},
      dataTagsByID = {},
      size = Enum.HousingCatalogEntrySize and Enum.HousingCatalogEntrySize.Small or 2,
    },
  }
  
  __wow_housing_decor_state = {
    selectedDecorGUID = "Decor-Selection-2001",
    hoveredDecorGUID = nil,
    placedDecor = {
      __wow_housing_decor_info_by_guid["Decor-Selection-1001"],
      __wow_housing_decor_info_by_guid["Decor-Selection-2001"],
    },
  }
end

local __wow_housing_neighborhood_state = {
  houseInfo = {
    plotID = 27,
    houseName = "Sunspire Retreat",
    ownerName = "Simhero",
    plotCost = 0,
    neighborhoodName = "Dawnmeadow",
    moveOutTime = nil,
    plotReserved = false,
    neighborhoodGUID = "Neighborhood-Dawnmeadow",
    houseGUID = "House-Sunspire-Retreat",
  },
  neighborhoodInfo = {
    neighborhoodType = "Public",
    neighborhoodOwnerType = Enum.NeighborhoodOwnerType and Enum.NeighborhoodOwnerType.None or 0,
    neighborhoodName = "Dawnmeadow",
    neighborhoodGUID = "Neighborhood-Dawnmeadow",
    ownerGUID = "Player-Simhero",
    suggestionReason = nil,
    ownerName = "Simhero",
    locationName = "Dawnmeadow",
  },
}

local __wow_housing_exterior_state = {
  selectedExteriorType = 1,
  selectedExteriorTypeName = "Sunspire Cottage",
  selectedSize = Enum.HousingFixtureSize and Enum.HousingFixtureSize.Medium or 3,
  selectedFixturePoint = {
    fixtureID = 1,
    pointID = 1,
    name = "Front Door",
  },
  baseFixtureInfo = {
    selectedStyleFixtureID = 101,
    selectedVariantFixtureID = 201,
    styleOptions = {
      { fixtureID = 101, name = "Sunspire Base", colorID = 1 },
      { fixtureID = 102, name = "Moonspire Base", colorID = 2 },
    },
    currentStyleVariantOptions = {
      { fixtureID = 201, name = "Sunspire Base", colorID = 1 },
      { fixtureID = 202, name = "Moonspire Base", colorID = 2 },
    },
  },
  roofFixtureInfo = {
    selectedStyleFixtureID = 301,
    selectedVariantFixtureID = 401,
    styleOptions = {
      { fixtureID = 301, name = "Sunspire Roof", colorID = 1 },
      { fixtureID = 302, name = "Moonspire Roof", colorID = 2 },
    },
    currentStyleVariantOptions = {
      { fixtureID = 401, name = "Sunspire Roof", colorID = 1 },
      { fixtureID = 402, name = "Moonspire Roof", colorID = 2 },
    },
  },
}

local function __wow_housing_clone_table(source)
  local copy = {}
  for key, value in pairs(source or {}) do
    copy[key] = value
  end
  return copy
end

-- canAttachPet comes from HousingState via the 12.1 Rust query; rawget skips
-- the namespace's missing-method stub on profiles without it.
local function __wow_housing_decor_instance_info(info)
  if not info then
    return nil
  end
  local copy = __wow_housing_clone_table(info)
  local canAttachPet = rawget(C_HousingDecor, "GetDecorCanAttachPet")
  if canAttachPet then
    copy.canAttachPet = canAttachPet(copy.decorID)
  end
  return copy
end

local function __wow_housing_copy_core_fixture_info(info)
  if not info then
    return nil
  end
  local copy = __wow_housing_clone_table(info)
  copy.styleOptions = __wow_housing_clone_table(info.styleOptions)
  copy.currentStyleVariantOptions = __wow_housing_clone_table(info.currentStyleVariantOptions)
  return copy
end

local function __wow_housing_variant_id(entry_id, variant_id)
  return {
    recordID = entry_id,
    entryType = __wow_housing_entry_type,
    variantIdentifier = variant_id,
  }
end

local function __wow_housing_copy_featured_small_products()
  local infos = {}
  for index, item in ipairs(__wow_housing_seeded_featured_small_products) do
    local copy = __wow_housing_clone_table(item)
    copy.entryVariantID = __wow_housing_variant_id(item.entryID, 1)
    copy.entryID = item.entryID
    infos[index] = copy
  end
  return infos
end


local function __wow_housing_copy_market_info(decor_id)
  local market = __wow_housing_seeded_market_state[decor_id]
  if not market then
    return nil
  end
  local info = __wow_housing_clone_table(market)
  info.bundleIDs = __wow_housing_clone_table(market.bundleIDs)
  info.isInCart = market.cartCount > 0
  info.cartCount = market.cartCount
  info.wasViewedInStore = market.wasViewedInStore
  return info
end

C_CatalogShop = __wow_merge_namespace(C_CatalogShop, {
  -- PTR/Retail register the R38 server-backed query before this workaround.
  IsShop2Enabled = (C_CatalogShop and rawget(C_CatalogShop, "IsShop2Enabled"))
    or function() return false end,
  HasNewProducts = legacy and function() return false end or nil,
  GetAvailableCategoryIDs = function() return { __wow_housing_all_category_id, 101 } end,
  GetProductIDsForCategory = function(categoryID)
    if categoryID == __wow_housing_all_category_id then
      return { 2003, 20031, 20032 }
    elseif categoryID == 101 then
      return { 2003 }
    elseif categoryID == 102 then
      return { 20031, 20032 }
    end
    return {}
  end,
  GetProductIDsForCategorySection = function(categoryID, sectionID)
    if sectionID ~= 1 then
      return {}
    end
    return C_CatalogShop.GetProductIDsForCategory(categoryID)
  end,
  GetCategoryInfo = function(categoryID)
    if categoryID == __wow_housing_all_category_id then
      return { ID = categoryID, displayName = "All", iconTexture = "Interface\\Icons\\INV_Misc_QuestionMark", linkTag = "all", isDisabled = false, showPersistentRefundButton = false }
    elseif categoryID == 101 then
      return { ID = categoryID, displayName = "Featured", iconTexture = "Interface\\Icons\\INV_Misc_QuestionMark", linkTag = "featured", isDisabled = false, showPersistentRefundButton = false }
    elseif categoryID == 102 then
      return { ID = categoryID, displayName = "Decor", iconTexture = "Interface\\Icons\\INV_Misc_QuestionMark", linkTag = "housing", isDisabled = false, showPersistentRefundButton = false }
    end
    return nil
  end,
  GetProductSortOrder = legacy and function(_categoryID, _sectionID, productID)
    local product = __wow_housing_seeded_product_infos[productID]
    if product then
      return product.sortOrder or productID
    end
    return productID
  end or nil,
  GetFailureInfo = legacy and function() return nil, nil end or nil,
  RefreshVirtualCurrencyBalance = __wow_noop,
  GetVirtualCurrencyBalance = legacy and function() return 0 end or nil,
  OpenCatalogShopInteractionFromShop = legacy and function()
    local session_id = "seeded-catalog-shop-session"
    __wow_catalog_shop_emit_seeded_refresh(session_id)
    return session_id
  end or nil,
  OpenCatalogShopInteractionFromHouse = legacy and function()
    local session_id = "seeded-catalog-house-session"
    __wow_catalog_shop_emit_seeded_refresh(session_id)
    return session_id
  end or nil,
  CloseCatalogShopInteraction = __wow_noop,
  GetFirstCategoryByProductID = legacy and function(productID)
    if productID == 2003 or productID == 20031 or productID == 20032 then
      return C_CatalogShop.GetCategoryInfo(101)
    end
    return nil
  end or nil,
  ShouldShowHousingWarning = legacy and function() return false end or nil,
  GetRefundableDecors = legacy and function()
    return {}, 0
  end or nil,
  GetSpellVisualInfoForMount = legacy and function() return nil end or nil,
  PurchaseProduct = __wow_noop,
  ConfirmHousingPurchase = __wow_noop,
  ProductDisplayedTelemetry = __wow_noop,
  OnLegalDisclaimerClicked = __wow_noop,
  FindBestCurrencyProductForNeededAmount = legacy and function() return nil end or nil,
  IsProductIncludedInAnyBundle = legacy and function(productID)
    return productID == 20031 or productID == 20032
  end or nil,
  GetProductAvailabilityTimeRemainingSecs = legacy and function() return 1 end or nil,
  OnLegalPersonalizedOptOutClicked = __wow_noop,
  ProductSelectedTelemetry = __wow_noop,
})

-- Housing service flag stays in Rust, but the seeded housing/catalog UI
-- namespaces need enough state for the full Blizzard UI to load.
-- C_Housing.IsHousingServiceEnabled is registered from Rust
-- (src/lua_api/globals/housing.rs), backed by SimState::housing_service_enabled.
-- Admin: A_Admin.SetHousingServiceEnabled(b?).
-- Merge stub-namespace fallback so other unimplemented C_Housing members
-- resolve to the no-op metamethod.
C_Housing = __wow_merge_namespace(C_Housing, {})
C_HousingBasicMode = __wow_merge_namespace(C_HousingBasicMode, {
  IsDecorSelected = legacy and function() return C_HousingDecor.IsDecorSelected() end or nil,
  GetSelectedDecorInfo = legacy and function() return C_HousingDecor.GetSelectedDecorInfo() end or nil,
  CommitDecorMovement = __wow_noop,
  CommitHouseExteriorPosition = __wow_noop,
  -- Finish remains unmodeled: pending requests do not commit placed instances.
  FinishPlacingNewDecor = __wow_noop,
  StartPlacingPreviewDecor = legacy and __wow_noop or nil,
})
C_HousingExpertMode = __wow_merge_namespace(C_HousingExpertMode, {
  IsDecorSelected = legacy and function() return C_HousingDecor.IsDecorSelected() end or nil,
  IsHouseExteriorSelected = legacy and function() return false end or nil,
  GetSelectedDecorInfo = legacy and function() return C_HousingDecor.GetSelectedDecorInfo() end or nil,
  CancelActiveEditing = __wow_noop,
  GetPrecisionSubmode = function() return 0 end,
  SetPrecisionSubmode = __wow_noop,
  GetPrecisionSubmodeRestriction = function() return 0 end,
  ResetPrecisionChanges = __wow_noop,
})
C_HousingLayout = __wow_merge_namespace(C_HousingLayout, {
  GetSpentPlacementBudget = function() return 0 end,
  GetRoomPlacementBudget = function() return 10 end,
  HasRoomPlacementBudget = function() return false end,
  HasAnySelections = function() return false end,
  GetSelectedFloorplan = function() return nil end,
  SelectFloorplan = __wow_noop,
  DeselectFloorplan = __wow_noop,
  GetNumFloors = function() return 1 end,
  AnyRoomsOnFloor = function() return false end,
  IsDraggingRoom = function() return false end,
  StartDrag = legacy and __wow_noop or nil,
  StopDrag = legacy and __wow_noop or nil,
  StopDraggingRoom = __wow_noop,
  CancelActiveLayoutEditing = __wow_noop,
  IsBaseRoom = legacy and function() return false end or nil,
  GetSelectedDoor = function() return nil end,
  HasValidConnection = function() return false end,
  RemoveRoom = legacy and __wow_noop or nil,
  RotateRoom = legacy and __wow_noop or nil,
})
C_HousingDecor = __wow_merge_namespace(C_HousingDecor, {
  CancelActiveEditing = __wow_noop,
  CommitDecorMovement = __wow_noop,
  GetHoveredDecorDebugInfo = function() return C_HousingDecor.GetHoveredDecorInfo() end,
  GetPreviewDyesOnSelectedDecor = function() return {} end,
  GetRecentlyUsedDyes = function() return {} end,
  RemoveSelectedDecor = __wow_noop,
})
if legacy then
  C_HousingDecor = __wow_merge_namespace(C_HousingDecor, {
    EnterPreviewState = function() __wow_housing_preview = true end,
    ExitPreviewState = function() __wow_housing_preview = false end,
    GetNumPreviewDecor = function() return __wow_housing_preview and 1 or 0 end,
    IsPreviewState = function() return __wow_housing_preview end,
    RemovePlacedDecorEntry = __wow_noop,
  })
  C_HousingDecor = __wow_merge_namespace(C_HousingDecor, {
    GetAllPlacedDecor = function()
      local placed = {}
      for _, info in ipairs(__wow_housing_decor_state.placedDecor) do
        placed[#placed + 1] = __wow_housing_clone_table(info)
      end
      return placed
    end,
    GetDecorInstanceInfoForGUID = function(decorGUID)
      return __wow_housing_decor_instance_info(__wow_housing_decor_info_by_guid[decorGUID])
    end,
    GetNumDecorPlaced = function() return #__wow_housing_decor_state.placedDecor end,
    GetSelectedDecorInfo = function()
      local decorGUID = __wow_housing_decor_state.selectedDecorGUID
      return __wow_housing_decor_instance_info(decorGUID and __wow_housing_decor_info_by_guid[decorGUID])
    end,
    IsDecorSelected = function() return __wow_housing_decor_state.selectedDecorGUID ~= nil end,
    SetPlacedDecorEntrySelected = function(decorGUID, selected)
      __wow_housing_decor_state.selectedDecorGUID = selected and decorGUID or nil
    end,
    GetHoveredDecorInfo = function()
      local decorGUID = __wow_housing_decor_state.hoveredDecorGUID
      return __wow_housing_decor_instance_info(decorGUID and __wow_housing_decor_info_by_guid[decorGUID])
    end,
    IsHoveringDecor = function() return __wow_housing_decor_state.hoveredDecorGUID ~= nil end,
    SetPlacedDecorEntryHovered = function(decorGUID, hovered)
      __wow_housing_decor_state.hoveredDecorGUID = hovered and decorGUID or nil
    end,
    GetDecorIcon = function() return 0 end,
  })
  C_HousingDecor = __wow_merge_namespace(C_HousingDecor, {
    GetMaxPlacementBudget = function() return 100 end,
    GetSpentPlacementBudget = function() return 20 end,
    HasMaxPlacementBudget = function() return false end,
    IsHouseExteriorHovered = function() return false end,
  })
end
C_HousingCustomizeMode = __wow_merge_namespace(C_HousingCustomizeMode, {
  CancelActiveEditing = __wow_noop,
  GetRecentlyUsedThemeSets = function() return { 1 } end,
  GetRecentlyUsedWallpapers = function() return { 1 } end,
  GetSelectedDecorInfo = legacy and function()
    return __wow_housing_decor_instance_info(__wow_housing_customize_mode_selected_decor)
  end or nil,
  IsDecorSelected = legacy and function() return true end or nil,
  ApplyWallpaperToAllWalls = legacy and __wow_noop or nil,
  ApplyThemeToRoom = legacy and __wow_noop or nil,
  CommitDyesForSelectedDecor = legacy and function() return true end or nil,
  GetNumDyesToSpendOnSelectedDecor = function() return 0 end,

  SetGridSnapEnabled = __wow_noop,
  SetGridVisible = __wow_noop,
  SetRoomComponentDoorType = legacy and __wow_noop or nil,
  SetFreePlaceEnabled = __wow_noop,
})
if legacy then
  C_HousingBasicMode = __wow_merge_namespace(C_HousingBasicMode, {
    IsHouseExteriorSelected = function() return false end,
  })
  C_HousingDecor = __wow_merge_namespace(C_HousingDecor, {
    IsModeDisabledForPreviewState = function() return false end,
  })
  C_HousingCustomizeMode = __wow_merge_namespace(C_HousingCustomizeMode, {
    ApplyThemeToSelectedRoomComponent = __wow_noop,
    SetRoomComponentCeilingType = __wow_noop,
    ApplyWallpaperToSelectedRoomComponent = __wow_noop,
    ClearTargetRoomComponent = __wow_noop,
    GetHoveredRoomComponentInfo = function() return nil end,
    GetSelectedRoomComponentInfo = function() return nil end,
    IsHoveringRoomComponent = function() return false end,
    IsRoomComponentSelected = function() return false end,
    GetNumDyesToRemoveOnSelectedDecor = function() return 0 end,
    GetPreviewDyesOnSelectedDecor = function() return {} end,
    GetRecentlyUsedDyes = function() return {} end,
  })
  C_HousingCustomizeMode = __wow_merge_namespace(C_HousingCustomizeMode, {
    GetThemeSetInfo = function(themeSetID)
      return __wow_housing_theme_set_names[themeSetID]
    end,
    GetWallpapersForRoomComponentType = function(_type)
      return { { roomComponentTextureRecID = 1, name = "Sunspire Plaster" } }
    end,
    RoomComponentSupportsVariant = function() return false end,
  })
end
C_HousingNeighborhood = __wow_merge_namespace(C_HousingNeighborhood, {
  CancelInviteToNeighborhood = legacy and __wow_noop or nil,
  DemoteToResident = legacy and __wow_noop or nil,
  GetCurrentNeighborhoodTextureSuffix = function() return "dawnmeadow" end,
  GetNeighborhoodName = legacy and function() return "Dawnmeadow" end or nil,
  InvitePlayerToNeighborhood = legacy and __wow_noop or nil,
  IsPlayerInOtherPlayersPlot = function() return false end,
  OnBulletinBoardClosed = legacy and __wow_noop or nil,
  PromoteToManager = legacy and __wow_noop or nil,
  RequestNeighborhoodInfo = __wow_noop,
  RequestNeighborhoodRoster = __wow_noop,
  RequestPendingNeighborhoodInvites = legacy and __wow_noop or nil,
  SetDesiredNeighborhoodType = __wow_noop,
  TransferNeighborhoodOwnership = legacy and __wow_noop or nil,
  TryEvictPlayer = legacy and __wow_noop or nil,
  TryMoveHouse = legacy and __wow_noop or nil,
  TryPurchasePlot = legacy and __wow_noop or nil,
})
if legacy then
  C_HousingNeighborhood = __wow_merge_namespace(C_HousingNeighborhood, {
  CanReturnAfterVisitingHouse = function() return false end,
  GetCornerstoneHouseInfo = function()
    return __wow_housing_neighborhood_state.houseInfo and __wow_housing_clone_table(__wow_housing_neighborhood_state.houseInfo) or nil
  end,
  GetCornerstoneNeighborhoodInfo = function()
    return __wow_housing_neighborhood_state.neighborhoodInfo and __wow_housing_clone_table(__wow_housing_neighborhood_state.neighborhoodInfo) or nil
  end,
  GetCornerstonePurchaseMode = function() return 0 end,
  GetDiscountedMovePrice = function() return 0 end,
  GetMoveCooldownTime = function() return 0 end,
  GetNeighborhoodMapData = function() return {} end,
  GetNeighborhoodPlotName = function(plotID) return string.format("Plot %s", tostring(plotID)) end,
  GetPreviousHouseIdentifier = function() return "Sunspire Retreat" end,
  HasPermissionToPurchase = function() return false end,
  IsNeighborhoodOwner = function() return true end,
  IsPlotAvailableForPurchase = function() return false end,
  IsPlotOwnedByPlayer = function() return true end,
  OnCornerstoneClosed = function()
    __wow_housing_neighborhood_state.houseInfo = nil
    __wow_housing_neighborhood_state.neighborhoodInfo = nil
  end,
  })
end
local function install_legacy_exterior()
  C_HouseExterior = __wow_merge_namespace(C_HouseExterior, {
    GetCurrentHouseExteriorSize = function() return __wow_housing_exterior_state.selectedSize end,
    GetCurrentHouseExteriorType = function() return __wow_housing_exterior_state.selectedExteriorType, __wow_housing_exterior_state.selectedExteriorTypeName end,
    GetHouseExteriorSizeOptions = function()
      return {
        selectedSize = __wow_housing_exterior_state.selectedSize,
        options = {
          { size = Enum.HousingFixtureSize and Enum.HousingFixtureSize.Medium or 3, name = "Medium" },
          { size = Enum.HousingFixtureSize and Enum.HousingFixtureSize.Large or 4, name = "Large" },
        },
      }
    end,
    GetHouseExteriorTypeOptions = function()
      return {
        selectedExteriorType = __wow_housing_exterior_state.selectedExteriorType,
        options = {
          { houseExteriorTypeID = 1, name = "Sunspire Cottage" },
          { houseExteriorTypeID = 2, name = "Sunspire Manor" },
        },
      }
    end,
    GetSelectedFixturePointInfo = function()
      return __wow_housing_exterior_state.selectedFixturePoint and __wow_housing_clone_table(__wow_housing_exterior_state.selectedFixturePoint) or nil
    end,
    HasSelectedFixturePoint = function() return true end,
    IsAnyDecorAttachedToHouseExterior = function() return true end,
    IsAnyDecorAttachedToSelectedFixturePoint = function() return true end,
    RemoveFixtureFromSelectedPoint = __wow_noop,
    SelectCoreFixtureOption = __wow_noop,
    SelectFixtureOption = __wow_noop,
    SetHouseExteriorSize = __wow_noop,
    SetHouseExteriorType = __wow_noop,
  })
end
C_HouseExterior = __wow_merge_namespace(C_HouseExterior, {
  CancelActiveExteriorEditing = __wow_noop,
  GetHoveredFixtureDebugInfo = function() return nil end,
})
if legacy then
  C_HouseExterior = __wow_merge_namespace(C_HouseExterior, {
    GetCoreFixtureOptionsInfo = function(coreFixtureType)
      if coreFixtureType == Enum.HousingFixtureType.Base then
        return __wow_housing_copy_core_fixture_info(__wow_housing_exterior_state.baseFixtureInfo)
      elseif coreFixtureType == Enum.HousingFixtureType.Roof then
        return __wow_housing_copy_core_fixture_info(__wow_housing_exterior_state.roofFixtureInfo)
      end
      return nil
    end,
    IsAnyDecorAttachedToCoreFixture = function(coreFixtureType)
      return coreFixtureType == Enum.HousingFixtureType.Base
    end,
    IsAnyDecorAttachedToDoor = function() return true end,
    HasHoveredFixture = function() return false end,
  })
end
C_HousingCatalog = __wow_merge_namespace(C_HousingCatalog, {
  DeletePreviewCartDecor = legacy and __wow_noop or nil,
  GetDecorMaxOwnedCount = legacy and function() return 99 end or nil,
  GetDecorTotalOwnedCount = legacy and function() return 2, 0 end or nil,
  GetFeaturedSmallProducts = legacy and __wow_housing_copy_featured_small_products or nil,
  GetMarketInfoForDecor = legacy and __wow_housing_copy_market_info or nil,
  HousingMarketActionAddToCart = legacy and function(productID)
    local market = __wow_housing_seeded_market_state[productID]
    if not market then
      return false
    end
    market.cartCount = market.cartCount + 1
    return true
  end or nil,
  HousingMarketActionClearCart = legacy and function()
    for _decorID, market in pairs(__wow_housing_seeded_market_state) do
      market.cartCount = 0
    end
  end or nil,
  HousingMarketActionRemoveFromCart = legacy and function(productID)
    local market = __wow_housing_seeded_market_state[productID]
    if not market then
      return false
    end
    market.cartCount = 0
    return true
  end or nil,
  HousingMarketActionViewInStore = legacy and function(productID)
    local market = __wow_housing_seeded_market_state[productID]
    if not market then
      return false
    end
    market.wasViewedInStore = true
    return true
  end or nil,
  PromotePreviewDecor = legacy and function(decorID, previewDecorGUID)
    C_HousingCatalog.SetPreviewCartItemShown(previewDecorGUID, true)
    return true
  end or nil,
  RequestHousingMarketInfoRefresh = __wow_noop,
  RequestHousingMarketRefundInfo = __wow_noop,
  IsProductIncludedInAnyBundle = function(productID)
    return productID == 20031 or productID == 20032
  end,
  GetProductAvailabilityTimeRemainingSecs = function() return 1 end,
})
if legacy then
  C_HousingCatalog = __wow_merge_namespace(C_HousingCatalog, {
    GetAllFilterTagGroups = function() return {} end,
    GetCartSizeLimit = function() return 20 end,
    GetCatalogEntryRefundTimeStampByRecordID = function() return nil end,
  })
end
return install_legacy_exterior
