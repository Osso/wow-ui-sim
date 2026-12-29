//! Pointer input on links in FontStrings and MessageFrame lines.
use super::test_support::{build_test_app, rebuild_hittable_cache};
use super::*;
use iced::Point;
use wow_ui_sim::render::WowFontSystem;
use wow_ui_sim::screen::ScreenKind;

/// On the first link of the text at the TOPLEFT (20, -20) of UIParent.
const ON_LINK: Point = Point::new(23.0, 25.0);
/// Inside the owner, right of its text.
const BESIDE_LINK: Point = Point::new(300.0, 25.0);

/// `Below` is a button under everything that `lua` creates. `record(frame)`
/// logs the hyperlink scripts of a frame.
fn app_with(lua: &str) -> App {
    let mut app = build_test_app(ScreenKind::Login);
    app.font_system = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new_without_casc()));
    app.env
        .borrow()
        .set_font_system(std::rc::Rc::clone(&app.font_system));
    app.env.borrow().exec(SETUP_LUA).unwrap();
    app.env.borrow().exec(lua).unwrap();
    rebuild_hittable_cache(&app);
    app
}

const SETUP_LUA: &str = r#"
    calls = {}
    local function place(frame)
        frame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        frame:SetSize(300, 100)
    end
    function make(kind)
        local frame = CreateFrame(kind, nil, UIParent)
        place(frame)
        return frame
    end
    function linkText(owner)
        local text = owner:CreateFontString(nil, "OVERLAY")
        text:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        text:SetPoint("TOPLEFT")
        text:SetText("|Hitem:1|h[Item]|h plain")
        return text
    end
    function record(frame)
        for _, name in ipairs({"OnHyperlinkEnter", "OnHyperlinkClick", "OnHyperlinkLeave"}) do
            frame:SetScript(name, function(self, ...)
                calls[#calls + 1] = {name = name, self = self, ...}
            end)
        end
    end
    function times(name)
        local count = 0
        for _, call in ipairs(calls) do
            if call.name == name then count = count + 1 end
        end
        return count
    end
    -- Clicks on "item:1" with an empty text, as a cut link sends them.
    function cutClicks()
        local count = 0
        for _, call in ipairs(calls) do
            if call.name == "OnHyperlinkClick" and call[1] == "item:1" and call[2] == "" then
                count = count + 1
            end
        end
        return count
    end
    function log()
        local out = {}
        for _, call in ipairs(calls) do
            local part = call.name
            if call.name == "OnHyperlinkClick" then
                part = part .. " " .. call[1] .. " " .. call[3]
            elseif call.name == "OnHyperlinkEnter" then
                part = part .. " " .. call[1]
            end
            out[#out + 1] = part
        end
        return table.concat(out, ";")
    end
    Below = make("Button")
    Below:SetFrameLevel(0) -- the other frames have 1
    Below:RegisterForClicks("LeftButtonUp", "RightButtonUp")
    Below:SetScript("OnClick", function() calls[#calls + 1] = {name = "Below"} end)
"#;

fn click(app: &mut App, point: Point) {
    app.handle_mouse_down(point);
    app.handle_mouse_up(point);
}

fn log(app: &App) -> String {
    app.env.borrow().eval("return log()").unwrap()
}

fn holds(app: &App, condition: &str) -> bool {
    app.env
        .borrow()
        .eval(&format!("return {condition}"))
        .unwrap()
}

#[test]
fn a_link_in_a_child_font_string_takes_the_pointer_of_a_frame_without_mouse() {
    let mut app = app_with(
        r#"
        Owner = make("Frame")
        Owner:SetHyperlinksEnabled(true)
        record(Owner)
        Text = linkText(Owner)
    "#,
    );
    app.handle_mouse_move(ON_LINK);
    click(&mut app, ON_LINK);
    app.handle_mouse_down(ON_LINK);
    app.handle_right_mouse_down(ON_LINK);
    app.handle_right_mouse_up(ON_LINK);
    app.handle_mouse_up(ON_LINK);
    app.handle_mouse_move(BESIDE_LINK);
    click(&mut app, BESIDE_LINK);
    assert_eq!(
        log(&app),
        "OnHyperlinkEnter item:1;OnHyperlinkClick item:1 LeftButton;\
         OnHyperlinkClick item:1 RightButton;OnHyperlinkClick item:1 LeftButton;\
         OnHyperlinkLeave;Below"
    );
    assert!(holds(
        &app,
        "calls[1].self == Owner and calls[1][3] == Text \
         and math.abs(calls[1][4]) < 1.5 and math.abs(calls[1][5]) < 1.5",
    ));
}

// Answer 206 (3): the dots belong to a cut link, and its click has no text.
#[test]
fn a_link_that_the_dots_cut_includes_the_dots_and_sends_no_text() {
    let mut app = app_with(
        r#"
        Owner = make("Frame")
        Owner:SetHyperlinksEnabled(true)
        record(Owner)
        Text = linkText(Owner)
        Text:SetWordWrap(false)
        Text:SetText("[Ite...")
        local width = Text:GetStringWidth()
        Text:SetText("|Hitem:1|h[Item of the Northrend]|h")
        Text:SetWidth(width)
        DotsAt = 20 + width - 2
    "#,
    );
    click(&mut app, ON_LINK);
    let dots: f64 = app.env.borrow().eval("return DotsAt").unwrap();
    click(&mut app, Point::new(dots as f32, ON_LINK.y));
    assert!(
        holds(&app, "cutClicks() == 2 and times('Below') == 0"),
        "{}",
        log(&app)
    );
}

#[test]
fn a_click_needs_the_press_on_the_same_link() {
    let mut app = app_with(
        r#"
        Owner = make("Frame")
        Owner:SetHyperlinksEnabled(true)
        record(Owner)
        linkText(Owner)
    "#,
    );
    app.handle_mouse_down(BESIDE_LINK);
    app.handle_mouse_up(ON_LINK);
    app.handle_mouse_down(ON_LINK);
    app.handle_mouse_up(BESIDE_LINK);
    assert!(holds(&app, "not log():find('OnHyperlinkClick')"));
}

#[test]
fn a_higher_mouse_frame_covers_a_link() {
    let mut app = app_with(
        r#"
        Owner = make("Frame")
        Owner:SetHyperlinksEnabled(true)
        record(Owner)
        linkText(Owner)
        Cover = make("Frame")
        Cover:SetFrameStrata("HIGH")
        Cover:EnableMouse(true)
    "#,
    );
    app.handle_mouse_move(ON_LINK);
    click(&mut app, ON_LINK);
    assert_eq!(log(&app), "");
}

#[test]
fn a_propagating_frame_gives_its_link_to_the_parent() {
    let mut app = app_with(
        r#"
        Chat = make("Frame")
        Chat:SetHyperlinksEnabled(true)
        record(Chat)
        Lines = CreateFrame("Frame", nil, Chat)
        Lines:SetAllPoints()
        Lines:SetHyperlinkPropagateToParent(true)
        Text = linkText(Lines)
    "#,
    );
    app.handle_mouse_move(ON_LINK);
    click(&mut app, ON_LINK);
    assert_eq!(
        log(&app),
        "OnHyperlinkEnter item:1;OnHyperlinkClick item:1 LeftButton"
    );
    assert!(holds(&app, "calls[2].self == Chat and calls[2][4] == Text"));
}

/// Clicks and motion are separate channels: a frame above that takes only one
/// covers the link for that one only.
#[test]
fn a_higher_frame_covers_a_link_only_in_its_own_channel() {
    for (setter, expected) in [
        (
            "SetMouseClickEnabled(false)",
            "OnHyperlinkClick item:1 LeftButton",
        ),
        ("SetMouseMotionEnabled(false)", "OnHyperlinkEnter item:1"),
    ] {
        let mut app = app_with(&format!(
            r#"
            Owner = make("Frame")
            Owner:SetHyperlinksEnabled(true)
            record(Owner)
            linkText(Owner)
            Cover = make("Frame")
            Cover:SetFrameStrata("HIGH")
            Cover:EnableMouse(true)
            Cover:{setter}
        "#
        ));
        app.handle_mouse_move(ON_LINK);
        click(&mut app, ON_LINK);
        assert_eq!(log(&app), expected, "{setter}");
    }
}

#[test]
fn new_text_of_a_simple_html_frame_replaces_the_kept_layout() {
    let mut app = app_with(
        r#"
        Owner = make("SimpleHTML")
        Owner:SetFont("p", "Fonts\\FRIZQT__.TTF", 12, "")
        Owner:SetText("<html><body><p>|Hitem:1|h[Item]|h</p></body></html>")
        record(Owner)
    "#,
    );
    app.handle_mouse_move(ON_LINK);
    app.env
        .borrow()
        .exec(r#"Owner:SetText("<html><body><p>|Hitem:2|h[Item]|h</p></body></html>")"#)
        .unwrap();
    app.handle_mouse_move(Point::new(ON_LINK.x + 1.0, ON_LINK.y));
    assert_eq!(
        log(&app),
        "OnHyperlinkEnter item:1;OnHyperlinkLeave;OnHyperlinkEnter item:2"
    );
}

#[test]
fn a_link_of_a_simple_html_frame_without_mouse_is_clickable() {
    let mut app = app_with(
        r#"
        Owner = make("SimpleHTML")
        Owner:SetFont("p", "Fonts\\FRIZQT__.TTF", 12, "")
        Owner:SetText("<html><body><p>|Hitem:1|h[Item]|h</p></body></html>")
        record(Owner)
    "#,
    );
    assert!(holds(&app, "not Owner:IsMouseEnabled()"));
    app.handle_mouse_move(ON_LINK);
    click(&mut app, ON_LINK);
    app.handle_mouse_move(BESIDE_LINK);
    click(&mut app, BESIDE_LINK);
    assert_eq!(
        log(&app),
        "OnHyperlinkEnter item:1;OnHyperlinkClick item:1 LeftButton;\
         OnHyperlinkLeave;Below"
    );
}

// The Wrath MessageFrame shows a message only after an update tick.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_line_of_a_message_frame_has_links() {
    let mut app = app_with(
        r#"
        Messages = make("MessageFrame")
        Messages:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        Messages:SetJustifyH("LEFT")
        Messages:SetInsertMode("TOP")
        Messages:SetHyperlinksEnabled(true)
        record(Messages)
        Messages:AddMessage("|Hplayer:Ann|h[Ann]|h: hello")
    "#,
    );
    app.handle_mouse_move(ON_LINK);
    click(&mut app, ON_LINK);
    assert_eq!(
        log(&app),
        "OnHyperlinkEnter player:Ann;OnHyperlinkClick player:Ann LeftButton"
    );
    assert!(holds(
        &app,
        "calls[1].self == Messages and calls[1][3]:GetObjectType() == 'FontString' \
         and calls[1][3] == calls[2][4]",
    ));
}

/// The line on screen has the short word, so the link starts near the left edge.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_link_after_a_plural_code_is_where_the_word_ends() {
    let mut app = app_with(
        r#"
        Messages = make("MessageFrame")
        Messages:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        Messages:SetJustifyH("LEFT")
        Messages:SetInsertMode("TOP")
        Messages:SetHyperlinksEnabled(true)
        record(Messages)
        Messages:AddMessage("5 |4a long singular form:a; |Hplayer:Ann|h[Ann Ann Ann]|h")
    "#,
    );
    app.handle_mouse_move(Point::new(60.0, 25.0));
    assert_eq!(log(&app), "OnHyperlinkEnter player:Ann");
}

// The outline moves the drawn glyphs down, and the link rectangle keeps the pen position of the
// line (answer 216 c). THICKOUTLINE also makes each letter step 1 px wider (answer 214), so the
// link of six letters is 6 px wider. The text is on the left: an outline also adds room to the
// automatic width, which moves a centered line.
#[test]
fn an_outline_does_not_move_the_link_rectangle() {
    /// The letters of `[Item]`.
    const LETTERS: f64 = 6.0;
    let mut app = app_with(
        r#"
        Owner = make("Frame")
        Owner:SetHyperlinksEnabled(true)
        record(Owner)
        Text = linkText(Owner)
        Text:SetJustifyH("LEFT")
    "#,
    );
    let rects = ["", "OUTLINE", "THICKOUTLINE"].map(|flags| {
        let setup = format!(r#"calls = {{}}; Text:SetFont("Fonts\\FRIZQT__.TTF", 12, "{flags}")"#);
        app.env.borrow().exec(&setup).unwrap();
        rebuild_hittable_cache(&app);
        app.handle_mouse_move(ON_LINK);
        let rect: String = app
            .env
            .borrow()
            .eval("return table.concat({ select(4, unpack(calls[1])) }, ' ')")
            .unwrap();
        app.handle_mouse_move(BESIDE_LINK);
        rect
    });
    assert_eq!(rects[1], rects[0]);
    let numbers = |rect: &str| -> Vec<f64> {
        let numbers = rect.split(' ').map(|number| number.parse().unwrap());
        numbers.collect()
    };
    let (plain, thick) = (numbers(&rects[0]), numbers(&rects[2]));
    assert_eq!(thick, [plain[0], plain[1], plain[2] + LETTERS, plain[3]]);
}
