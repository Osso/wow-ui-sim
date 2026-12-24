-- Values: GlobalColor rows of the client build (data/db2/<client>/GlobalColor.csv).
local byTag = {}
if VENDOR_LOADED then
    -- GetColors copies the vendor ColorMixin.
    local colors, previous = C_UIColor.GetColors(), nil
    assert(#colors == EXPECTED_COUNT, "catalog has " .. #colors .. " names")
    for _, row in ipairs(colors) do
        assert(previous == nil or previous < row.baseTag, row.baseTag .. " is out of order")
        previous = row.baseTag
        byTag[row.baseTag] = row.color
    end
end

-- Retail has ffffd200, ff71d5ff, ffff2934 and ffff2020 for the first four names.
local expected = {
    NORMAL_FONT_COLOR = "ffffd100",
    TALENT_LINK_COLOR = "ff4e96f7",
    PLAYER_FACTION_COLOR_HORDE = "ffe60b10",
    RED_FONT_COLOR = "ffff1919",
    TRADESKILL_EXPERIENCE_COLOR = "ff5aff21",
    ITEM_EPIC_COLOR = "ffa335ee",
    PURE_RED_COLOR = "ffcc0000",
    GLYPH_COLOR = EXPECTED_GLYPH,
}
for tag, hex in pairs(expected) do
    assert(rawget(_G, tag):GenerateHexColor() == hex, tag)
    if VENDOR_LOADED then
        assert(byTag[tag]:GenerateHexColor() == hex, tag .. " in the catalog")
        -- The vendor Color.lua writes each code from the row.
        assert(rawget(_G, tag .. "_CODE") == "|c" .. hex, tag .. "_CODE")
    end
end

-- Vendor files read the first three names; the client has no row for them.
for _, tag in ipairs({
    "DELVES_SCENARIO_NAME_COLOR", "DRAGONFLIGHT_RED_COLOR",
    "HOUSING_EXPERT_CONTROL_TEXT_COLOR", "FIRST_READ_PROBE_COLOR",
}) do
    assert(_G[tag] == nil, tag .. " must be nil")
end
if EXPECTED_GLYPH == nil then
    for _, tag in ipairs({ "GLYPH_COLOR", "OBJECTIVE_TRACKER_BLOCK_HEADER_COLOR" }) do
        assert(_G[tag] == nil, tag .. " must be nil")
    end
end
