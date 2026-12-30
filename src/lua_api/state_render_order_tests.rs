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

    assert_eq!(medium(&widgets, &[2, 3, 4, 5]), [4, 2, 5, 3]);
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

    // The Cooldown entered the draw list after its parent: at one key its parts are below.
    assert_eq!(order, [2, 3, 4, 5, 7, 6, 8, 9]);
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

/// Three textures of one frame in one layer, created in the order Low, Middle, High.
fn overlapping_regions() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        OrderOwner = CreateFrame("Frame", nil, UIParent)
        OrderOther = CreateFrame("Frame", nil, UIParent)
        for _, name in ipairs({ "Low", "Middle", "High" }) do
            OrderOwner:CreateTexture("Order" .. name, "ARTWORK"):SetAllPoints()
        end
    "#,
    )
    .unwrap();
    env
}

/// Run `script` on the built draw list and return the three textures, bottom first.
fn drawn_after(env: &WowLuaEnv, script: &str) -> Vec<&'static str> {
    named_after(env, script, ["OrderLow", "OrderMiddle", "OrderHigh"])
}

/// Run `script` on the built draw list and return the textures `names`, bottom first.
fn named_after<const N: usize>(
    env: &WowLuaEnv,
    script: &str,
    names: [&'static str; N],
) -> Vec<&'static str> {
    lists(env);
    env.exec(script).unwrap();
    let (draw, _) = lists(env);
    let state = env.state().borrow();
    let ids = names.map(|name| state.widgets.get_id_by_name(name).unwrap());
    draw.iter()
        .flatten()
        .filter_map(|id| ids.iter().position(|named| named == id))
        .map(|place| names[place])
        .collect()
}

const ATTACHED: [&str; 3] = ["OrderLow", "OrderMiddle", "OrderHigh"];
const LOW_ON_TOP: [&str; 3] = ["OrderMiddle", "OrderHigh", "OrderLow"];

#[test]
fn a_region_that_is_shown_again_is_on_top_of_its_layer() {
    let env = overlapping_regions();
    assert_eq!(drawn_after(&env, ""), ATTACHED);
    assert_eq!(drawn_after(&env, "OrderLow:Hide()"), ATTACHED[1..]);
    assert_eq!(drawn_after(&env, "OrderLow:Show()"), LOW_ON_TOP);
}

#[test]
fn a_change_that_shows_nothing_keeps_the_place_of_a_region() {
    let env = overlapping_regions();
    for script in [
        "OrderLow:Show()",
        "OrderLow:SetTexture('Interface\\\\Buttons\\\\UI-Quickslot2')",
        "OrderLow:SetColorTexture(1, 0, 0)",
        "OrderLow:SetPoint('TOPLEFT', 5, 0)",
        "OrderLow:SetParent(OrderOwner)",
        "OrderLow:SetDrawLayer('ARTWORK', 0)",
    ] {
        assert_eq!(drawn_after(&env, script), ATTACHED, "{script}");
    }
}

#[test]
fn a_frame_that_is_shown_again_draws_its_regions_in_attach_order() {
    let env = overlapping_regions();
    for owner in ["OrderOwner", "UIParent"] {
        assert_eq!(
            drawn_after(&env, "OrderLow:Hide() OrderLow:Show()"),
            LOW_ON_TOP
        );
        let script = format!("{owner}:Hide() {owner}:Show()");
        assert_eq!(drawn_after(&env, &script), ATTACHED, "{script}");
    }
    let shown_while_hidden = "OrderOwner:Hide() OrderLow:Hide() OrderLow:Show() OrderOwner:Show()";
    assert_eq!(drawn_after(&env, shown_while_hidden), ATTACHED);
}

#[test]
fn a_frame_that_leaves_a_roleset_filter_draws_its_regions_in_attach_order() {
    let env = overlapping_regions();
    drawn_after(&env, "OrderLow:Hide() OrderLow:Show()");
    let owner = env.state().borrow().widgets.get_id_by_name("OrderLow");
    let owner = owner.and_then(|low| env.state().borrow().widgets.get(low)?.parent_id);
    for filtered in [true, false] {
        let mut state = env.state().borrow_mut();
        state.set_frame_roleset_filtered(owner.unwrap(), filtered);
    }
    assert_eq!(drawn_after(&env, ""), ATTACHED);
}

#[test]
fn a_new_draw_layer_puts_only_a_shown_region_at_the_end() {
    let env = overlapping_regions();
    let there_and_back = "OrderLow:SetDrawLayer('OVERLAY') OrderLow:SetDrawLayer('ARTWORK')";
    assert_eq!(drawn_after(&env, there_and_back), LOW_ON_TOP);

    // The hidden region stores the value; the show of its frame uses the attach order.
    let hidden = format!("OrderOwner:Hide() OrderLow:Hide() {there_and_back}");
    drawn_after(&env, &hidden);
    let shown = "OrderLow:Show() OrderOwner:Show()";
    assert_eq!(drawn_after(&env, shown), ATTACHED);
}

#[test]
fn a_region_with_a_new_parent_is_at_the_end_of_the_attach_order() {
    let env = overlapping_regions();
    let there_and_back = "OrderLow:SetParent(OrderOther) OrderLow:SetParent(OrderOwner)";
    assert_eq!(drawn_after(&env, there_and_back), LOW_ON_TOP);
    let shown_again = "OrderOwner:Hide() OrderOwner:Show()";
    assert_eq!(drawn_after(&env, shown_again), LOW_ON_TOP);
}

/// A pool gives its objects in any order; the order of the calls gives the picture.
#[test]
fn pooled_regions_draw_in_the_order_in_which_they_were_shown() {
    let env = overlapping_regions();
    for objects in [ATTACHED, ["OrderHigh", "OrderLow", "OrderMiddle"]] {
        let hide = objects.map(|name| format!("{name}:Hide()")).join(" ");
        let show = objects.map(|name| format!("{name}:Show()")).join(" ");
        assert_eq!(drawn_after(&env, &format!("{hide} {show}")), objects);
    }
}

#[test]
fn lists_match_a_full_build_after_each_change_of_the_region_order() {
    let env = overlapping_regions();
    for script in [
        "OrderLow:Hide()",
        "OrderLow:Show()",
        "OrderMiddle:Hide() OrderMiddle:Show()",
        "OrderOwner:Hide() OrderOwner:Show()",
        "OrderLow:SetDrawLayer('OVERLAY')",
        "OrderMiddle:SetParent(OrderOther)",
    ] {
        assert_matches_full_build(&env, script);
    }
}

#[test]
fn a_texture_with_more_masks_is_above_the_others_of_its_layer() {
    let env = overlapping_regions();
    env.exec("OrderMask = OrderOwner:CreateMaskTexture()")
        .unwrap();
    let add = "OrderLow:AddMaskTexture(OrderMask)";
    assert_eq!(drawn_after(&env, add), LOW_ON_TOP);
    let show_other = "OrderMiddle:Hide() OrderMiddle:Show()";
    let above_later_show = ["OrderHigh", "OrderMiddle", "OrderLow"];
    assert_eq!(drawn_after(&env, show_other), above_later_show);
    let remove = "OrderOwner:Hide() OrderOwner:Show() OrderLow:RemoveMaskTexture(OrderMask)";
    assert_eq!(drawn_after(&env, remove), ATTACHED);
}

/// Two frames with one texture each, on the same draw key, created in the order A, B.
fn frames_on_one_key() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        TieParent = CreateFrame("Frame", nil, UIParent)
        TieOther = CreateFrame("Frame", nil, UIParent)
        for _, name in ipairs({ "A", "B" }) do
            local frame = CreateFrame("Frame", "Tie" .. name, TieParent)
            frame:CreateTexture("Tie" .. name .. "Texture", "ARTWORK"):SetAllPoints()
            frame:CreateTexture("Tie" .. name .. "Second", "ARTWORK"):SetAllPoints()
        end
    "#,
    )
    .unwrap();
    env
}

fn frames_after(env: &WowLuaEnv, script: &str) -> Vec<&'static str> {
    named_after(env, script, ["TieATexture", "TieBTexture"])
}

const A_ON_TOP: [&str; 2] = ["TieBTexture", "TieATexture"];
const B_ON_TOP: [&str; 2] = ["TieATexture", "TieBTexture"];

#[test]
fn the_frame_that_became_visible_last_is_below_at_a_full_tie() {
    let env = frames_on_one_key();
    assert_eq!(frames_after(&env, ""), A_ON_TOP);
    assert_eq!(frames_after(&env, "TieA:Hide() TieA:Show()"), B_ON_TOP);
    assert_eq!(frames_after(&env, "TieB:Hide() TieB:Show()"), A_ON_TOP);
}

#[test]
fn a_show_of_the_parent_puts_the_earlier_child_on_top() {
    let env = frames_on_one_key();
    for owner in ["TieParent", "UIParent"] {
        assert_eq!(frames_after(&env, "TieA:Hide() TieA:Show()"), B_ON_TOP);
        let script = format!("{owner}:Hide() {owner}:Show()");
        assert_eq!(frames_after(&env, &script), A_ON_TOP, "{script}");
    }
}

#[test]
fn a_show_of_the_parent_puts_it_above_its_children_at_a_full_tie() {
    let env = frames_on_one_key();
    let create = r#"
        TieChild = CreateFrame("Frame", nil, TieA)
        TieParent:CreateTexture("TieParentTexture", "ARTWORK"):SetAllPoints()
        TieChild:CreateTexture("TieChildTexture", "ARTWORK"):SetAllPoints()
        for _, frame in ipairs({ TieA, TieB, TieChild }) do
            frame:SetFrameLevel(TieParent:GetFrameLevel())
        end
    "#;
    let names = [
        "TieParentTexture",
        "TieATexture",
        "TieBTexture",
        "TieChildTexture",
    ];
    let [parent, a, b, child] = names;
    assert_eq!(named_after(&env, create, names), [child, b, a, parent]);
    let show = "TieParent:Hide() TieParent:Show()";
    assert_eq!(named_after(&env, show, names), [b, child, a, parent]);
}

#[test]
fn a_show_in_a_render_group_counts_when_the_group_ends() {
    let env = frames_on_one_key();
    let script = "TieParent:SetFlattensRenderLayers(true) TieA:Hide() TieA:Show() \
                  TieParent:SetFlattensRenderLayers(false)";
    assert_eq!(frames_after(&env, script), B_ON_TOP);
}

#[test]
fn a_frame_that_stays_visible_keeps_its_place_among_the_frames() {
    let env = frames_on_one_key();
    frames_after(&env, "TieA:Hide() TieA:Show()");
    for script in [
        "TieA:Show() TieB:Show()",
        "local level = TieB:GetFrameLevel() TieB:SetFrameLevel(level + 5) TieB:SetFrameLevel(level)",
        "TieB:SetFrameStrata('HIGH') TieB:SetFrameStrata('MEDIUM')",
        "TieB:SetParent(TieOther) TieB:SetParent(TieParent)",
        "TieATexture:Hide() TieATexture:Show()",
    ] {
        assert_eq!(frames_after(&env, script), B_ON_TOP, "{script}");
    }
    let through_a_hidden_parent =
        "TieOther:Hide() TieB:SetParent(TieOther) TieB:SetParent(TieParent)";
    assert_eq!(frames_after(&env, through_a_hidden_parent), A_ON_TOP);
}

#[test]
fn a_new_parent_keeps_the_region_list_of_a_visible_frame() {
    let env = frames_on_one_key();
    let names = ["TieATexture", "TieASecond"];
    let second_below = ["TieASecond", "TieATexture"];
    let show_first = "TieATexture:Hide() TieATexture:Show()";
    assert_eq!(named_after(&env, show_first, names), second_below);
    assert_eq!(
        named_after(&env, "TieA:SetParent(TieOther)", names),
        second_below
    );
}

#[test]
fn a_render_group_draws_its_frames_in_child_list_order() {
    let env = frames_on_one_key();
    let group = "TieParent:SetFlattensRenderLayers(true)";
    assert_eq!(frames_after(&env, group), B_ON_TOP);
    for script in ["TieA:Hide() TieA:Show()", "TieB:Hide() TieB:Show()"] {
        assert_eq!(frames_after(&env, script), B_ON_TOP, "{script}");
    }
    let last_child = "TieA:SetParent(TieOther) TieA:SetParent(TieParent)";
    assert_eq!(frames_after(&env, last_child), A_ON_TOP);
}

#[test]
fn a_render_group_draws_a_frame_before_its_descendants() {
    let mut widgets = WidgetRegistry::default();
    frame(&mut widgets, 2, None, 1);
    widgets.get_mut(2).unwrap().flattens_render_layers = true;
    frame(&mut widgets, 3, Some(2), 1);
    frame(&mut widgets, 4, Some(2), 1);
    frame(&mut widgets, 5, Some(3), 1);
    for (id, owner) in [(12, 2), (13, 3), (14, 4), (15, 5)] {
        region(&mut widgets, id, owner, DrawLayer::Artwork);
    }

    assert_eq!(medium(&widgets, &[14, 15, 13, 12]), [12, 13, 15, 14]);
}

#[test]
fn lists_match_a_full_build_after_each_change_of_the_frame_order() {
    let env = frames_on_one_key();
    for script in [
        "TieA:Hide()",
        "TieA:Show()",
        "TieParent:Hide()",
        "TieParent:Show()",
        "TieParent:SetFlattensRenderLayers(true)",
        "TieA:SetParent(TieOther)",
        "TieB:Hide()",
        "TieB:Show() TieA:SetParent(TieParent)",
    ] {
        assert_matches_full_build(&env, script);
    }
}
