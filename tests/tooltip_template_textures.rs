//! `AddTexture` with the `<tooltip>Texture1` to `Texture10` of the stock tooltip template
//! (docs/specs/tooltip-attachments.md). Clean room answer 337: VERIFIED on Mists, INFERRED on
//! Era and Anniversary.
#![cfg(all(feature = "gui", classic_client_api))]

mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;

const HELPERS: &str = r#"
    TIP = CreateFrame("GameTooltip", "TplTip", UIParent, "GameTooltipTemplate")
    TIP:SetOwner(UIParent, "ANCHOR_NONE")
    TIP:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
    ICON = "Interface\\PaperDollInfoFrame\\SpellSchoolIcon2"

    function NEAR(actual, expected, label)
        assert(math.abs(actual - expected) < 0.05, label .. ": " .. actual .. " is not " .. expected)
    end
    function SHOWN()
        local count = 0
        for index = 1, 10 do
            if _G["TplTipTexture" .. index]:IsShown() then count = count + 1 end
        end
        return count
    end
    -- Shows a title and one more row, which gets `images` images.
    function ROWS(text, wrap, images)
        TIP:ClearLines()
        TIP:AddLine("Title")
        TIP:AddLine(text, 1, 1, 1, wrap)
        for _ = 1, images do TIP:AddTexture(ICON) end
        TIP:Show()
        assert(TIP:NumLines() == 2, "an image makes no row")
        return TIP:GetWidth(), TIP:GetHeight(), TplTipTextLeft2:GetWidth(), TplTipTextLeft2:GetLeft() - TIP:GetLeft()
    end
"#;

fn run(script: &str) {
    let env = setup_full_env();
    env.exec(HELPERS).expect("install the helpers");
    env.exec(script).unwrap();
}

#[test]
fn an_image_needs_two_rows_and_a_tooltip_has_ten() {
    run(r#"
        TIP:AddTexture(ICON)
        assert(TIP:NumLines() == 0 and SHOWN() == 0, "no row")
        TIP:AddLine("Title")
        TIP:AddTexture(ICON)
        assert(TIP:NumLines() == 1 and SHOWN() == 0, "one row")
        TIP:AddLine("Fire")
        for _ = 1, 11 do TIP:AddTexture(ICON) end
        assert(TIP:NumLines() == 2 and SHOWN() == 10, "shown images: " .. SHOWN())
        TIP:ClearLines()
        assert(SHOWN() == 0, "ClearLines hides the images")
        "#);
}

#[test]
fn an_image_keeps_its_file_id() {
    run(r#"
        TIP:AddLine("Title")
        TIP:AddLine("Fire")
        TIP:AddTexture(136243)
        assert(TplTipTexture1:GetTextureFileID() == 136243, TplTipTexture1:GetTextureFileID())
        "#);
}

#[test]
fn an_image_is_left_of_the_last_row_and_widens_it() {
    run(r#"
        local text = "A row that is wider than the title"
        local width, height, _, left = ROWS(text, false, 0)
        local imageWidth, imageHeight, _, imageLeft = ROWS(text, false, 1)
        NEAR(imageWidth, width + 12 + 5.12, "tooltip width")
        NEAR(imageHeight, height, "tooltip height")
        NEAR(imageLeft, left + 12 + 5.12, "text")

        assert(TplTipTexture1:GetNumPoints() == 1)
        local point, relative, relativePoint, x, y = TplTipTexture1:GetPoint(1)
        assert(point == "TOPRIGHT" and relative == TplTipTextLeft2 and relativePoint == "TOPLEFT")
        NEAR(x, -5.12, "image x")
        NEAR(y, 0, "image y")
        NEAR(TplTipTexture1:GetWidth(), 12, "image width")
        NEAR(TplTipTexture1:GetHeight(), 12, "image height")
        "#);
}

#[test]
fn an_image_makes_a_wrapped_text_narrower_but_not_the_tooltip_wider() {
    run(r#"
        local text = string.rep("fire damage ", 20)
        local width, _, textWidth = ROWS(text, true, 0)
        local imageWidth, _, imageTextWidth = ROWS(text, true, 1)
        NEAR(imageWidth, width, "tooltip width")
        NEAR(imageTextWidth, textWidth - 12 - 5.12, "text width")
        "#);
}

#[test]
fn texture_coordinates_come_in_fours() {
    run(r#"
        TIP:AddLine("Title")
        TIP:AddLine("Fire")
        TIP:AddTexture(ICON, 0, 0.25, 0.5, 1)
        local tlx, tly, blx, bly, trx, try, brx, bry = TplTipTexture1:GetTexCoord()
        assert(tlx == 0 and tly == 0.5 and blx == 0 and bly == 1)
        assert(trx == 0.25 and try == 0.5 and brx == 0.25 and bry == 1)

        local ok, message = pcall(TIP.AddTexture, TIP, ICON, 0, 0.25)
        assert(not ok and message:find("Usage: GameTooltip:AddTexture", 1, true), message)
        assert(SHOWN() == 1, "the failed call takes no texture")
        "#);
}

/// Clean room answer 340 (VERIFIED on Mists, INFERRED on Era and Anniversary): the text moves in
/// `AddTexture`, the width follows at the next layout.
#[test]
fn an_image_moves_the_text_at_once_and_widens_the_tooltip_at_the_next_layout() {
    let env = setup_full_env();
    env.exec(HELPERS).expect("install the helpers");
    env.exec(
        r#"
        local long, short = "A row that is much wider than the other row of it", "Row"
        local function x() return TplTipTextLeft2:GetLeft() - TIP:GetLeft() end
        local function check(first, second, growth)
            TIP:ClearLines()
            TIP:AddLine(first)
            TIP:AddLine(second)
            TIP:Show()
            local width, left = TIP:GetWidth(), x()
            TIP:AddTexture(ICON)
            local point, relative, relativePoint, offset, y = TplTipTextLeft2:GetPoint(1)
            assert(point == "TOPLEFT" and relative == TplTipTextLeft1 and relativePoint == "BOTTOMLEFT")
            NEAR(offset, 17.12, "offset")
            NEAR(y, -2, "y")
            NEAR(x(), left + 17.12, "text after AddTexture")
            NEAR(TIP:GetWidth(), width, "width after AddTexture")
            TIP:Show()
            NEAR(x(), left + 17.12, "text after Show")
            NEAR(TIP:GetWidth(), width + growth, "width after Show")
        end
        check(long, short, 0)
        TIP:ClearLines()
        NEAR(select(4, TplTipTextLeft2:GetPoint(1)), 0, "offset after ClearLines")
        check(short, long, 17.12)
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("TplTip").unwrap();
    let data = sim_gui::iced_app::tooltip::collect_tooltip_data(&state);
    let [x, y] = data[&id].left_text_offsets[1].expect("the painter has the place of the row");
    assert!(
        (x - 27.12).abs() < 0.01 && (y - 2.0).abs() < 0.01,
        "{x} {y}"
    );
}

/// Clean room answer 391 (VERIFIED on Mists, INFERRED on Era and Anniversary).
#[test]
fn image_rows_one_below_the_other_have_one_left_edge() {
    run(r#"
        local function x(row) return _G["TplTipTextLeft" .. row]:GetLeft() - TIP:GetLeft() end
        local text = string.rep("fire damage ", 20)
        TIP:AddLine("Title")
        TIP:AddLine("Fire")
        TIP:AddTexture(ICON)
        NEAR(select(4, TplTipTextLeft3:GetPoint(1)), -17.12, "the next row returns to the margin")
        TIP:AddLine(text, 1, 1, 1, true)
        TIP:AddTexture(ICON)
        TIP:AddLine("Plain")
        TIP:Show()
        local margin = x(1)
        NEAR(x(2), margin + 17.12, "first image row")
        NEAR(x(3), margin + 17.12, "second image row")
        NEAR(x(4), margin, "plain row")
        local right = TplTipTextLeft3:GetRight()
        assert(right <= TIP:GetRight() - 10 + 0.05, "the wrapped text stays in the tooltip")
        TIP:ClearLines()
        for row = 2, 5 do
            NEAR(select(4, _G["TplTipTextLeft" .. row]:GetPoint(1)), 0, "row " .. row .. " after ClearLines")
        end
        for row = 1, 4 do TIP:AddLine("Row " .. row) end
        TIP:Show()
        for row, gap in pairs({ [2] = -2, [3] = -2, [4] = 0 }) do
            NEAR(select(5, _G["TplTipTextLeft" .. row]:GetPoint(1)), gap, "gap above row " .. row)
        end
        "#);
}

#[test]
fn a_second_image_on_a_row_below_an_image_row_adds_the_offset_again() {
    run(r#"
        TIP:AddLine("Title")
        TIP:AddLine("Fire")
        TIP:AddTexture(ICON)
        TIP:AddLine("Frost")
        TIP:AddTexture(ICON)
        TIP:AddTexture(ICON)
        TIP:Show()
        local left = TplTipTextLeft1:GetLeft()
        NEAR(TplTipTextLeft2:GetLeft() - left, 17.12, "first image row")
        NEAR(TplTipTextLeft3:GetLeft() - left, 34.24, "row with two images")
        "#);
}
