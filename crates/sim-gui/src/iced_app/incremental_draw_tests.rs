//! After a change, the incremental picture and hit grid must equal a complete rebuild
//! of the same state. A difference is a missed redraw.

use super::test_support::*;
use super::*;
use iced::{Point, Rectangle, Size};
use rustc_hash::FxHashMap;
use wow_ui_sim::screen::ScreenKind;

const SCREEN: Size = Size::new(800.0, 600.0);

/// A target with a direct and an indirect dependent; each draws and takes the mouse.
const CHAIN: &str = r#"
    local function button(name, parent)
        local frame = CreateFrame("Button", name, parent)
        frame:SetSize(60, 30)
        frame:EnableMouse(true)
        local fill = frame:CreateTexture(nil, "ARTWORK")
        fill:SetAllPoints()
        fill:SetColorTexture(1, 0, 0, 1)
        return frame
    end
    ChainParent = CreateFrame("Frame", "ChainParent", UIParent)
    ChainParent:SetSize(200, 200)
    ChainParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
    ChainTarget = button("ChainTarget", ChainParent)
    ChainTarget:SetPoint("TOPLEFT", ChainParent, "TOPLEFT", 10, -10)
    ChainNear = button("ChainNear", UIParent)
    ChainNear:SetPoint("LEFT", ChainTarget, "RIGHT", 5, 0)
    ChainFar = button("ChainFar", UIParent)
    ChainFar:SetFrameStrata("HIGH")
    ChainFar:SetPoint("TOP", ChainNear, "BOTTOM", 0, -5)
"#;

const CHAIN_STEPS: &[&str] = &[
    "ChainTarget:SetPoint('TOPLEFT', ChainParent, 'TOPLEFT', 40, -30)",
    "ChainTarget:SetWidth(90)",
    "ChainTarget:ClearAllPoints(); ChainTarget:SetPoint('TOPLEFT', ChainParent, 'TOPLEFT', 40, -30)",
    "ChainTarget:SetWidth(120); ChainNear:GetRect(); ChainTarget:SetWidth(90)",
    "ChainParent:SetScale(1.5)",
    "ChainTarget:Hide()",
    "ChainTarget:SetWidth(50)",
    "ChainParent:Hide()",
    "ChainParent:SetScale(1); ChainTarget:SetHeight(70)",
    "ChainParent:Show(); ChainTarget:Show()",
    "ChainTarget:ClearAllPoints()",
    "ChainTarget:SetPoint('TOPLEFT', ChainParent, 'TOPLEFT', 0, 0)",
    "ChainNear:Hide()",
    "ChainTarget:SetWidth(75)",
    "ChainNear:Show()",
];

/// The cases of `tests/heartbeat_layout_geometry.rs`: a line to a hidden target, a
/// highlight region and `ResizeToBoundsRect`.
const REGIONS: &str = r#"
    LineTarget = CreateFrame("Frame", "LineTarget", UIParent)
    LineTarget:SetSize(100, 20)
    LineTarget:SetPoint("LEFT", UIParent, "LEFT", 50, -200)
    local line = UIParent:CreateLine(nil, "OVERLAY")
    line:SetColorTexture(0, 1, 0, 1)
    line:SetStartPoint("RIGHT", LineTarget, 0, 0)
    line:SetEndPoint("BOTTOMRIGHT", UIParent, -50, 50)
    line:SetThickness(2)
    HighlightButton = CreateFrame("Button", "HighlightButton", UIParent)
    HighlightButton:SetSize(100, 40)
    HighlightButton:SetPoint("CENTER")
    HighlightButton:SetHighlightTexture("Interface\\Buttons\\ButtonHilight-Square")
    HighlightRegion = HighlightButton:GetHighlightTexture()
    HighlightButton:LockHighlight()
    BoundsBox = CreateFrame("Button", "BoundsBox", UIParent)
    BoundsBox:SetSize(100, 100)
    BoundsBox:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 10, -10)
    BoundsChild = CreateFrame("Frame", nil, BoundsBox)
    BoundsChild:SetSize(40, 20)
    BoundsChild:SetPoint("TOPLEFT")
    local fill = BoundsBox:CreateTexture()
    fill:SetAllPoints()
    fill:SetColorTexture(0, 0, 1, 1)
"#;

const REGION_STEPS: &[&str] = &[
    "LineTarget:Hide()",
    "LineTarget:SetWidth(200)",
    "HighlightRegion:ClearAllPoints(); HighlightRegion:SetPoint('CENTER'); HighlightRegion:SetSize(40, 20)",
    "HighlightRegion:SetWidth(80)",
    "BoundsBox:Hide(); BoundsChild:SetWidth(80); \
     if BoundsBox.ResizeToBoundsRect then BoundsBox:ResizeToBoundsRect() else BoundsBox:SetWidth(80) end; \
     BoundsBox:Show()",
];

/// Three textures that overlap in one layer of one frame, and a mask.
const REGION_ORDER: &str = r#"
    OrderOwner = CreateFrame("Frame", "OrderOwner", UIParent)
    OrderOwner:SetSize(100, 100)
    OrderOwner:SetPoint("CENTER")
    local function fill(name, red, green, blue)
        local texture = OrderOwner:CreateTexture(name, "ARTWORK")
        texture:SetAllPoints()
        texture:SetColorTexture(red, green, blue, 1)
    end
    fill("OrderLow", 1, 0, 0)
    fill("OrderMiddle", 0, 1, 0)
    fill("OrderHigh", 0, 0, 1)
    OrderMask = OrderOwner:CreateMaskTexture()
    OrderMask:SetAllPoints()
    OrderMask:SetTexture("Interface\\Buttons\\WHITE8X8")
"#;

const REGION_ORDER_STEPS: &[&str] = &[
    "OrderLow:Hide(); OrderLow:Show()",
    "OrderOwner:Hide(); OrderOwner:Show()",
    "OrderMiddle:SetDrawLayer('OVERLAY'); OrderMiddle:SetDrawLayer('ARTWORK')",
    "OrderLow:SetParent(UIParent); OrderLow:SetParent(OrderOwner)",
    "OrderHigh:AddMaskTexture(OrderMask)",
    "OrderHigh:RemoveMaskTexture(OrderMask)",
];

/// Two frames on one draw key that overlap, each with a texture.
const FRAME_ORDER: &str = r#"
    OrderParent = CreateFrame("Frame", nil, UIParent)
    OrderParent:SetSize(100, 100)
    OrderParent:SetPoint("CENTER")
    OrderOther = CreateFrame("Frame", nil, UIParent)
    local function panel(name, red, green)
        local frame = CreateFrame("Frame", name, OrderParent)
        frame:SetSize(100, 100)
        frame:SetPoint("CENTER", UIParent)
        local texture = frame:CreateTexture()
        texture:SetAllPoints()
        texture:SetColorTexture(red, green, 0, 1)
    end
    panel("OrderFirst", 1, 0)
    panel("OrderSecond", 0, 1)
"#;

const FRAME_ORDER_STEPS: &[&str] = &[
    "OrderFirst:Hide(); OrderFirst:Show()",
    "OrderParent:Hide(); OrderParent:Show()",
    "OrderParent:SetFlattensRenderLayers(true)",
    "OrderFirst:SetParent(OrderOther); OrderFirst:SetParent(OrderParent)",
];

/// `Target` can lose its point. `Near` and its fill stand on it, `Other` with a root of
/// its own, `Far` in another strata on a child of it. All keep their numbers: a frame
/// without a point is computed at the corner of its parent, where the point puts it.
const VALIDITY: &str = r#"
    local function button(name, parent, target, x, ...)
        local frame = CreateFrame("Button", name, parent)
        frame:SetSize(40, 30)
        frame:SetPoint("TOPLEFT", target, "TOPLEFT", x, 0)
        frame:EnableMouse(true)
        local fill = frame:CreateTexture()
        fill:SetAllPoints()
        fill:SetColorTexture(...)
        return frame
    end
    Target = CreateFrame("Frame", nil, UIParent)
    Target:SetSize(20, 20)
    Target:SetPoint("TOPLEFT")
    TargetChild = CreateFrame("Frame", nil, Target)
    TargetChild:SetSize(10, 10)
    TargetChild:SetPoint("TOPLEFT")
    button("Near", UIParent, Target, 100, 1, 0, 0)
    button("Other", nil, Target, 200, 0, 1, 0)
    button("Far", UIParent, TargetChild, 300, 0, 0, 1)
    Far:SetFrameStrata("HIGH")
"#;

const STANDING_ON_TARGET: [(&str, Point, [f32; 4]); 3] = [
    ("Near", Point::new(120.0, 15.0), [1.0, 0.0, 0.0, 1.0]),
    ("Other", Point::new(220.0, 15.0), [0.0, 1.0, 0.0, 1.0]),
    ("Far", Point::new(320.0, 15.0), [0.0, 0.0, 1.0, 1.0]),
];

const LOSE: &str = "Target:ClearAllPoints()";
const RETURN: &str = "Target:SetPoint('TOPLEFT')";

/// Each way in which the loss or the return reaches the regions that stand on it.
const VALIDITY_STEPS: &[&str] = &[
    LOSE,
    RETURN,
    "Target:ClearAllPoints(); Target:GetRect()",
    "Target:SetPoint('TOPLEFT'); Target:GetRect(); Near:GetRect()",
    "Target:ClearAllPoints(); Near:GetRect(); Far:GetRect()",
    "Target:SetPoint('TOPLEFT'); Far:GetRect()",
    LOSE,
    "Target:Hide(); Target:SetPoint('TOPLEFT')",
    "Target:ClearAllPoints(); Target:Show()",
    RETURN,
];

/// The clipping frame clips a region of its own, a child and the region of the child.
/// They stand on UIParent, so only the clip changes.
const VALIDITY_CLIP: &str = r#"
    Target = CreateFrame("Frame", nil, UIParent)
    Target:SetSize(400, 200)
    Target:SetPoint("TOPLEFT")
    Target:SetClipsChildren(true)
    local own = Target:CreateTexture()
    own:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 10, -10)
    own:SetSize(30, 30)
    own:SetColorTexture(0, 1, 0, 1)
    local child = CreateFrame("Button", nil, Target)
    child:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 60, -10)
    child:SetSize(30, 30)
    child:EnableMouse(true)
    local fill = child:CreateTexture()
    fill:SetAllPoints()
    fill:SetColorTexture(0, 0, 1, 1)
"#;

/// The clipped child draws in another strata than the clip, which holds no other region.
const CLIP_OF_ANOTHER_STRATA: &str = r#"
    Target = CreateFrame("Frame", nil, UIParent)
    Target:SetSize(400, 200)
    Target:SetPoint("TOPLEFT")
    Target:SetClipsChildren(true)
    local child = CreateFrame("Button", nil, Target)
    child:SetFrameStrata("HIGH")
    child:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 60, -10)
    child:SetSize(30, 30)
    child:EnableMouse(true)
    local fill = child:CreateTexture()
    fill:SetAllPoints()
    fill:SetColorTexture(0, 0, 1, 1)
"#;

const PANEL_STEPS: &[&str] = &[
    "ToggleCharacter('PaperDollFrame'); assert(CharacterFrame:IsVisible())",
    "GameMenuFrame:Show()",
    "GameMenuFrame:SetScale(0.7)",
    "CharacterFrame:SetScale(0.8)",
    "CharacterFrame:SetWidth(CharacterFrame:GetWidth() + 20)",
    r#"
    local points = {}
    for index = 1, CharacterFrame:GetNumPoints() do
        points[index] = { CharacterFrame:GetPoint(index) }
    end
    CharacterFrame:ClearAllPoints()
    for _, point in ipairs(points) do CharacterFrame:SetPoint(unpack(point)) end
    "#,
    "HideUIPanel(CharacterFrame)",
    "GameMenuFrame:Hide()",
    "ToggleCharacter('PaperDollFrame')",
];

#[derive(PartialEq)]
struct Drawn {
    /// One line for each vertex, index list and texture request of each stratum.
    strata: Vec<Vec<String>>,
    cells: Vec<Vec<u64>>,
    rects: FxHashMap<u64, Rectangle>,
}

fn drawn(app: &App) -> Drawn {
    let strata = app.cached_strata_quads.borrow();
    let lines = strata.iter().map(|batch| {
        let Some(batch) = batch else {
            return Vec::new();
        };
        let vertices = batch.vertices.iter().map(|vertex| format!("{vertex:?}"));
        let textures = batch.texture_requests.iter();
        let requests = textures.chain(&batch.mask_texture_requests).map(|request| {
            let (start, count) = (request.vertex_start, request.vertex_count);
            format!("{} {start} {count}", request.path)
        });
        let indices = std::iter::once(format!("{:?}", batch.indices));
        vertices.chain(requests).chain(indices).collect()
    });
    let strata = lines.collect();
    let grid = app.cached_hittable.borrow();
    let (cells, rects) = grid.as_ref().expect("a draw makes the hit grid").contents();
    Drawn {
        strata,
        cells,
        rects,
    }
}

/// One tick and one draw of the running program.
fn draw_changes(app: &mut App) -> Drawn {
    let (dirty, _) = app.collect_tick_dirty();
    app.mark_strata_dirty(dirty);
    app.get_or_rebuild_quads(SCREEN);
    app.apply_hit_grid_changes();
    drawn(app)
}

/// Draw the same state without the caches.
fn draw_all(app: &App) -> Drawn {
    *app.cached_quads.borrow_mut() = None;
    app.get_or_rebuild_quads(SCREEN);
    drawn(app)
}

/// The first difference between the two draws, if there is one.
fn difference(incremental: &Drawn, complete: &Drawn) -> Option<String> {
    for (stratum, (old, new)) in incremental.strata.iter().zip(&complete.strata).enumerate() {
        if let Some(first) = old.iter().zip(new).find(|(old, new)| old != new) {
            return Some(format!("stratum {stratum}: {first:?}"));
        }
        if old.len() != new.len() {
            return Some(format!(
                "stratum {stratum}: {} lines, not {}",
                old.len(),
                new.len()
            ));
        }
    }
    let rects = &incremental.rects;
    if let Some(moved) = complete
        .rects
        .iter()
        .find(|(id, rect)| rects.get(id) != Some(rect))
    {
        return Some(format!("hit rectangle {moved:?}"));
    }
    if rects.len() != complete.rects.len() {
        return Some(format!(
            "{} hit frames, not {}",
            rects.len(),
            complete.rects.len()
        ));
    }
    (incremental.cells != complete.cells).then(|| "hit order".to_string())
}

/// Each step starts from a complete draw and must equal a complete rebuild. The
/// steps must change the picture. The message lists every step that differs.
/// The clock stands still, so that two draws of one state have the same fades.
fn assert_steps(app: &mut App, steps: &[&str]) {
    app.env
        .borrow()
        .exec("A_Admin.SetManualClock(100)")
        .expect("stop the clock");
    draw_changes(app);
    let mut previous = draw_all(app);
    let mut changed = 0;
    let mut differences = Vec::new();
    for step in steps {
        app.env.borrow().exec(step).expect(step);
        let incremental = draw_changes(app);
        let complete = draw_all(app);
        if let Some(found) = difference(&incremental, &complete) {
            differences.push(format!("after {step}: {found}"));
        }
        changed += usize::from(complete != previous);
        previous = complete;
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    assert!(
        changed > steps.len() / 2,
        "only {changed} steps changed the picture"
    );
}

#[test]
fn incremental_draw_of_an_anchor_chain_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env.borrow().exec(CHAIN).expect("create the chain");
    assert_steps(&mut app, CHAIN_STEPS);
}

#[test]
fn incremental_draw_of_special_regions_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env.borrow().exec(REGIONS).expect("create the regions");
    assert_steps(&mut app, REGION_STEPS);
}

#[test]
fn incremental_draw_of_a_new_region_order_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(REGION_ORDER)
        .expect("create the regions");
    assert_steps(&mut app, REGION_ORDER_STEPS);
}

#[test]
fn incremental_draw_of_a_new_frame_order_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(FRAME_ORDER)
        .expect("create the frames");
    assert_steps(&mut app, FRAME_ORDER_STEPS);
}

#[test]
fn incremental_draw_of_stock_panels_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    load_blizzard_game_ui_for_mouse_test(&app);
    assert_steps(&mut app, PANEL_STEPS);
}

#[test]
fn incremental_draw_of_a_lost_and_regained_place_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env.borrow().exec(VALIDITY).expect("create the frames");
    assert_steps(&mut app, VALIDITY_STEPS);
}

#[test]
fn incremental_draw_under_a_clip_that_loses_its_place_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(VALIDITY_CLIP)
        .expect("create the frames");
    assert_steps(&mut app, &[LOSE, RETURN, LOSE, RETURN]);
}

fn assert_steps_of_a_clip_of_another_strata(steps: &[&str]) {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(CLIP_OF_ANOTHER_STRATA)
        .expect("create the frames");
    assert_steps(&mut app, steps);
}

#[test]
fn incremental_draw_of_a_child_in_another_strata_than_its_resized_clip_equals_a_complete_draw() {
    assert_steps_of_a_clip_of_another_strata(&[
        "Target:SetWidth(75)",
        "Target:SetWidth(40)",
        "Target:SetWidth(400)",
    ]);
}

#[test]
fn incremental_draw_of_a_child_in_another_strata_than_its_lost_clip_equals_a_complete_draw() {
    assert_steps_of_a_clip_of_another_strata(&[LOSE, RETURN, LOSE, RETURN]);
}

/// A complete draw does not lay out again, so this names what must be there.
#[test]
fn what_stands_on_a_frame_goes_and_returns_with_its_place() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env.borrow().exec(VALIDITY).expect("create the frames");
    draw_changes(&mut app);
    assert_drawn_and_hit(&app, true, "at first");
    for step in VALIDITY_STEPS {
        app.env.borrow().exec(step).expect(step);
        draw_changes(&mut app);
        assert_drawn_and_hit(&app, !step.contains("ClearAllPoints"), step);
    }
}

fn draws_color(app: &App, color: [f32; 4]) -> bool {
    let strata = app.cached_strata_quads.borrow();
    let mut vertices = strata.iter().flatten().flat_map(|batch| &batch.vertices);
    vertices.any(|vertex| vertex.color == color)
}

fn assert_drawn_and_hit(app: &App, expected: bool, step: &str) {
    for (name, point, color) in STANDING_ON_TARGET {
        let id = app
            .env
            .borrow()
            .state()
            .borrow()
            .widgets
            .get_id_by_name(name);
        let is_drawn = draws_color(app, color);
        assert_eq!(is_drawn, expected, "{name} drawn after {step}");
        let is_hit = app.hit_test(point) == id;
        assert_eq!(is_hit, expected, "{name} hit after {step}");
    }
}
