-- Catalog lifecycle retained from the temporary owner; data comes only from Rust.
local publish_items, publish_filter_groups, defer = ...

-- Each parameter has Set<name>, Is<name>Active and Toggle<name>.
local BOOLEAN_PARAMETERS = {
  CustomizableOnly = false,
  AllowedIndoors = true,
  AllowedOutdoors = true,
  Collected = true,
  Uncollected = true,
  FirstAcquisitionBonusOnly = false,
  StoredOnly = false,
  BaseVariantOnly = false,
}

-- VERIFIED (676): the tags of the catalog start as active.
local function active_tags()
  local status = {}
  for _, group in ipairs(publish_filter_groups()) do
    status[group.groupID] = {}
    for _, tag in pairs(group.tags) do
      status[group.groupID][tag.tagID] = true
    end
  end
  return status
end

return function()
  local __wow_housing_all_category_id = Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID
  local state = {
    searchText = nil,
    filteredCategoryID = __wow_housing_all_category_id,
    filteredSubcategoryID = nil,
    sortType = Enum.HousingCatalogSortType and Enum.HousingCatalogSortType.Alphabetical or 0,
    editorModeContext = nil,
    searchItems = {},
    searchResults = {},
    callback = nil,
    inProgress = false,
    tagStatus = active_tags(),
    autoUpdate = false,
    dirty = false,
    searchRequested = false,
    updateQueued = false,
  }
  for name, default in pairs(BOOLEAN_PARAMETERS) do
    state[name] = default
  end

  -- A group whose tags are all active does not restrict the search.
  local function restricting_tag_groups()
    local groups = {}
    for _, tags in pairs(state.tagStatus) do
      local active, restricts = {}, false
      for tagID, enabled in pairs(tags) do
        if enabled then active[#active + 1] = tagID else restricts = true end
      end
      if restricts then groups[#groups + 1] = active end
    end
    return groups
  end

  local function refresh()
    state.tagGroups = restricting_tag_groups()
    state.searchItems = publish_items()
    state.searchResults = publish_items(state)
    state.inProgress = false
    if state.callback then
      state.callback()
    end
  end

  -- VERIFIED (676, Retail): a search needs a request, or a change with auto-update.
  local function needs_search()
    return state.searchRequested or (state.dirty and state.autoUpdate)
  end

  local function update()
    state.updateQueued = false
    if needs_search() then
      state.searchRequested, state.dirty = false, false
      refresh()
    end
  end

  local function queue_update()
    if needs_search() and not state.updateQueued then
      state.updateQueued = true
      defer(update)
    end
  end

  local function mark_dirty()
    state.dirty = true
    queue_update()
  end

  local function set_parameter(values, key, value)
    if values[key] ~= value then
      values[key] = value
      mark_dirty()
    end
  end

  local searcher = {}
  for name in pairs(BOOLEAN_PARAMETERS) do
    searcher["Set" .. name] = function(_, enabled) set_parameter(state, name, not not enabled) end
    searcher["Is" .. name .. "Active"] = function() return state[name] end
    searcher["Toggle" .. name] = function()
      state[name] = not state[name]
      mark_dirty()
    end
  end
  function searcher:SetResultsUpdatedCallback(callback)
    state.callback = callback
  end
  function searcher:SetAutoUpdateOnParamChanges(enabled)
    state.autoUpdate = not not enabled
    queue_update()
  end
  function searcher:SetEditorModeContext(mode) set_parameter(state, "editorModeContext", mode) end
  function searcher:GetEditorModeContext() return state.editorModeContext end
  function searcher:SetSortType(sortType) set_parameter(state, "sortType", sortType) end
  function searcher:GetSortType() return state.sortType end
  function searcher:SetFilteredCategoryID(categoryID)
    set_parameter(state, "filteredCategoryID", categoryID or __wow_housing_all_category_id)
  end
  function searcher:GetFilteredCategoryID() return state.filteredCategoryID end
  function searcher:SetFilteredSubcategoryID(subcategoryID)
    set_parameter(state, "filteredSubcategoryID", subcategoryID)
  end
  function searcher:GetFilteredSubcategoryID() return state.filteredSubcategoryID end
  function searcher:SetSearchText(searchText) set_parameter(state, "searchText", searchText) end
  function searcher:GetSearchText() return state.searchText end
  function searcher:SetFilterTagStatus(groupID, tagID, enabled)
    local tags = state.tagStatus[groupID]
    if tags and tags[tagID] ~= nil then
      set_parameter(tags, tagID, not not enabled)
    end
  end
  function searcher:GetFilterTagStatus(groupID, tagID)
    return state.tagStatus[groupID] and state.tagStatus[groupID][tagID] or false
  end
  function searcher:ToggleFilterTag(groupID, tagID)
    local tags = state.tagStatus[groupID]
    if tags and tags[tagID] ~= nil then
      tags[tagID] = not tags[tagID]
      mark_dirty()
    end
  end
  function searcher:SetAllInFilterTagGroup(groupID, enabled)
    for tagID in pairs(state.tagStatus[groupID] or {}) do
      self:SetFilterTagStatus(groupID, tagID, enabled)
    end
  end
  function searcher:IsSearchInProgress() return state.inProgress end
  function searcher:GetSearchCount() return #state.searchResults end
  function searcher:GetNumSearchItems() return #state.searchItems end
  function searcher:GetAllSearchItems() return state.searchItems end
  function searcher:GetCatalogSearchResults() return state.searchResults end
  function searcher:RunSearch()
    state.searchRequested = true
    queue_update()
  end

  refresh()
  return searcher
end
