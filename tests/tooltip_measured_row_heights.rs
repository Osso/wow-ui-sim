//! Retail/PTR tooltip row heights are the row FontString's own measured height.
//!
//! Item 6948 has four rows including its `Use:` line and header; the PTR feedback addon adds two.
//! Heights follow each row's own FontString measurement on both profiles.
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

    -- PTR: `PTR_IssueReporter.HookIntoTooltip` (`Blizzard_PTRFeedback_Frames.lua`) adds an empty
    -- row and its report row to an item with a name and a link.
    function MTReportRows(tip, itemRows)
        if not PTR_IssueReporter then return 0 end
        assert(tip:GetLeftLine(itemRows + 1):GetText() == " ", "an empty row before the report row")
        local report = tip:GetLeftLine(itemRows + 2):GetText()
        assert(report:find(PTR_IssueReporter.BugTooltipPartialString, 1, true),
            "the report row: " .. tostring(report))
        return 2
    end
"#;

fn measured_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = setup_full_env();
    // Like the GUI, use one glyph measurer for Show and subsequent FontString reads.
    let fonts = wow_ui_sim::render::font::WowFontSystem::new();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    env.exec(HELPERS).unwrap();
    env
}

const ITEM_ROWS: &str = r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:SetItemByID(6948), "item data must reach the tooltip")
        GameTooltip:Show()
        local expectedRows = 4
        local reportRows = MTReportRows(GameTooltip, expectedRows)
        assert(GameTooltip:NumLines() == expectedRows + reportRows,
            "item 6948 lines on this profile: expected " .. tostring(expectedRows + reportRows) ..
            ", got " .. tostring(GameTooltip:NumLines()))

        local heights = MTNearMeasuredHeight(GameTooltip, "GameTooltip")
        local header, headerSize = GameTooltip:GetLeftLine(1):GetFont()
        local body, bodySize = GameTooltip:GetLeftLine(2):GetFont()
        assert(headerSize > bodySize, "row 1 uses textLeft1Font, row 2 textLeft2Font")
        assert(heights[1] > heights[2],
            "the header row must be taller than the body row it measures")

        -- Each later row has the font of the row before it.
        for row = 3, expectedRows do
            local later, laterSize = GameTooltip:GetLeftLine(row):GetFont()
            assert(later == body and laterSize == bodySize,
                "row " .. row .. " must keep the body font: expected " ..
                tostring(body) .. "/" .. tostring(bodySize) .. ", got " ..
                tostring(later) .. "/" .. tostring(laterSize))
        end
        MTNear(heights[3], heights[2], "single-line binding uses body height")
        assert(heights[4] > heights[2], "the Use description must wrap")
        MTNear(GameTooltip:GetLeftLine(4):GetHeight(), heights[4], "stable wrapped height")
    "#;

#[test]
fn blizzard_item_tooltip_body_rows_measure_the_declared_body_font() {
    let env = measured_env();
    env.exec(ITEM_ROWS).unwrap();
}

#[test]
fn blizzard_tooltip_wrapped_row_height_follows_the_font_string_measurement() {
    let env = measured_env();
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
