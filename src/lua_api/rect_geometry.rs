//! Rect / geometry query RustFns for WoW frame methods.
//!
//! Ported from master-era `frame/methods/methods_rect.rs`. Every method
//! reads the resolved layout rect for the frame (computing it if the
//! rect is missing or dirty), converts screen-space coordinates to
//! WoW UI coordinates (y-axis inverted, divided by effective scale),
//! and returns the values Lua expects.
//!
//! Registered by `register_rect_methods_on_table` onto the frame
//! metatable. `timer_layout::register_layout_fns_on_table` delegates
//! here so the historical entry point keeps working.
//!
//! Method surface:
//!
//! | Lua name | Returns |
//! |---|---|
//! | `GetRect` | `(left, bottom, width, height)` in WoW UI coords |
//! | `GetScaledRect` | `(left, bottom, width, height)` in screen-space coords |
//! | `GetLeft` / `GetRight` / `GetTop` / `GetBottom` | single edge in WoW UI coords |
//! | `GetCenter` | `(x, y)` center point in WoW UI coords |
//! | `GetWidth` / `GetHeight` | single dimension in WoW UI coords |
//! | `GetSize` | `(width, height)` in WoW UI coords |
//!
//! Coordinate conventions: screen-space origin is top-left (grows
//! down); WoW UI origin is bottom-left (y grows up). The `screen_height
//! - y - height` terms convert between them.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack, state_handle};
use crate::lua_bridge::table_set_rust_fn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use rustc_hash::FxHashMap;

struct FrameResolution {
    layout_missing: bool,
    is_dirty: bool,
    is_root: bool,
    root_stale: bool,
}

fn frame_resolution(state: &LuaState, id: u64) -> LuaResult<Option<FrameResolution>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let is_root =
        frame.name.as_deref() == Some("UIParent") || (frame.parent_id.is_none() && id == 1);
    Ok(Some(FrameResolution {
        layout_missing: frame.layout_rect.is_none() || frame.rect_needs_resolution,
        is_dirty: sim.widgets.is_rect_dirty(id),
        is_root,
        root_stale: is_root && (!frame.rect_valid || frame.anchor_invalidated),
    }))
}

fn resolve_frame_rect_if_dirty(state: &mut LuaState, id: u64, force: bool) -> LuaResult<bool> {
    let Some(plan) = frame_resolution(state, id)? else {
        return Ok(false);
    };
    let needs_resolve = plan.layout_missing || plan.is_dirty;
    if !needs_resolve && !force && !plan.root_stale {
        return Ok(false);
    }
    let mut sim = borrow_state_mut(state)?;
    if plan.is_dirty && !crate::client_profile::ACTIVE.uses_wowless_pass_geometry() {
        sim.resolve_rect_if_dirty(id);
    } else if needs_resolve || force {
        sim.resolve_queried_layout(id);
    }
    if plan.is_root
        && let Some(frame) = sim.widgets.get_mut(id)
    {
        frame.rect_valid = true;
        frame.anchor_invalidated = false;
    }
    Ok(needs_resolve || force)
}

fn anchor_targets(state: &LuaState, id: u64) -> LuaResult<(Vec<(u64, bool)>, bool)> {
    let sim = borrow_state(state)?;
    Ok(sim.widgets.anchor_geometry_targets(id))
}

fn target_is_usable(state: &LuaState, target_id: u64, was_resolved: bool) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(sim.widgets.get(target_id).is_some_and(|target| {
        let target_invalidated = was_resolved && target.anchor_invalidated;
        !target_invalidated && target.rect_valid
    }))
}

fn clear_rect_valid(state: &mut LuaState, id: u64, usable: bool) -> LuaResult<()> {
    if usable {
        return Ok(());
    }
    let needs_clear = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.rect_valid);
    if needs_clear && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.rect_valid = false;
    }
    Ok(())
}

#[cfg(test)]
#[cfg(test)]
fn note_resolver_visit(state: &LuaState) -> LuaResult<()> {
    let sim = borrow_state(state)?;
    let count = sim.geometry_resolver_visits.get();
    sim.geometry_resolver_visits.set(count + 1);
    Ok(())
}

#[cfg(not(test))]
fn note_resolver_visit(_state: &LuaState) -> LuaResult<()> {
    Ok(())
}

fn has_pending_geometry_work(state: &LuaState, id: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    #[cfg(test)]
    {
        let count = sim.geometry_pending_scans.get();
        sim.geometry_pending_scans.set(count + 1);
    }
    Ok(sim.widgets.has_pending_geometry_chain(id))
}

fn can_mutate_state(state: &LuaState) -> bool {
    state_handle(state).is_ok_and(|handle| handle.try_borrow_mut().is_ok())
}

fn resolve_anchor_targets(
    state: &mut LuaState,
    id: u64,
    visited: &mut FxHashMap<u64, Option<bool>>,
) -> LuaResult<bool> {
    if let Some(result) = visited.get(&id) {
        return Ok(result.unwrap_or(false));
    }
    note_resolver_visit(state)?;
    visited.insert(id, None);
    let (targets, has_layout_path) = anchor_targets(state, id)?;
    // A point without a valid relative is skipped; one usable target keeps the rect.
    let mut target_usable = targets.is_empty();
    let mut target_changed = false;
    for (target_id, was_dirty) in targets {
        let chain_changed = resolve_anchor_targets(state, target_id, visited)?;
        let resolved = was_dirty || chain_changed;
        target_usable |= target_is_usable(state, target_id, resolved)?;
        target_changed |= resolved;
    }
    let frame_changed = resolve_frame_rect_if_dirty(state, id, target_changed)?;
    clear_rect_valid(state, id, has_layout_path && target_usable)?;
    let changed = target_changed || frame_changed;
    visited.insert(id, Some(changed));
    Ok(changed)
}

fn read_only_fresh_rect(state: &LuaState, id: u64) -> LuaResult<crate::LayoutRect> {
    let sim = borrow_state(state)?;
    #[cfg(test)]
    sim.note_layout_computation();
    let mut cache = crate::layout::LayoutCache::default();
    let layout = crate::layout::compute_frame_rect_cached(
        &sim.widgets,
        id,
        sim.screen_width,
        sim.screen_height,
        &mut cache,
    );
    Ok(layout.rect)
}

fn resolve_bounds_targets(state: &mut LuaState, id: u64) -> LuaResult<Option<crate::LayoutRect>> {
    if !has_pending_geometry_work(state, id)? {
        return Ok(None);
    }
    if !can_mutate_state(state) {
        return read_only_fresh_rect(state, id).map(Some);
    }
    resolve_anchor_targets(state, id, &mut FxHashMap::default())?;
    Ok(None)
}

fn refresh_ptr_rect(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let (dirty, invalid) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        (
            sim.widgets.is_rect_dirty(id),
            frame.is_some_and(|frame| frame.rect_needs_resolution),
        )
    };
    if dirty {
        borrow_state_mut(state)?.resolve_rect_if_dirty(id);
    } else if invalid {
        resolve_anchor_targets(state, id, &mut FxHashMap::default())?;
    }
    Ok(())
}

/// Bounds and hit queries consume the stored rect even when it is invalid.
/// A reverse anchor can be invalidated without being a queued layout root.
pub(crate) fn refresh_cached_rect(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<Option<crate::LayoutRect>> {
    if crate::client_profile::ACTIVE.uses_wowless_pass_geometry() {
        return resolve_bounds_targets(state, id);
    }
    refresh_ptr_rect(state, id)?;
    Ok(None)
}

/// Make the stored rect of a frame current, as each geometry query does.
pub(crate) fn resolve_queryable_targets(state: &mut LuaState, id: u64) -> LuaResult<()> {
    if has_pending_geometry_work(state, id)? {
        resolve_anchor_targets(state, id, &mut FxHashMap::default())?;
    }
    Ok(())
}

/// Resolve the frame and dirty anchor targets before reading cached validity.
///
/// The returned tuple is `(rect, effective_scale, screen_height)` for Lua
/// coordinate conversion. An invalid cached rectangle returns `None`.
pub(crate) fn resolve_queryable_rect(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<Option<(crate::LayoutRect, f32, f32)>> {
    crate::lua_api::frame::methods::secret_origin::require_geometry_readable(state, id)?;
    resolve_queryable_targets(state, id)?;

    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    if !frame.rect_valid {
        return Ok(None);
    }
    let Some(rect) = frame.layout_rect else {
        return Ok(None);
    };
    Ok(Some((
        rect,
        frame.effective_scale.max(1e-6),
        sim.screen_height,
    )))
}

/// `frame:GetRect()` — `(left, bottom, width, height)` in WoW UI coords.
/// CLEANROOM-VERIFIED (Retail 0x1407c8160 / Forever 0x14088efd0):
/// a direct query tries to resolve the rectangle even when the frame is hidden.
fn get_frame_rect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let inverse_scale = 1.0 / eff_scale;
    let left = rect.x * inverse_scale;
    let bottom = (screen_height - rect.y - rect.height) * inverse_scale;
    let width = rect.width * inverse_scale;
    let height = rect.height * inverse_scale;
    state.push(Val::Num(left as f64));
    state.push(Val::Num(bottom as f64));
    state.push(Val::Num(width as f64));
    state.push(Val::Num(height as f64));
    Ok(4)
}

/// `frame:GetScaledRect()` — rect in screen-space coordinates (no
/// effective-scale division). y axis still converted to WoW UI.
fn get_scaled_rect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, _eff_scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let left = rect.x;
    let bottom = screen_height - rect.y - rect.height;
    state.push(Val::Num(left as f64));
    state.push(Val::Num(bottom as f64));
    state.push(Val::Num(rect.width as f64));
    state.push(Val::Num(rect.height as f64));
    Ok(4)
}

/// `frame:GetLeft()` — left edge in WoW UI coordinates.
fn get_left(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, _)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let left = rect.x / eff_scale;
    state.push(Val::Num(left as f64));
    Ok(1)
}

/// `frame:GetRight()` — right edge in WoW UI coordinates.
fn get_right(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, _)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let right = (rect.x + rect.width) / eff_scale;
    state.push(Val::Num(right as f64));
    Ok(1)
}

/// `frame:GetTop()` — top edge in WoW UI coordinates (inverted: large
/// values = near top of screen).
fn get_top(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let top = (screen_height - rect.y) / eff_scale;
    state.push(Val::Num(top as f64));
    Ok(1)
}

/// `frame:GetBottom()` — bottom edge in WoW UI coordinates.
fn get_bottom(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let bottom = (screen_height - rect.y - rect.height) / eff_scale;
    state.push(Val::Num(bottom as f64));
    Ok(1)
}

/// `frame:GetCenter()` — center point `(x, y)` in WoW UI coords.
fn get_center(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((rect, eff_scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(0);
    };
    let center_x = (rect.x + rect.width / 2.0) / eff_scale;
    let center_y = (screen_height - rect.y - rect.height / 2.0) / eff_scale;
    state.push(Val::Num(center_x as f64));
    state.push(Val::Num(center_y as f64));
    Ok(2)
}

fn queryable_size(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    if let Some((rect, effective_scale, _)) = resolve_queryable_rect(state, id)? {
        return Ok((rect.width / effective_scale, rect.height / effective_scale));
    }

    Ok(borrow_state(state)?.widgets.stored_size(id))
}

/// `frame:GetWidth()` — resolved width, or stored width without a valid rect.
fn get_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (width, _) = queryable_size(state, id)?;
    state.push(Val::Num(width as f64));
    Ok(1)
}

/// `frame:GetHeight()` — resolved height, or stored height without a valid rect.
fn get_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (_, height) = queryable_size(state, id)?;
    state.push(Val::Num(height as f64));
    Ok(1)
}

/// `frame:GetSize()` — `(width, height)` in WoW UI coordinates.
fn get_size(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (width, height) = queryable_size(state, id)?;
    state.push(Val::Num(width as f64));
    state.push(Val::Num(height as f64));
    Ok(2)
}

const RECT_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetRect", get_frame_rect),
    ("GetScaledRect", get_scaled_rect),
    ("GetLeft", get_left),
    ("GetRight", get_right),
    ("GetTop", get_top),
    ("GetBottom", get_bottom),
    ("GetCenter", get_center),
    ("GetWidth", get_width),
    ("GetHeight", get_height),
    ("GetSize", get_size),
];

/// Install the rect / geometry query family on a table (typically the
/// frame metatable). Covered by `tests/rect_geometry.rs`.
pub fn register_rect_methods_on_table(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in RECT_METHODS {
        table_set_rust_fn(state, table, name, *func)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const CHAIN_SCRIPT: &str = r#"
        local previous = UIParent
        for index = 1, 12 do
            local frame = CreateFrame('Frame', nil, UIParent)
            frame:SetAllPoints(previous)
            previous = frame
        end
        ChainedTarget = previous
        assert(ChainedTarget:GetRect())
    "#;

    const RESIZE_PROBE_SCRIPT: &str = r#"
        local a = CreateFrame('Frame', nil, UIParent)
        a:SetPoint('TOPLEFT', UIParent, 'TOPLEFT')
        a:SetSize(100, 20)
        local b = CreateFrame('Frame', nil, UIParent)
        b:SetAllPoints(a)
        local c = CreateFrame('Frame', nil, UIParent)
        c:SetAllPoints(b)
        assert(c:GetWidth() == 100)
        a:SetWidth(200)
        assert(a:GetWidth() == 200)
        ResizeProbe = c
    "#;

    fn query_counts(env: &WowLuaEnv) -> (u64, u64, u64) {
        let sim = env.state().borrow();
        (
            sim.geometry_layout_computations.get(),
            sim.geometry_pending_scans.get(),
            sim.geometry_resolver_visits.get(),
        )
    }

    fn exec_counts(env: &WowLuaEnv, script: &str) -> (u64, u64, u64) {
        let before = query_counts(env);
        env.exec(script).unwrap();
        let after = query_counts(env);
        (after.0 - before.0, after.1 - before.1, after.2 - before.2)
    }

    #[test]
    fn clean_transitive_anchor_query_visits_each_target_once() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(CHAIN_SCRIPT).unwrap();
        let modern = crate::client_profile::ACTIVE.uses_wowless_pass_geometry();
        let cases = [
            ("assert(ChainedTarget:IsMouseOver() == false)", modern),
            (
                "assert(select(3, ChainedTarget:GetBoundsRect()) > 0)",
                modern,
            ),
            ("assert(ChainedTarget:GetRect())", true),
        ];
        for (script, expected_scans) in cases {
            let (computations, scans, visits) = exec_counts(&env, script);
            assert_eq!(computations, 0, "clean read computes no layout: {script}");
            assert_eq!(scans, u64::from(expected_scans), "pending scans: {script}");
            assert_eq!(visits, 0, "clean read resolves no target: {script}");
        }
        let (_, scans, _) = exec_counts(
            &env,
            "ChainedTarget:SetWidth(321); assert(ChainedTarget:IsMouseOver() == false)",
        );
        assert_eq!(
            scans,
            u64::from(modern),
            "edited query scans pending work once"
        );
    }

    #[test]
    fn edited_transitive_anchor_query_uses_single_pending_scan() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(RESIZE_PROBE_SCRIPT).unwrap();
        let before = query_counts(&env);
        let width: f64 = env
            .eval("return (select(3, ResizeProbe:GetBoundsRect()))")
            .unwrap();
        let after = query_counts(&env);
        assert_eq!(width, 200.0);
        if crate::client_profile::ACTIVE.uses_wowless_pass_geometry() {
            assert_eq!(after.1 - before.1, 1, "edited query runs one pending scan");
        }
    }
}
