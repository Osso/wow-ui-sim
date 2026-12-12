//! Retail/PTR tooltip row heights are the row FontString's own measured height.
//!
//! UI-fix-84: Retail 6948 now publishes its trigger-0 `Use:` row as a fourth
//! body row; PTR keeps the three-row contract. Heights still follow each
//! row's own FontString measurement on both profiles.
//!
//! Native contract: WM63 L23 section 3 (lines 42-44). Height adds attachment
//! overflow around the left FontString's measured height; layout uses
//! FontString measurements, not a fixed font-size pair or a universal 1.2
//! line-height multiplier. The exact native header/body font files, glyph
//! advances and rendered line heights are UNKNOWN, so these cases assert only
//! that the height follows the row's own FontString.
//!
//! Original consumer: Mainline
//! `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua` line 309
//! `ProcessLines` (reached by `SetItemByID`/`SetSpellByID` through
//! `InternalProcessInfo`) calls `AddLineDataText`, which calls
//! `GameTooltip_AddColoredLine` (`Blizzard_SharedXML/SharedTooltipTemplates.lua`
//! line 166) and so `GameTooltip:AddLine`. The row fonts are the tooltip
//! template's declared slots: `textLeft1Font` and `textLeft2Font`
//! (`Blizzard_SharedXML/SharedTooltipTemplates.xml` lines 12-15), applied by
//! `SharedTooltip_OnLoad` (`SharedTooltipTemplates.lua` lines 3-7 and 16-19).
#![cfg(all(
    feature = "gui",
    any(feature = "client-retail", feature = "client-ptr")
))]

mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;

const HELPERS: &str = r#"
    -- WM63 L23: content width and height add 20.48 plus explicit padding, and
    -- inter-row spacing is 2 between visible rows.
    local OUTER = 20.48
    local SPACING = 2

    function MTNear(actual, expected, label)
        assert(math.abs(actual - expected) < 0.01,
            label .. ": expected " .. tostring(expected) .. ", got " .. tostring(actual))
    end

    function MTRowHeights(tip)
        local heights = {}
        for index = 1, tip:NumLines() do
            heights[index] = tip:GetLeftLine(index):GetHeight()
        end
        return heights
    end

    function MTNearMeasuredHeight(tip, label)
        local heights = MTRowHeights(tip)
        local expected = OUTER
        local rowDetails = {}
        for index, height in ipairs(heights) do
            if index > 1 then
                expected = expected + SPACING
            end
            expected = expected + height
            rowDetails[index] = tostring(index) .. ":" .. tostring(height) .. "@" ..
                tostring(tip:GetLeftLine(index):GetWidth())
        end
        MTNear(tip:GetHeight(), expected,
            label .. " rows sum to the measured height (" .. table.concat(rowDetails, ", ") .. ")")
        return heights
    end
"#;

// UI-fix-84: Retail publishes the trigger-0 `Use:` row for 6948 (VERIFIED
// caller selection); PTR keeps its pinned three-row contract.
const EXPECTED_ROWS_ITEM: &str = if cfg!(feature = "client-retail") {
    "4"
} else {
    "3"
};

#[test]
fn blizzard_item_tooltip_body_rows_measure_the_declared_body_font() {
    let env = setup_full_env();
    env.exec(HELPERS).unwrap();
    env.exec(&format!("EXPECTED_ROWS = {EXPECTED_ROWS_ITEM:?}"))
        .unwrap();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:SetItemByID(6948), "item data must reach the tooltip")
        GameTooltip:Show()
        local expectedRows = tonumber(EXPECTED_ROWS)
        assert(GameTooltip:NumLines() == expectedRows,
            "item 6948 lines on this profile: expected " .. tostring(expectedRows) ..
            ", got " .. tostring(GameTooltip:NumLines()))

        local heights = MTNearMeasuredHeight(GameTooltip, "GameTooltip")
        local header, headerSize = GameTooltip:GetLeftLine(1):GetFont()
        local body, bodySize = GameTooltip:GetLeftLine(2):GetFont()
        assert(headerSize > bodySize, "row 1 uses textLeft1Font, row 2 textLeft2Font")
        assert(heights[1] > heights[2],
            "the header row must be taller than the body row it measures")

        -- Rows after the two declared font slots have no font of their own, so
        -- the synthesized rows measure the tooltip's declared body font.
        for row = 3, expectedRows do
            local later, laterSize = GameTooltip:GetLeftLine(row):GetFont()
            assert(later == body and laterSize == bodySize,
                "row " .. row .. " must keep the body font: expected " ..
                tostring(body) .. "/" .. tostring(bodySize) .. ", got " ..
                tostring(later) .. "/" .. tostring(laterSize))
            MTNear(heights[row], heights[2], "row " .. row .. " measured like row 2")
        end
    "#,
    )
    .unwrap();
}

#[test]
fn blizzard_tooltip_wrapped_row_height_follows_the_font_string_measurement() {
    let env = setup_full_env();
    let font_system = wow_ui_sim::render::font::WowFontSystem::new();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(font_system)));
    env.exec(HELPERS).unwrap();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:ProcessInfo({ tooltipData = { lines = {
            { type = 0, leftText = "Summary" },
            { type = 0, leftText = "Short body" },
            { type = 0, leftText = string.rep("wrapped description ", 12), wrapText = true },
        } } }))
        -- Create the synthesized FontStrings before Show measures the rows.
        MTRowHeights(GameTooltip)
        -- WM63-L4: ProcessInfo fills content; Show performs the size calculation.
        GameTooltip:Show()

        local heights = MTNearMeasuredHeight(GameTooltip, "GameTooltip")
        -- A fixed single-line constant cannot produce a multi-line row.
        assert(heights[3] > heights[2] * 2,
            "the wrapped row must measure several text lines: " .. tostring(heights[3]))
        MTNear(GameTooltip:GetLeftLine(3):GetHeight(), heights[3],
            "the wrapped row height is the FontString height")
    "#,
    )
    .unwrap();
}
