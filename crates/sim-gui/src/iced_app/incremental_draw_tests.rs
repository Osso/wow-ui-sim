//! After a change, the incremental picture and hit grid must equal a complete rebuild
//! of the same state. A difference is a missed redraw.

use super::test_support::*;
use super::*;
use iced::{Rectangle, Size};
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
    "BoundsBox:Hide(); BoundsChild:SetWidth(80); BoundsBox:ResizeToBoundsRect(); BoundsBox:Show()",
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

const PANEL_STEPS: &[&str] = &[
    "ToggleCharacter('PaperDollFrame')",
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
fn incremental_draw_of_stock_panels_equals_a_complete_draw() {
    let mut app = build_test_app(ScreenKind::Game);
    load_blizzard_game_ui_for_mouse_test(&app);
    assert_steps(&mut app, PANEL_STEPS);
}
