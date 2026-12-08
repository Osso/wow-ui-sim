
            local labels = {
                HEADSLOT, NECKSLOT, SHOULDERSLOT, SHIRTSLOT, CHESTSLOT, WAISTSLOT, LEGSSLOT,
                FEETSLOT, WRISTSLOT, HANDSSLOT, FINGER0SLOT, FINGER1SLOT, TRINKET0SLOT,
                TRINKET1SLOT, BACKSLOT, MAINHANDSLOT, SECONDARYHANDSLOT, RANGEDSLOT, TABARDSLOT,
            }
            local function expected_missing(filled)
                local out = {}
                for slot = #labels, 1, -1 do
                    if not filled[slot] then
                        out[#out + 1] = string.format(ITEM_MISSING, labels[slot])
                    end
                end
                return out
            end
            local cases = {
                {1, {[1] = true, [16] = true}, 2},
                {2, {[1] = true, [5] = true, [16] = true}, 2},
                {3, {[1] = true, [3] = true, [16] = true}, 3},
            }
            for _, case in ipairs(cases) do
                local data = C_TooltipInfo.GetEquipmentSet(case[1])
                local expected = forever and {} or expected_missing(case[2])
                if forever then
                    for _, line in ipairs(data.lines) do
                        for _, label in ipairs(labels) do
                            assert(line.leftText ~= ITEM_MISSING:format(label))
                        end
                    end
                end
                local start = #data.lines - #expected + 1
                for offset, text in ipairs(expected) do
                    assert(data.lines[start + offset - 1].leftText == text,
                        ('missing slot order at line %d'):format(start + offset - 1))
                end
            end
            assert(select('#', C_TooltipInfo.GetEquipmentSet(99)) == 0,
                'unknown saved set must take the missing route')
            
            if forever then
                A_Admin.UnequipItem(1); A_Admin.UnequipItem(16)
                local data = C_TooltipInfo.GetEquipmentSet(1)
                assert(data.lines[#data.lines-1].leftText==ITEM_MISSING:format(MAINHANDSLOT))
                assert(data.lines[#data.lines].leftText==ITEM_MISSING:format(HEADSLOT))
            end
