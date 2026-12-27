//! Layout of the professions tab of the Mists spell book.
//!
//! Mists ships no ProfessionsBookFrame: `Mists/SpellBookFrame.xml:367-960` holds the
//! profession rows. Each expected value below comes from these lines, on a screen of 1024x768:
//!
//! - Panel, left 16, bottom 160: `SpellBookFrame.xml:638` gives 550x525. `Classic/UIParent.xml:7-8`
//!   gives the offsets 16 and -116. `SpellBookFrame.lua:2` declares a height of 545, so
//!   `ClampUIPanelY` (`UIParentPanelManager.lua:942-954`) moves the panel up to keep 140 px
//!   below that height: the offset is 140 + 545 - 768 = -83. The bottom is 768 - 83 - 525 = 160.
//! - Inset, left 20, bottom 164, 540x497: `SpellBookFrame.lua:42-43` hides the button bar and the
//!   attic, so `SharedUIPanelTemplates.lua:4-8,111-139` insets it by 4, -24, -6 and 4.
//! - Close button, 32x32: `Classic/SharedUIPanelTemplates.xml:174`.
//! - `PrimaryProfession1`, left 96, bottom 537: 80, -67 from the panel (`SpellBookFrame.xml:905`),
//!   437x81 (`:368`); 685 - 67 - 81 = 537.
//! - `SpellButton2`, left 384, bottom 575: -109, -3 from the top right of the row (`:423`), 40x40
//!   (`:222`); 618 - 3 - 40 = 575. `SpellButton1` hangs below it (`:428`): bottom 535.

#![cfg(feature = "client-mists")]

use crate::common::panel_fixtures::setup_env;

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_open_professions() -> WowLuaEnv {
    let env = setup_env();
    env.exec("ToggleSpellBook(BOOKTYPE_PROFESSION)")
        .expect("open the professions tab of the spell book");
    env
}

fn rect(env: &WowLuaEnv, expr: &str) -> (f64, f64, f64, f64) {
    env.eval::<(f64, f64, f64, f64)>(&format!(
        "local f = {expr}; return f:GetLeft() or 0, f:GetBottom() or 0, f:GetWidth() or 0, f:GetHeight() or 0"
    ))
    .unwrap_or((0.0, 0.0, 0.0, 0.0))
}

#[test]
fn professions_book_primary_spell_buttons_layout() {
    let env = env_with_open_professions();

    let shown: bool = env
        .eval("return SpellBookProfessionFrame:IsVisible() == true")
        .unwrap_or(false);
    assert!(shown, "the professions tab should be shown");

    let b1 = rect(&env, "PrimaryProfession1.SpellButton1");
    let b2 = rect(&env, "PrimaryProfession1.SpellButton2");
    let primary = rect(&env, "PrimaryProfession1");

    eprintln!(
        "PrimaryProfession1 L={} B={} W={} H={}",
        primary.0, primary.1, primary.2, primary.3
    );
    eprintln!(
        "SpellButton1         L={} B={} W={} H={}",
        b1.0, b1.1, b1.2, b1.3
    );
    eprintln!(
        "SpellButton2         L={} B={} W={} H={}",
        b2.0, b2.1, b2.2, b2.3
    );

    assert!(b1.2 > 0.0 && b1.3 > 0.0, "SpellButton1 must have size");
    assert!(b2.2 > 0.0 && b2.3 > 0.0, "SpellButton2 must have size");

    let b1_top = b1.1 + b1.3;
    let b2_bottom = b2.1;
    assert!(
        (b1_top - b2_bottom).abs() < 1.0,
        "SpellButton1 top ({b1_top}) should touch SpellButton2 bottom ({b2_bottom})"
    );

    assert!(
        (b1.0 - b2.0).abs() < 1.0,
        "SpellButton1 left ({}) should match SpellButton2 left ({})",
        b1.0,
        b2.0
    );

    let primary_right = primary.0 + primary.2;
    let primary_top = primary.1 + primary.3;
    let b2_right = b2.0 + b2.2;
    let b2_top = b2.1 + b2.3;
    assert!(
        (primary_right - b2_right - 109.0).abs() < 1.0,
        "SpellButton2 right ({b2_right}) should be 109 px inside PrimaryProfession1 right ({primary_right})"
    );
    assert!(
        (primary_top - b2_top - 3.0).abs() < 1.0,
        "SpellButton2 top ({b2_top}) should be 3 px below PrimaryProfession1 top ({primary_top})"
    );

    assert_eq!(
        primary,
        (96.0, 537.0, 437.0, 81.0),
        "PrimaryProfession1 rect"
    );
    assert_eq!(b1, (384.0, 535.0, 40.0, 40.0), "SpellButton1 rect");
    assert_eq!(b2, (384.0, 575.0, 40.0, 40.0), "SpellButton2 rect");

    // Rank status bar must show formatted "<rank>/<max>", never the raw
    // "%d/%d" format string. Regression for SetFormattedText writing the
    // formatted result to the wrong stack slot when base != 0.
    let rank_text: String = env
        .eval("return tostring(PrimaryProfession1.statusBar.rankText:GetText())")
        .unwrap();
    assert!(
        !rank_text.contains("%d"),
        "statusBar.rankText should be formatted, got {rank_text:?}"
    );
    assert!(
        rank_text.contains('/'),
        "statusBar.rankText should be '<rank>/<max>', got {rank_text:?}"
    );
}

#[test]
fn professions_book_frame_layout_stays_locked() {
    let env = env_with_open_professions();

    let result: String = env
        .eval(
            r#"
            local EPS = 0.75

            local function approx(actual, expected, eps)
                if type(actual) ~= "number" or type(expected) ~= "number" then
                    return false
                end
                return math.abs(actual - expected) <= (eps or EPS)
            end

            local function rect(frame, name)
                if type(frame) ~= "table" then
                    return nil, name .. "_missing"
                end
                local l, b, w, h = frame:GetRect()
                if not (l and b and w and h) then
                    return nil, name .. "_missing_rect"
                end
                return { l = l, b = b, w = w, h = h, r = l + w, t = b + h }, nil
            end

            local function has_point(frame, point, rel, rel_point, x, y, eps)
                for i = 1, frame:GetNumPoints() do
                    local p, r, rp, ox, oy = frame:GetPoint(i)
                    local rel_matches = (r == rel) or (r == nil and rel ~= nil and frame.GetParent and frame:GetParent() == rel)
                    if p == point and rel_matches and rp == rel_point and approx(ox or 0, x, eps) and approx(oy or 0, y, eps) then
                        return true
                    end
                end
                return false
            end

            if not SpellBookFrame then
                return "professions_book_missing"
            end
            if not SpellBookFrame:IsShown() then
                return "professions_book_hidden"
            end
            if not SpellBookFrameInset then
                return "inset_missing"
            end
            if not SpellBookProfessionFrame then
                return "content_missing"
            end
            if not PrimaryProfession1 then
                return "primary_missing"
            end
            if not SecondaryProfession1 or not SecondaryProfession2 or not SecondaryProfession3 then
                return "secondary_rows_missing"
            end

            local panel_rect, panel_err = rect(SpellBookFrame, "panel")
            if not panel_rect then return panel_err end
            local inset_rect, inset_err = rect(SpellBookFrameInset, "inset")
            if not inset_rect then return inset_err end
            local content_rect, content_err = rect(SpellBookProfessionFrame, "content")
            if not content_rect then return content_err end
            local close_rect, close_err = rect(SpellBookFrameCloseButton, "close")
            if not close_rect then return close_err end

            if not approx(panel_rect.l, 16) or not approx(panel_rect.b, 160) then
                return "panel_origin=" .. tostring(panel_rect.l) .. "," .. tostring(panel_rect.b)
            end
            if not approx(panel_rect.w, 550, 0.1) or not approx(panel_rect.h, 525, 0.1) then
                return "panel_size=" .. tostring(panel_rect.w) .. "x" .. tostring(panel_rect.h)
            end
            if not approx(inset_rect.l, 20, 2.0) or not approx(inset_rect.b, 164, 2.0) then
                return "inset_origin=" .. tostring(inset_rect.l) .. "," .. tostring(inset_rect.b)
            end
            if not approx(inset_rect.w, 540, 0.1) or not approx(inset_rect.h, 497, 0.1) then
                return "inset_size=" .. tostring(inset_rect.w) .. "x" .. tostring(inset_rect.h)
            end

            if not approx(content_rect.l, panel_rect.l) or not approx(content_rect.b, panel_rect.b) then
                return "content_origin=" .. tostring(content_rect.l) .. "," .. tostring(content_rect.b)
            end
            if not approx(content_rect.w, panel_rect.w, 0.1) or not approx(content_rect.h, panel_rect.h, 0.1) then
                return "content_size=" .. tostring(content_rect.w) .. "x" .. tostring(content_rect.h)
            end

            if not approx(close_rect.w, 32, 0.1) or not approx(close_rect.h, 32, 0.1) then
                return "close_size=" .. tostring(close_rect.w) .. "x" .. tostring(close_rect.h)
            end
            local title = SpellBookFrame.TitleText
            if not title then
                return "title_missing"
            end
            if (title:GetText() or "") ~= "Professions" then
                return "title_text=" .. tostring(title:GetText())
            end

            local primary_rect, primary_err = rect(PrimaryProfession1, "primary")
            if not primary_rect then return primary_err end
            local b1 = PrimaryProfession1.SpellButton1
            local b2 = PrimaryProfession1.SpellButton2
            if not b1 or not b2 then
                return "primary_spell_buttons_missing"
            end
            local b1_rect, b1_err = rect(b1, "b1")
            if not b1_rect then return b1_err end
            local b2_rect, b2_err = rect(b2, "b2")
            if not b2_rect then return b2_err end

            if not approx(primary_rect.l, 96) or not approx(primary_rect.b, 537) then
                return "primary_origin=" .. tostring(primary_rect.l) .. "," .. tostring(primary_rect.b)
            end
            if not approx(primary_rect.w, 437, 0.1) or not approx(primary_rect.h, 81, 0.1) then
                return "primary_size=" .. tostring(primary_rect.w) .. "x" .. tostring(primary_rect.h)
            end
            if not approx(b1_rect.l, 384) or not approx(b1_rect.b, 535) then
                return "b1_origin=" .. tostring(b1_rect.l) .. "," .. tostring(b1_rect.b)
            end
            if not approx(b2_rect.l, 384) or not approx(b2_rect.b, 575) then
                return "b2_origin=" .. tostring(b2_rect.l) .. "," .. tostring(b2_rect.b)
            end
            if not approx(b1_rect.w, 40, 0.1) or not approx(b1_rect.h, 40, 0.1) then
                return "b1_size=" .. tostring(b1_rect.w) .. "x" .. tostring(b1_rect.h)
            end
            if not approx(b2_rect.w, 40, 0.1) or not approx(b2_rect.h, 40, 0.1) then
                return "b2_size=" .. tostring(b2_rect.w) .. "x" .. tostring(b2_rect.h)
            end
            if not approx(b2_rect.b - b1_rect.b, 40) then
                return "primary_spell_vertical_spacing=" .. tostring(b2_rect.b - b1_rect.b)
            end
            if not approx(b1_rect.l, b2_rect.l) then
                return "primary_spell_horizontal_mismatch"
            end

            local s1_rect, s1_err = rect(SecondaryProfession1, "secondary1")
            if not s1_rect then return s1_err end
            local s2_rect, s2_err = rect(SecondaryProfession2, "secondary2")
            if not s2_rect then return s2_err end
            local s3_rect, s3_err = rect(SecondaryProfession3, "secondary3")
            if not s3_rect then return s3_err end

            if not approx(s1_rect.l, 96) then
                return "secondary1_origin=" .. tostring(s1_rect.l) .. "," .. tostring(s1_rect.b)
            end
            if not approx(s2_rect.l, 96) then
                return "secondary2_origin=" .. tostring(s2_rect.l) .. "," .. tostring(s2_rect.b)
            end
            if not approx(s3_rect.l, 96) then
                return "secondary3_origin=" .. tostring(s3_rect.l) .. "," .. tostring(s3_rect.b)
            end
            if not approx(s1_rect.w, 437, 0.1) or not approx(s1_rect.h, 46, 0.1) then
                return "secondary1_size=" .. tostring(s1_rect.w) .. "x" .. tostring(s1_rect.h)
            end
            if not approx(s2_rect.w, 437, 0.1) or not approx(s2_rect.h, 46, 0.1) then
                return "secondary2_size=" .. tostring(s2_rect.w) .. "x" .. tostring(s2_rect.h)
            end
            if not approx(s3_rect.w, 437, 0.1) or not approx(s3_rect.h, 46, 0.1) then
                return "secondary3_size=" .. tostring(s3_rect.w) .. "x" .. tostring(s3_rect.h)
            end
            if not approx(s1_rect.b - s2_rect.b, 57) then
                return "secondary1_to_2_vertical_delta=" .. tostring(s1_rect.b - s2_rect.b)
            end
            if not approx(s2_rect.b - s3_rect.b, 57) then
                return "secondary2_to_3_vertical_delta=" .. tostring(s2_rect.b - s3_rect.b)
            end
            if not has_point(SecondaryProfession2, "TOPLEFT", SecondaryProfession1, "BOTTOMLEFT", 0, -11, 0.1) then
                return "secondary2_anchor_mismatch"
            end
            if not has_point(SecondaryProfession3, "TOPLEFT", SecondaryProfession2, "BOTTOMLEFT", 0, -11, 0.1) then
                return "secondary3_anchor_mismatch"
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "professions tab layout should remain locked: {result}"
    );
}
