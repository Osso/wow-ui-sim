
            local ids = C_EquipmentSet.GetEquipmentSetIDs()
            assert(#ids == 3, 'three saved sets')
            local cases = forever and {
                    {1, 'Raid', 2, 2, 0, 0, 0},
                    {2, 'Banked', 3, 2, 1, 0, 0},
                    {3, 'Mythic', 2, 2, 0, 1, 0},
                } or {
                {1, 'Raid', 2, 2, 0, 0, 17},
                {2, 'Banked', 3, 2, 1, 0, 16},
                {3, 'Mythic', 3, 3, 0, 1, 16},
            }
            for _, case in ipairs(cases) do
                local set_id, name, items, equipped, in_bags, ignored, missing = unpack(case)
                GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
                GameTooltip:SetEquipmentSet(set_id)
                local info = GameTooltip:GetPrimaryTooltipInfo()
                local data = GameTooltip:GetPrimaryTooltipData()
                assert(info and info.getterName == 'GetEquipmentSet', 'equipment-set accessor missing')
                assert(data and data.type == Enum.TooltipDataType.EquipmentSet and data.id == set_id)
                local function dump()
                    local parts = {}
                    for index, line in ipairs(data.lines) do
                        parts[#parts + 1] = ('%d:%s|%s|%s'):format(index, tostring(line.type),
                            tostring(line.leftText), tostring(line.rightText))
                    end
                    return table.concat(parts, ' ')
                end
                local header = data.lines[1]
                assert(header.leftText == name, 'set name must lead the summary: ' .. dump())
                assert(header.rightText == string.format(ITEMS_VARIABLE_QUANTITY, items),
                    'header right side is the item count: ' .. dump())
                local counts = 0
                for _, line in ipairs(data.lines) do
                    if line == header then
                    elseif line.leftText == string.format(ITEMS_EQUIPPED, equipped)
                        or line.leftText == string.format(ITEMS_IN_INVENTORY, in_bags)
                        or line.leftText == string.format(ITEM_SLOTS_IGNORED, ignored) then
                        counts = counts + 1
                    end
                end
                local expected_counts = (equipped > 0 and 1 or 0)
                    + (in_bags > 0 and 1 or 0)
                    + (ignored > 0 and 1 or 0)
                assert(counts == expected_counts, 'only nonzero detail counts are published')
                assert(equipped + in_bags + ignored > 0, 'fixture must publish at least one count')
                if equipped > 0 then
                    local found = false
                    for _, line in ipairs(data.lines) do
                        found = found or line.leftText == string.format(ITEMS_EQUIPPED, equipped)
                    end
                    assert(found, 'equipped count line')
                end
                local missing_lines = #data.lines - 1 - expected_counts
                assert(missing_lines == missing,
                    ('%s missing-slot lines: got %d, want %d: %s'):format(name, missing_lines, missing, dump()))
            end
            