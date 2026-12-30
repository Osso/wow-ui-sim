local parent = CreateFrame("Frame", nil, UIParent)
parent:SetAlpha(0.5)
local frame = CreateFrame("Frame", nil, parent)
local texture = frame:CreateTexture()
local regions = { frame, frame:CreateFontString() }

if alphaContractMode == "valid" then
    for _, region in ipairs(regions) do
        for _, alpha in ipairs({ 0, 0.5, 1 }) do
            assert(select("#", region:SetAlpha(alpha)) == 0, "SetAlpha returns no values")
            assert(region:GetAlpha() == alpha, "valid alpha must roundtrip")
        end
    end
    -- clean-room 2026-12-20 item 23: Texture uses a byte, unlike other regions.
    assert(select("#", texture:SetAlpha(0.5)) == 0)
    assert(texture:GetAlpha() == 0.501960813999176)
elseif alphaContractMode == "invalid" then
    local nearBoundary = 2 ^ -30
    local invalid = { -0.25, 1.25, -nearBoundary, 1 + nearBoundary, -math.huge, math.huge, 0 / 0 }
    for _, region in ipairs(regions) do
        region:SetAlpha(0.625)
        -- Font strings have no GetEffectiveAlpha; their frame has it.
        local effectiveBefore = frame:GetEffectiveAlpha()
        for _, alpha in ipairs(invalid) do
            local accepted = pcall(function() region:SetAlpha(alpha) end)
            assert(not accepted, "SetAlpha must reject out-of-range numeric alpha: " .. tostring(alpha))
            assert(region:GetAlpha() == 0.625, "rejection must preserve stored alpha")
            assert(frame:GetEffectiveAlpha() == effectiveBefore, "rejection must preserve inherited alpha")
        end
    end
else
    error("unknown alpha contract mode")
end
print("REGION_ALPHA_CONTRACT_COMPLETE", alphaContractMode)
