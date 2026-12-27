#![cfg(feature = "gui")]
//! A comparison tool, not a test of the draw order. Its tests test only the tool.
//! It lists overlapping visible pairs whose draw order differs between two orders.
//! The orders can come from two builds, so a snapshot converts to plain text.
//! Rects ignore clipping and hidden button states: the list can only be too long.

use std::collections::HashMap;

use sim_gui::iced_app::compute_frame_rect;
use wow_ui_sim::LayoutRect;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::{Frame, WidgetRegistry, WidgetType};

const SCREEN: (f32, f32) = (1024.0, 768.0);

/// One visible thing that draws or takes the mouse.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Drawn {
    /// Stable between builds: global name, or the path below a named ancestor.
    key: String,
    rect: LayoutRect,
}

/// The visible things of the loaded UI, bottom to top.
pub(crate) fn draw_order_snapshot(env: &WowLuaEnv) -> Vec<Drawn> {
    let mut state = env.state().borrow_mut();
    let buckets = state.get_strata_buckets().expect("strata buckets");
    let order: Vec<u64> = buckets.iter().flatten().copied().collect();
    order
        .into_iter()
        .filter_map(|id| drawn(&state.widgets, id))
        .collect()
}

fn drawn(widgets: &WidgetRegistry, id: u64) -> Option<Drawn> {
    let frame = widgets.get(id)?;
    if frame.effective_alpha <= 0.0 || !draws_or_takes_mouse(frame) {
        return None;
    }
    let rect = compute_frame_rect(widgets, id, SCREEN.0, SCREEN.1);
    let has_area = rect.width > 0.0 && rect.height > 0.0;
    has_area.then(|| Drawn {
        key: stable_key(widgets, id),
        rect,
    })
}

fn draws_or_takes_mouse(frame: &Frame) -> bool {
    frame.widget_type != WidgetType::Frame || frame.backdrop.enabled || frame.mouse_enabled
}

fn stable_key(widgets: &WidgetRegistry, id: u64) -> String {
    let Some(frame) = widgets.get(id) else {
        return format!("?{id}");
    };
    if let Some(name) = &frame.name {
        return name.clone();
    }
    let Some(parent_id) = frame.parent_id else {
        return format!("?{id}");
    };
    let own = frame
        .parent_key
        .clone()
        .unwrap_or_else(|| child_index(widgets, parent_id, id));
    format!("{}.{own}", stable_key(widgets, parent_id))
}

fn child_index(widgets: &WidgetRegistry, parent_id: u64, id: u64) -> String {
    let index = widgets
        .get(parent_id)
        .and_then(|parent| parent.children.iter().position(|&child| child == id));
    index.map_or_else(|| format!("?{id}"), |index| format!("#{index}"))
}

/// One line for each item: key, x, y, width, height, separated by tabs.
pub(crate) fn snapshot_to_text(items: &[Drawn]) -> String {
    items
        .iter()
        .map(|item| {
            let rect = item.rect;
            format!(
                "{}\t{}\t{}\t{}\t{}\n",
                item.key, rect.x, rect.y, rect.width, rect.height
            )
        })
        .collect()
}

pub(crate) fn snapshot_from_text(text: &str) -> Vec<Drawn> {
    text.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Drawn {
    let mut fields = line.split('\t');
    let key = fields.next().expect("key field").to_string();
    let mut number = || -> f32 {
        let field = fields.next().expect("rect field");
        field.parse().expect("rect number")
    };
    let rect = LayoutRect {
        x: number(),
        y: number(),
        width: number(),
        height: number(),
    };
    Drawn { key, rect }
}

/// Overlapping pairs `(lower, upper)` of `before` that are reversed in `after`.
/// Items that only one order has are not compared.
pub(crate) fn flipped_pairs<'a>(before: &'a [Drawn], after: &[Drawn]) -> Vec<(&'a str, &'a str)> {
    let positions: HashMap<&str, usize> = after
        .iter()
        .enumerate()
        .map(|(position, item)| (item.key.as_str(), position))
        .collect();
    let common: Vec<(&Drawn, usize)> = before
        .iter()
        .filter_map(|item| Some((item, *positions.get(item.key.as_str())?)))
        .collect();
    let mut flips = Vec::new();
    for (index, &(lower, lower_after)) in common.iter().enumerate() {
        for &(upper, upper_after) in &common[index + 1..] {
            if lower_after > upper_after && overlaps(lower.rect, upper.rect) {
                flips.push((lower.key.as_str(), upper.key.as_str()));
            }
        }
    }
    flips
}

fn overlaps(a: LayoutRect, b: LayoutRect) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

fn item(key: &str, x: f32) -> Drawn {
    let rect = LayoutRect {
        x,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    Drawn {
        key: key.to_string(),
        rect,
    }
}

#[test]
fn reversed_overlapping_pair_is_listed() {
    let before = [item("low", 0.0), item("high", 5.0)];
    let after = [item("high", 5.0), item("low", 0.0)];

    assert_eq!(flipped_pairs(&before, &after), vec![("low", "high")]);
}

#[test]
fn separate_unchanged_and_one_sided_pairs_are_not_listed() {
    let before = [
        item("a", 0.0),
        item("apart", 50.0),
        item("b", 5.0),
        item("gone", 0.0),
    ];
    let after = [item("apart", 50.0), item("a", 0.0), item("b", 5.0)];

    assert!(flipped_pairs(&before, &after).is_empty());
}

#[test]
fn snapshot_of_two_regions_survives_the_text_form() {
    let env = WowLuaEnv::new().expect("environment");
    env.exec(
        r#"
        local f = CreateFrame("Frame", "FlipParent", UIParent)
        f:SetSize(40, 40)
        f:SetPoint("CENTER")
        f:CreateTexture("FlipLower", "BACKGROUND"):SetAllPoints()
        f:CreateTexture("FlipUpper", "OVERLAY"):SetAllPoints()
        "#,
    )
    .expect("setup");

    let items = draw_order_snapshot(&env);
    let keys: Vec<&str> = items.iter().map(|item| item.key.as_str()).collect();
    let lower = keys.iter().position(|&key| key == "FlipLower");
    let upper = keys.iter().position(|&key| key == "FlipUpper");

    assert!(lower.is_some() && lower < upper, "keys: {keys:?}");
    assert_eq!(snapshot_from_text(&snapshot_to_text(&items)), items);
}
