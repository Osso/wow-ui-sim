-- Expected values from the pinned 70783 CSV, not a live-client sample.
local expected = { PURE_RED_COLOR = 'ffcc0000', COMPACT_UNIT_FRAME_FRIENDLY_HEALTH_COLOR = 'ff2b9305' }
local seen = {}
for _, row in ipairs(C_UIColor.GetColors()) do
    local hex = expected[row.baseTag]
    if hex then
        assert(not seen[row.baseTag], 'duplicate catalog tag: '..row.baseTag)
        assert(row.color:GenerateHexColor():lower() == hex, 'wrong catalog winner: '..row.baseTag)
        seen[row.baseTag] = true
    end
end
for tag, hex in pairs(expected) do
    assert(seen[tag], 'missing catalog tag: '..tag)
    assert(_G[tag]:GenerateHexColor():lower() == hex, 'wrong stock color: '..tag)
    assert(_G[tag..'_CODE']:lower() == '|c'..hex, 'wrong stock color code: '..tag)
end
