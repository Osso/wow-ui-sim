//! A geometry query resolves a dirty frame, also when only an ancestor or an
//! anchor target of it changed.

use wow_ui_sim::layout::{LayoutCache, compute_frame_rect_cached};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(classic_client_api)]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn directly_dirty_frame_resolves() {
    let env = env();
    // Create a frame, set its anchor and size (marks it dirty), then query its
    // rect.
    let (w, h): (f64, f64) = env
        .eval(
            r#"
        local f = CreateFrame("Frame", "FastPathFrame", UIParent)
        f:SetSize(200, 100)
        f:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 50, -30)
        return f:GetWidth(), f:GetHeight()
    "#,
        )
        .unwrap();
    assert!((w - 200.0).abs() < 0.01, "width should be 200, got {w}");
    assert!((h - 100.0).abs() < 0.01, "height should be 100, got {h}");
}

#[test]
fn inherited_dirty_ancestor_resolves_child() {
    let env = env();
    // Create parent + child. Dirty the parent, then query the child's rect.
    // The child inherits dirtiness from the parent and should still resolve.
    let (w, h): (f64, f64) = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "DirtyParent", UIParent)
        parent:SetSize(400, 300)
        parent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 0, 0)
        local child = CreateFrame("Frame", "DirtyChild", parent)
        child:SetSize(100, 50)
        child:SetPoint("CENTER", parent, "CENTER", 0, 0)
        -- Force initial layout resolution
        local _ = child:GetWidth()
        -- Now dirty the parent (simulates runtime anchor change)
        parent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 10, -10)
        -- Query child — should still return correct dimensions
        return child:GetWidth(), child:GetHeight()
    "#,
        )
        .unwrap();
    assert!(
        (w - 100.0).abs() < 0.01,
        "child width should be 100, got {w}"
    );
    assert!(
        (h - 50.0).abs() < 0.01,
        "child height should be 50, got {h}"
    );
}

#[test]
fn multiple_dirty_ancestors_resolve_correctly() {
    let env = env();
    // Chain: grandparent → parent → child. Dirty both grandparent and parent,
    // then query child's rect.
    let (w, h): (f64, f64) = env
        .eval(
            r#"
        local gp = CreateFrame("Frame", "DirtyGrandparent", UIParent)
        gp:SetSize(600, 400)
        gp:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 0, 0)
        local parent = CreateFrame("Frame", "DirtyParent2", gp)
        parent:SetSize(300, 200)
        parent:SetPoint("CENTER", gp, "CENTER", 0, 0)
        local child = CreateFrame("Frame", "DirtyChild2", parent)
        child:SetSize(80, 40)
        child:SetPoint("CENTER", parent, "CENTER", 0, 0)
        -- Force initial layout
        local _ = child:GetWidth()
        -- Dirty both ancestors
        gp:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        parent:SetPoint("CENTER", gp, "CENTER", 5, -5)
        -- Query child
        return child:GetWidth(), child:GetHeight()
    "#,
        )
        .unwrap();
    assert!((w - 80.0).abs() < 0.01, "child width should be 80, got {w}");
    assert!(
        (h - 40.0).abs() < 0.01,
        "child height should be 40, got {h}"
    );
}

const ANCHOR_DIAMOND: &str = r#"
    local function frame(point, relative, relativePoint)
        local child = CreateFrame('Frame', nil, UIParent)
        child:SetSize(20, 20)
        child:SetPoint(point, relative, relativePoint)
        return child
    end
    LaneLayoutRoot = frame('TOPLEFT', UIParent, 'TOPLEFT')
    local left = frame('TOPLEFT', LaneLayoutRoot, 'BOTTOMLEFT')
    local right = frame('TOPLEFT', LaneLayoutRoot, 'BOTTOMRIGHT')
    local span = frame('TOPLEFT', left, 'TOPLEFT')
    span:SetPoint('BOTTOMRIGHT', right, 'BOTTOMRIGHT')
    local tail = CreateFrame('Frame', 'LaneLayoutTail', UIParent)
    tail:SetSize(10, 10)
    tail:SetPoint('TOPLEFT', span, 'BOTTOMRIGHT')
"#;

#[test]
fn layout_refreshes_a_dependent_beyond_a_shared_anchor_target() {
    let env = env();
    env.exec(ANCHOR_DIAMOND).unwrap();
    let state = env.state();
    let id = state
        .borrow()
        .widgets
        .get_id_by_name("LaneLayoutTail")
        .unwrap();
    let resolve_tail = || {
        let mut state = state.borrow_mut();
        state.ensure_layout_rects();
        state.widgets.get(id).unwrap().layout_rect.unwrap()
    };
    let before = resolve_tail();
    env.exec("LaneLayoutRoot:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 60, -40)")
        .unwrap();
    let after = resolve_tail();
    assert_eq!((after.x - before.x, after.y - before.y), (60.0, 40.0));
}

#[test]
fn querying_resized_anchor_target_updates_dependent_siblings() {
    let env = env();
    let (title_bottom, description_top): (f64, f64) = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "DependentLayoutParent", UIParent)
        parent:SetSize(400, 300)
        parent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 0, 0)

        local title = CreateFrame("Frame", "DependentLayoutTitle", parent)
        title:SetSize(100, 10)
        title:SetPoint("TOPLEFT", parent, "TOPLEFT", 0, 0)

        local description = CreateFrame("Frame", "DependentLayoutDescription", parent)
        description:SetSize(100, 10)
        description:SetPoint("TOPLEFT", title, "BOTTOMLEFT", 0, -5)

        local _ = description:GetTop()
        title:SetHeight(40)

        return title:GetBottom(), description:GetTop()
    "#,
        )
        .unwrap();

    assert!(
        (description_top - (title_bottom - 5.0)).abs() < 0.01,
        "description should move with resized title: title bottom={title_bottom}, description top={description_top}"
    );

    let state = env.state();
    let state = state.borrow();
    let description_id = state
        .widgets
        .get_id_by_name("DependentLayoutDescription")
        .expect("description should exist");
    assert!(
        state
            .pending_hit_grid_changes
            .iter()
            .any(|&(id, became_visible)| id == description_id && became_visible),
        "hit grid should be queued for anchored dependent sibling"
    );
}

/// The number of shown regions, and those whose stored place differs in validity from a fresh layout: a mark was
/// missed. A mask is not drawn itself; its texture reads the rect of the mask.
fn compare_stored_places(env: &WowLuaEnv) -> (usize, Vec<String>) {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let (width, height) = (state.screen_width, state.screen_height);
    let widgets = &state.widgets;
    let mut cache = LayoutCache::default();
    let (mut compared, mut wrong) = (0, Vec::new());
    for id in widgets.iter_ids() {
        let frame = widgets.get(id).expect("listed region");
        if frame.is_mask || frame.effective_alpha <= 0.0 || !widgets.is_ancestor_visible(id) {
            continue;
        }
        compared += 1;
        let fresh = compute_frame_rect_cached(widgets, id, width, height, &mut cache);
        if frame.placed_rect().is_some() != fresh.rect_valid {
            wrong.push(format!(
                "{id} {:?} {:?} {:?} in {:?}: stored {:?}, valid {}, fresh {:?}",
                frame.widget_type,
                frame.name,
                frame.parent_key,
                frame.parent_id,
                frame.layout_rect,
                frame.laid_out_valid,
                fresh.rect,
            ));
        }
    }
    (compared, wrong)
}

fn assert_stored_places(env: &WowLuaEnv) {
    let (compared, wrong) = compare_stored_places(env);
    eprintln!("{compared} regions compared");
    assert!(compared > 0 && wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_new_button_texture_and_a_masked_texture_have_a_stored_place() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        LateButton = CreateFrame("Button", "LateButton", UIParent)
        LateButton:SetSize(40, 40)
        LateButton:SetPoint("CENTER")
        "#,
    )
    .unwrap();
    assert_stored_places(&env);
    env.exec(
        r#"
        LateButton:SetNormalTexture("Interface/Buttons/WHITE8X8")
        LateButton:GetNormalTexture():SetMask("Interface/Buttons/WHITE8X8")
        "#,
    )
    .unwrap();
    assert_stored_places(&env);
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let button = state.widgets.get_id_by_name("LateButton").unwrap();
    let texture = state.widgets.get(button).unwrap().children_keys["NormalTexture"];
    assert!(state.widgets.get(texture).unwrap().placed_rect().is_some());
}

prefork_full_ui_case! {
fn shown_regions_of_the_game_ui_have_the_place_of_a_fresh_layout(env: &WowLuaEnv) {
    assert_stored_places(env);
}
}

/// The whole game UI of a Classic client, where the prefork cases do not run.
#[cfg(classic_client_api)]
#[test]
fn shown_regions_of_classic_panels_have_the_place_of_a_fresh_layout() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    assert_stored_places(&env);
    for name in ["CharacterFrame", "FriendsFrame", "GameMenuFrame"] {
        env.exec(&OPEN_PANEL.replace("PANEL", name)).expect(name);
        let shown: bool = env.eval(&format!("return {name}:IsVisible()")).unwrap();
        assert!(shown, "{name} opens");
        assert_stored_places(&env);
        env.exec(&CLOSE_PANEL.replace("PANEL", name)).expect(name);
        assert_stored_places(&env);
    }
}

/// Loads the add-ons of one part and names its panels: the new ones and a part of the others.
const PANELS_OF_PART: &str = r#"
    local part, parts = PART, PARTS
    local load = C_AddOns and C_AddOns.LoadAddOn or LoadAddOn
    local before = {}
    for name in pairs(UIPanelWindows) do before[name] = _G[name] ~= nil end
    for index, addon in ipairs({
        "Blizzard_Professions", "Blizzard_PlayerSpells", "Blizzard_Collections",
        "Blizzard_EncounterJournal", "Blizzard_AchievementUI", "Blizzard_AuctionHouseUI",
        "Blizzard_GuildBankUI", "Blizzard_InspectUI", "Blizzard_ItemSocketingUI",
        "Blizzard_MacroUI", "Blizzard_TrainerUI", "Blizzard_Calendar", "Blizzard_Communities",
        "Blizzard_WeeklyRewards", "Blizzard_GenericTraitUI", "Blizzard_ChallengesUI",
        "Blizzard_FlightMap", "Blizzard_BlackMarketUI", "Blizzard_ArchaeologyUI",
        "Blizzard_ItemUpgradeUI", "Blizzard_Transmog", "Blizzard_HousingDashboard",
        "Blizzard_ProfessionsBook", "Blizzard_ProfessionsCustomerOrders",
    }) do
        if index % parts == part then pcall(load, addon) end
    end
    local names = {}
    for name in pairs(UIPanelWindows) do names[#names + 1] = name end
    table.sort(names)
    local mine = {}
    for index, name in ipairs(names) do
        local panel = _G[name]
        if type(panel) == "table" and panel.Show and (not before[name] or index % parts == part) then
            mine[#mine + 1] = name
        end
    end
    return table.concat(mine, " ")
"#;

/// Without data some panels refuse to open. They are shown all the same, for their regions.
const OPEN_PANEL: &str = r#"
    pcall(ShowUIPanel, PANEL)
    if not PANEL:IsShown() then pcall(PANEL.Show, PANEL) end
"#;

const CLOSE_PANEL: &str = "pcall(HideUIPanel, PANEL) pcall(PANEL.Hide, PANEL)";

fn assert_places_of_panels(env: &WowLuaEnv, part: usize) {
    let list = PANELS_OF_PART.replace("PARTS", "6");
    let names: String = env
        .eval(&list.replace("PART", &part.to_string()))
        .expect("panel names");
    assert!(!names.is_empty());
    let (mut opened, mut wrong) = (0, Vec::new());
    for name in names.split(' ') {
        for (step, script) in [("open", OPEN_PANEL), ("closed", CLOSE_PANEL)] {
            env.exec(&script.replace("PANEL", name)).expect(name);
            let shown: bool = env.eval(&format!("return {name}:IsVisible()")).expect(name);
            opened += usize::from(step == "open" && shown);
            let (compared, found) = compare_stored_places(env);
            eprintln!("part {part}: {name} {step}, visible {shown}, {compared} regions compared");
            wrong.extend(found.iter().map(|line| format!("{name} {step}: {line}")));
        }
    }
    assert!(opened > 0, "no panel of part {part} opened: {names}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_1(env: &WowLuaEnv) {
    assert_places_of_panels(env, 0);
}
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_2(env: &WowLuaEnv) {
    assert_places_of_panels(env, 1);
}
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_3(env: &WowLuaEnv) {
    assert_places_of_panels(env, 2);
}
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_4(env: &WowLuaEnv) {
    assert_places_of_panels(env, 3);
}
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_5(env: &WowLuaEnv) {
    assert_places_of_panels(env, 4);
}
}

prefork_full_ui_case! {
fn shown_regions_of_panels_have_the_place_of_a_fresh_layout_6(env: &WowLuaEnv) {
    assert_places_of_panels(env, 5);
}
}
