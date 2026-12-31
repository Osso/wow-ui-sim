//! The limits of docs/specs/editbox-text-position-selection.md (clean-room answer 629).

use super::env;

/// `Box(setter, value)` makes an EditBox with one limit. The link has 16 visible and
/// 12 invisible bytes.
const HELPERS: &str = r#"
    Link = "|Hitem:1|h[Worn Shortswor]|h"
    function Box(setter, value)
        local box = CreateFrame("EditBox", nil, UIParent)
        if setter then box[setter](box, value) end
        return box
    end
    function Check(box, expected)
        assert(box:GetText() == expected, box:GetText())
    end
"#;

fn run(script: &str) {
    let env = env();
    env.exec(HELPERS).expect("define the helpers");
    env.exec(script).expect("run the case");
}

#[test]
fn max_bytes_counts_the_end_byte() {
    run(r#"
        local box = Box("SetMaxBytes", 4)
        box:SetText("abcde")
        Check(box, "abc")
        box:SetText("aé猫")
        Check(box, "aé")
        for _, unlimited in ipairs({ 0, -1 }) do
            box = Box("SetMaxBytes", unlimited)
            box:SetText("abcde")
            Check(box, "abcde")
        end
    "#);
}

#[test]
fn the_visible_limit_does_not_count_markup() {
    run(r#"
        local box = Box("SetVisibleTextByteLimit", 16)
        box:SetText(Link .. "x")
        Check(box, Link)
        box = Box("SetVisibleTextByteLimit", 2)
        box:SetText("abcde")
        Check(box, "ab")
    "#);
}

#[test]
fn a_new_visible_limit_cuts_the_present_text() {
    run(r#"
        local box = Box()
        box:SetText("abcde")
        box:SetCursorPosition(5)
        box:SetVisibleTextByteLimit(2)
        Check(box, "ab")
        assert(box:GetCursorPosition() == 2)
    "#);
}

#[test]
fn a_cut_keeps_each_code_whole() {
    run(r#"
        local box = Box("SetMaxBytes", 12)
        box:SetText("ab|cffff0000red|r")
        Check(box, "ab")
        box = Box("SetMaxBytes", 14)
        box:SetText("ab|cffff0000red|r")
        Check(box, "ab|cffff0000r")
    "#);
}

#[test]
fn letters_count_markup_only_on_request() {
    run(r#"
        local box = Box("SetMaxLetters", 16)
        box:SetText(Link .. "x")
        Check(box, Link)
        box:SetCountInvisibleLetters(true)
        box:SetText("|cffff0000abcdefgh")
        Check(box, "|cffff0000abcdef")
    "#);
}

#[test]
fn insert_keeps_the_part_that_fits() {
    run(r#"
        local box = Box("SetMaxLetters", 5)
        local typed = {}
        box:SetScript("OnChar", function(_, letter) table.insert(typed, letter) end)
        box:SetText("abcd")
        box:SetCursorPosition(2)
        box:Insert("XYZ")
        Check(box, "abXcd")
        assert(table.concat(typed) == "X" and box:GetCursorPosition() == 3)
        box:Insert("Q")
        Check(box, "abXcd")
        box:HighlightText(0, 2)
        box:Insert("PQR")
        Check(box, "PQXcd")
    "#);
}

/// The limits of stock chat boxes: 255 visible and 1023 (Mists 255) invisible bytes.
#[test]
fn xml_sets_the_limit_of_invisible_bytes() {
    use wow_ui_sim::loader::load_addon;

    let addon = tempfile::tempdir().expect("create the add-on folder");
    let toc = addon.path().join("ByteLimits.toc");
    let interface = wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION;
    std::fs::write(&toc, format!("## Interface: {interface}\nByteLimits.xml\n")).expect("TOC");
    std::fs::write(
        addon.path().join("ByteLimits.xml"),
        r#"<Ui><EditBox name="MarkupLimited" parent="UIParent" invisibleBytes="12"/></Ui>"#,
    )
    .expect("XML");
    let env = env();
    env.exec(HELPERS).expect("define the helpers");
    load_addon(&env.loader_env(), &toc).expect("load the add-on");
    env.exec(
        r#"
        MarkupLimited:SetText("abcdefghijklmnopqrstuvwxyz")
        Check(MarkupLimited, "abcdefghijklmnopqrstuvwxyz")
        MarkupLimited:SetText(Link .. "more" .. Link)
        Check(MarkupLimited, Link .. "more")
        "#,
    )
    .expect("limit the markup");
}
