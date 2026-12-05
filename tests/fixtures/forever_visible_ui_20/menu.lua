local function tick() A_Admin.AdvanceTime(.3) end
local function row(label)
    local b=EnumerateFrames()
    while b do
        if b:IsObjectType('Button') and b:IsVisible() then
            if b:GetText()==label then return b end
            for _,g in ipairs({b:GetRegions()}) do
                if g:IsObjectType('FontString') and g:IsVisible() and g:GetText()==label then return b end
            end
        end
        b=EnumerateFrames(b)
    end
    error('missing visible button '..label)
end
