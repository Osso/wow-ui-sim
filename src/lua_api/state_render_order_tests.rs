use super::{Order, build_buckets, merge_into_buckets};
use crate::lua_api::WowLuaEnv;
use crate::widget::{DrawLayer, Frame, FrameStrata, WidgetRegistry, WidgetType};

fn add(
    widgets: &mut WidgetRegistry,
    id: u64,
    widget_type: WidgetType,
    parent: Option<u64>,
    level: i32,
) {
    widgets.register(Frame {
        id,
        widget_type,
        parent_id: parent,
        frame_level: level,
        visible: true,
        ..Default::default()
    });
    if let Some(parent) = parent {
        widgets.add_child(parent, id);
    }
}

fn frame(widgets: &mut WidgetRegistry, id: u64, parent: Option<u64>, level: i32) {
    add(widgets, id, WidgetType::Frame, parent, level);
}

fn region(widgets: &mut WidgetRegistry, id: u64, parent: u64, layer: DrawLayer) {
    add(widgets, id, WidgetType::Texture, Some(parent), 0);
    widgets.get_mut(id).unwrap().draw_layer = layer;
}

fn medium(widgets: &WidgetRegistry, listed: &[u64]) -> Vec<u64> {
    build_buckets(widgets, listed.to_vec(), Order::Draw).swap_remove(FrameStrata::Medium.as_index())
}

#[test]
fn a_higher_level_stays_above_across_subtrees_and_groups() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 0);
    frame(&mut widgets, 3, Some(2), 500);
    region(&mut widgets, 4, 3, DrawLayer::Artwork);
    frame(&mut widgets, 5, None, 1);
    widgets.get_mut(5).unwrap().flattens_render_layers = true;
    frame(&mut widgets, 6, None, 5);
    region(&mut widgets, 7, 6, DrawLayer::Overlay);

    assert_eq!(medium(&widgets, &[2, 3, 4, 5, 6, 7]), [2, 5, 6, 7, 3, 4]);
}

#[test]
fn regions_of_frames_at_one_level_mix_by_draw_layer() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    region(&mut widgets, 3, 2, DrawLayer::Overlay);
    frame(&mut widgets, 4, None, 1);
    region(&mut widgets, 5, 4, DrawLayer::Artwork);

    assert_eq!(medium(&widgets, &[2, 3, 4, 5]), [2, 4, 5, 3]);
}

#[test]
fn a_group_is_below_other_frames_at_an_equal_key() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    region(&mut widgets, 3, 2, DrawLayer::Background);
    frame(&mut widgets, 4, None, 1);
    widgets.get_mut(4).unwrap().clips_children = true;
    region(&mut widgets, 5, 4, DrawLayer::Overlay);

    assert_eq!(medium(&widgets, &[2, 3, 4, 5]), [4, 5, 2, 3]);
}

#[test]
fn editbox_text_is_between_its_artwork_and_overlay_regions() {
    let mut widgets = WidgetRegistry::default();
    add(&mut widgets, 2, WidgetType::EditBox, None, 1);
    region(&mut widgets, 3, 2, DrawLayer::Artwork);
    region(&mut widgets, 4, 2, DrawLayer::Overlay);

    assert_eq!(medium(&widgets, &[2, 3, 4]), [3, 2, 4]);
}

#[test]
fn tooltip_nineslice_at_the_tooltip_level_is_below_its_text() {
    let mut widgets = WidgetRegistry::default();
    add(&mut widgets, 2, WidgetType::GameTooltip, None, 1);
    frame(&mut widgets, 3, Some(2), 1);
    region(&mut widgets, 4, 3, DrawLayer::Border);
    add(&mut widgets, 5, WidgetType::FontString, Some(2), 0);

    assert_eq!(medium(&widgets, &[2, 3, 4, 5]), [3, 4, 2, 5]);
}

#[test]
fn a_member_of_another_strata_stays_in_the_bucket_of_its_group() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 0);
    widgets.get_mut(2).unwrap().toplevel = true;
    frame(&mut widgets, 3, Some(2), 1);
    widgets.get_mut(3).unwrap().frame_strata = FrameStrata::High;
    region(&mut widgets, 4, 3, DrawLayer::Artwork);
    frame(&mut widgets, 5, None, 10);

    assert_eq!(medium(&widgets, &[2, 3, 4, 5]), [2, 3, 4, 5]);
    assert_eq!(widgets.draw_strata(4), Some(FrameStrata::Medium));
}

#[test]
fn mouse_ties_go_to_the_deeper_frame_then_to_the_earlier_entry() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    frame(&mut widgets, 3, None, 1);
    frame(&mut widgets, 4, Some(3), 1);
    widgets.get_mut(2).unwrap().mouse_entry = 1;
    widgets.get_mut(3).unwrap().mouse_entry = 2;

    let list = build_buckets(&widgets, vec![2, 3, 4], Order::Mouse);
    assert_eq!(list[FrameStrata::Medium.as_index()], [3, 2, 4]);
}

#[test]
fn merged_ids_take_the_places_of_a_full_build() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    region(&mut widgets, 3, 2, DrawLayer::Overlay);
    frame(&mut widgets, 4, None, 1);
    region(&mut widgets, 5, 4, DrawLayer::Artwork);
    frame(&mut widgets, 6, Some(4), 2);
    let all = vec![2, 3, 4, 5, 6];

    let mut buckets = build_buckets(&widgets, vec![2, 3], Order::Draw);
    merge_into_buckets(&widgets, &mut buckets, vec![6, 4, 5], Order::Draw);

    assert_eq!(buckets, build_buckets(&widgets, all, Order::Draw));
}

#[test]
fn cooldown_parts_mix_with_the_regions_of_a_frame_at_its_level() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    add(&mut widgets, 4, WidgetType::Cooldown, Some(2), 1);
    // Created after the Cooldown, at the key of the swipe: still below it.
    region(&mut widgets, 3, 2, DrawLayer::Artwork);
    region(&mut widgets, 5, 2, DrawLayer::Artwork);
    widgets.get_mut(5).unwrap().draw_sub_layer = 1;
    region(&mut widgets, 6, 2, DrawLayer::Overlay);
    region(&mut widgets, 7, 4, DrawLayer::Overlay);
    add(&mut widgets, 9, WidgetType::FontString, Some(2), 0);
    add(&mut widgets, 8, WidgetType::FontString, Some(4), 0);
    for text in [8, 9] {
        widgets.get_mut(text).unwrap().draw_layer = DrawLayer::Overlay;
    }

    let order = medium(&widgets, &[2, 3, 4, 5, 6, 7, 8, 9]);

    assert_eq!(order, [2, 3, 4, 5, 6, 7, 9, 8]);
}

#[test]
fn a_later_created_region_is_above_an_earlier_one_of_its_layer() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    region(&mut widgets, 4, 2, DrawLayer::Artwork);
    region(&mut widgets, 3, 2, DrawLayer::Artwork);

    assert_eq!(medium(&widgets, &[2, 3, 4]), [2, 4, 3]);
}

#[test]
fn the_mouse_list_orders_a_very_deep_parent_chain_by_depth() {
    let mut widgets = WidgetRegistry::default();
    let ids: Vec<u64> = (2..20_002).collect();
    frame(&mut widgets, 2, None, 0);
    for &id in &ids[1..] {
        frame(&mut widgets, id, Some(id - 1), 0);
    }
    widgets.get_mut(2).unwrap().toplevel = true;
    widgets.get_mut(19_000).unwrap().clips_children = true;

    let list = build_buckets(&widgets, ids.clone(), Order::Mouse);

    assert_eq!(list[FrameStrata::Medium.as_index()], ids);
}

/// A group with a member of another strata, a plain panel above it and a second
/// group as a new parent. Each has a region.
fn grouped_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function panel(name, parent, level)
            local f = CreateFrame("Frame", name, parent)
            f:SetFrameLevel(level)
            f:SetSize(50, 50)
            f:SetPoint("TOPLEFT", UIParent)
            f:EnableMouse(true)
            f:CreateTexture():SetAllPoints()
            return f
        end
        local group = panel("ListGroup", UIParent, 2)
        group:SetFlattensRenderLayers(true)
        panel("ListMember", group, 4):SetFrameStrata("HIGH")
        panel("ListChild", group, 3)
        panel("ListLeaf", ListChild, 5)
        panel("ListPanel", UIParent, 10)
        panel("ListOther", UIParent, 1):SetToplevel(true)
    "#,
    )
    .unwrap();
    env
}

/// The draw and the mouse list as they are now, built where `script` dropped them.
fn lists(env: &WowLuaEnv) -> (Vec<Vec<u64>>, Vec<Vec<u64>>) {
    let mut state = env.state().borrow_mut();
    let draw = state.get_strata_buckets().cloned().unwrap();
    let mouse = state.mouse_order().1.to_vec();
    (draw, mouse)
}

/// Run `script` on built lists. They must equal a full build afterwards.
fn assert_matches_full_build(env: &WowLuaEnv, script: &str) {
    let before = lists(env);
    env.exec(script).unwrap();
    let after = lists(env);
    env.state().borrow_mut().invalidate_strata_buckets();
    assert_ne!(after, before, "{script} changes a list");
    assert_eq!(after, lists(env), "after {script}");
}

#[test]
fn lists_of_a_grouped_subtree_match_a_full_build_after_each_change() {
    let env = grouped_env();
    for script in [
        "ListChild:Hide()",
        "ListChild:Show()",
        "ListGroup:Hide()",
        "ListGroup:Show()",
        "ListChild:SetParent(ListOther)",
        "ListChild:SetParent(ListGroup)",
        "ListGroup:SetFrameStrata('HIGH')",
        "ListMember:SetFrameStrata('LOW')",
    ] {
        assert_matches_full_build(&env, script);
    }
}

#[test]
fn a_region_is_in_the_mouse_list_when_it_takes_the_mouse() {
    let env = grouped_env();
    env.exec("ListPanel:CreateTexture('ListTexture'):SetAllPoints()")
        .unwrap();
    let id = env.state().borrow().widgets.get_id_by_name("ListTexture");
    let id = id.unwrap();
    let (draw, mouse) = lists(&env);
    assert!(draw.iter().flatten().any(|&listed| listed == id));
    assert!(mouse.iter().flatten().all(|&listed| listed != id));

    assert_matches_full_build(&env, "ListTexture:EnableMouse(true)");

    let (_, mouse) = lists(&env);
    assert!(mouse.iter().flatten().any(|&listed| listed == id));
}

#[test]
fn a_raise_merges_into_the_built_lists() {
    let env = grouped_env();
    env.exec("ListGroup:SetToplevel(true) ListPanel:SetToplevel(true) ListPanel:Raise()")
        .unwrap();
    let _ = lists(&env);

    env.exec("ListGroup:Raise()").unwrap();

    let state = env.state().borrow();
    assert!(
        state.strata_buckets.is_some(),
        "a raise keeps the draw list"
    );
    assert!(
        state.mouse_buckets.is_some(),
        "a raise keeps the mouse list"
    );
    drop(state);
    let merged = lists(&env);
    env.state().borrow_mut().invalidate_strata_buckets();
    assert_eq!(merged, lists(&env));
}
