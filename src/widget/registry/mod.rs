//! Global widget registry for tracking all widgets.

mod anchor;
mod anchor_dependents;
mod anchor_edits;
mod button_slots;
mod collapse;
mod edge_fade;
mod frame_storage;
mod pixel_scale;
mod radial_progress;
mod region_animation;
mod render_groups;
mod screen_clamp;
mod size_changes;
mod statusbar_marks;

#[cfg(feature = "client-wrath")]
pub(crate) use size_changes::has_queryable_rect;
mod storage;

use super::{Frame, WidgetType, next_region_order};
use crate::lua_api::animation::AnimationType;
pub use anchor::AnchorCyclePath;
pub use button_slots::ButtonState;
pub(crate) use button_slots::slot_draw_layer;
pub use edge_fade::EdgeFade;
pub use radial_progress::RadialProgress;
pub use region_animation::{PivotChange, PivotTransform, RegionTransform};
pub use render_groups::CooldownPart;
pub(crate) use render_groups::{is_region, is_strata_root_boundary, starts_render_group};
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RenderDirtySource {
    pub frame_id: u64,
    pub method: &'static str,
}

#[derive(Debug, Default)]
pub struct RenderDirtyBatch {
    pub strata_mask: u16,
    pub frame_ids: Option<FxHashSet<u64>>,
    pub sources: FxHashMap<u64, FxHashSet<RenderDirtySource>>,
}

/// Whether `name` is an object that is not a frame although it uses `WidgetType::Frame`.
fn is_script_object_type(name: &str) -> bool {
    matches!(name, "AnimationGroup" | "ControlPoint" | "ModelSceneActor")
        || AnimationType::of_name(name).is_some()
}

/// Whether the object is a `Frame` or a type that inherits it.
fn is_frame_type(frame: &Frame) -> bool {
    match frame.widget_type {
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line => false,
        WidgetType::Frame => frame
            .object_type_name
            .as_deref()
            .is_none_or(|name| !is_script_object_type(name)),
        _ => true,
    }
}

/// Whether the object is a drawn region: the native `SimpleRegion` class.
pub(crate) fn is_drawn_region(frame: &Frame) -> bool {
    matches!(
        frame.widget_type,
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line
    )
}

/// Whether the object is a `Region`: a frame or a drawn region.
pub(crate) fn is_region_object(frame: &Frame) -> bool {
    is_frame_type(frame) || is_drawn_region(frame)
}

/// What makes new objects forbidden now (clean-room answer 435).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForbiddenCreation {
    /// The XML inside `<ScopedModifier forbidden="true">` loads.
    XmlScope,
    /// Lua creates a forbidden frame, and its templates and handlers run.
    LuaCall,
}

/// Registry of all widgets in the UI.
#[derive(Debug, Default)]
pub struct WidgetRegistry {
    /// Override word of each item quality 0..=8, derived from the
    /// `C_ColorOverrides` store for the glyph build.
    pub item_quality_overrides: [Option<u32>; 9],
    layout_pixel_scale: pixel_scale::LayoutPixelScale,
    /// The native creation setting 0x1: while it is set, every new object is forbidden.
    pub forbidden_creation: Option<ForbiddenCreation>,
    /// Widgets by ID.
    widgets: frame_storage::FrameStorage,
    /// Widget IDs by name.
    names: FxHashMap<String, u64>,
    /// Widget IDs in creation order (monotonically increasing, always sorted).
    ordered_ids: Vec<u64>,
    /// Existing parent-child edges for O(1) duplicate checks.
    child_links: FxHashSet<(u64, u64)>,
    /// Reverse event index for frames registered for a specific event.
    event_listeners: FxHashMap<String, FxHashSet<u64>>,
    /// Reverse event index for frames registered for every event.
    all_event_listeners: FxHashSet<u64>,
    /// Frame IDs whose visual properties changed since last render.
    render_dirty_ids: RefCell<FxHashSet<u64>>,
    /// Strata that a moved subtree left; the next dirty batch includes them.
    render_dirty_strata: std::cell::Cell<u16>,
    /// Dirty provenance captured while a specific script/method is running.
    render_dirty_sources: RefCell<FxHashMap<u64, FxHashSet<RenderDirtySource>>>,
    /// Current source context for dirty attribution.
    current_dirty_source: RefCell<Option<RenderDirtySource>>,
    /// Reverse index: target_id -> set of frame IDs anchored to it.
    anchor_dependents: anchor_dependents::AnchorDependents,
    /// Retail notification/propagation order, separate from the dirty index.
    pub(super) ordered_anchor_dependents: FxHashMap<u64, Vec<u64>>,
    /// Forward index: frame_id -> set of target IDs it is anchored to.
    pub(super) frame_anchor_targets: FxHashMap<u64, FxHashSet<u64>>,
    /// Frames with `rect_dirty = true`, for fast lookup in `ensure_layout_rects`.
    rect_dirty_ids: FxHashSet<u64>,
    /// Dirty roots the heartbeat deferred because no visible consumer needs them.
    heartbeat_deferred_ids: FxHashSet<u64>,
    /// Regions with `SetCollapsesLayout(true)`.
    collapsing_ids: FxHashSet<u64>,
    /// Reverse index: line endpoint target -> line frame IDs.
    line_endpoint_dependents: anchor_dependents::AnchorDependents,
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) heartbeat_relation_visits: std::cell::Cell<u64>,
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) heartbeat_ancestry_visits: std::cell::Cell<u64>,
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) heartbeat_deferred_wakes: std::cell::Cell<u64>,
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) geometry_pending_chain_nodes: std::cell::Cell<u64>,
    /// Layout roots whose hit-grid entries must be repaired even after layout resolves.
    hit_grid_dirty_ids: FxHashSet<u64>,
    /// Frames with `layout_rect = None` that need layout computation.
    pending_layout_ids: FxHashSet<u64>,
    /// Cooldown widget IDs, so per-tick cooldown checks skip the full registry.
    cooldown_ids: FxHashSet<u64>,
    /// Cooldowns that run or wait to hide: the only ones the update visits.
    armed_cooldown_ids: std::collections::BTreeSet<u64>,
    /// EditBox widget IDs, so presentation updates skip the full registry.
    editbox_ids: FxHashSet<u64>,
    /// Pre-edit anchor state for frames anchor-edited since the last dirty read.
    anchor_edit_baselines: RefCell<FxHashMap<u64, anchor_edits::AnchorEditBaseline>>,
    /// Layout canvas size, for resolving rects when settling anchor edits.
    layout_canvas_size: Option<(f32, f32)>,
    /// Script-capable frames whose resolved size changed since the last OnSizeChanged dispatch.
    size_changed_ids: FxHashSet<u64>,
    /// StatusBars whose fill must be placed again in their next frame update.
    marked_statusbars: FxHashSet<u64>,
    region_animations: region_animation::RegionAnimations,
    edge_fades: edge_fade::EdgeFades,
    radial_progress_bars: radial_progress::RadialProgressBars,
}

impl WidgetRegistry {
    /// Pre-allocated capacity for typical Blizzard UI load (~45k frames measured
    /// 2026-04 via `dump-tree` with --no-addons --no-saved-vars). Sized to avoid
    /// the 3k→6k→12k→24k→48k rehash cascade that dominated startup page faults.
    pub(super) const INITIAL_CAPACITY: usize = 65536;

    pub fn new() -> Self {
        let mut registry = Self::default();
        registry.configure_geometry_storage();
        registry.configure_heartbeat_storage();
        registry
    }

    fn configure_geometry_storage(&mut self) {
        self.widgets = frame_storage::FrameStorage::with_capacity(Self::INITIAL_CAPACITY);
        self.names = Self::reserved_widget_map(Self::INITIAL_CAPACITY);
        self.ordered_ids = Vec::with_capacity(Self::INITIAL_CAPACITY);
        self.child_links = Self::initial_id_pair_set();
        self.event_listeners = Self::reserved_widget_map(512);
        self.all_event_listeners = FxHashSet::with_capacity_and_hasher(64, Default::default());
        self.render_dirty_ids = RefCell::new(Self::initial_render_dirty_ids());
        self.render_dirty_sources = RefCell::new(Self::reserved_widget_map(64));
    }

    fn configure_heartbeat_storage(&mut self) {
        self.frame_anchor_targets = Self::reserved_widget_map(Self::INITIAL_CAPACITY);
        self.rect_dirty_ids = Self::initial_id_set();
        self.hit_grid_dirty_ids = Self::initial_id_set();
        self.pending_layout_ids = Self::initial_id_set();
    }

    fn reserved_widget_map<K, V>(capacity: usize) -> FxHashMap<K, V> {
        FxHashMap::with_capacity_and_hasher(capacity, Default::default())
    }

    fn initial_render_dirty_ids() -> FxHashSet<u64> {
        FxHashSet::with_capacity_and_hasher(256, Default::default())
    }

    fn initial_id_set() -> FxHashSet<u64> {
        FxHashSet::with_capacity_and_hasher(Self::INITIAL_CAPACITY, Default::default())
    }

    fn initial_id_pair_set() -> FxHashSet<(u64, u64)> {
        FxHashSet::with_capacity_and_hasher(Self::INITIAL_CAPACITY, Default::default())
    }

    /// Register a new widget.
    pub fn register(&mut self, mut widget: Frame) -> u64 {
        let id = widget.id;
        if widget.show_order == 0 && !is_region(widget.widget_type) {
            widget.show_order = next_region_order();
        }
        let is_new = !self.widgets.contains_key(&id);
        if is_new {
            self.inherit_creation_state(&mut widget);
        }
        // Debug: check for re-registration that would lose children
        if let Some(existing) = self.widgets.get(&id)
            && !existing.children.is_empty()
        {
            eprintln!(
                "[WARN] Re-registering widget id={} name={:?} which has {} children!",
                id,
                existing.name,
                existing.children.len()
            );
        }
        if let Some(ref name) = widget.name {
            self.names.insert(name.clone(), id);
        }
        if widget.layout_rect.is_none() {
            self.pending_layout_ids.insert(id);
        }
        if !is_new && let Some(existing) = self.widgets.get(&id) {
            for &child_id in &existing.children {
                self.child_links.remove(&(id, child_id));
            }
        }
        for &child_id in &widget.children {
            self.child_links.insert((id, child_id));
        }
        self.sync_cooldown_index(id, widget.widget_type);
        self.sync_editbox_index(id, widget.widget_type);
        self.widgets.insert(id, widget);
        if is_new {
            self.ordered_ids.push(id);
        }
        id
    }

    fn sync_cooldown_index(&mut self, id: u64, widget_type: super::WidgetType) {
        if matches!(widget_type, super::WidgetType::Cooldown) {
            self.cooldown_ids.insert(id);
        } else {
            self.cooldown_ids.remove(&id);
        }
    }

    fn sync_editbox_index(&mut self, id: u64, widget_type: super::WidgetType) {
        if matches!(widget_type, super::WidgetType::EditBox) {
            self.editbox_ids.insert(id);
        } else {
            self.editbox_ids.remove(&id);
        }
    }

    fn inherit_creation_state(&self, widget: &mut Frame) {
        widget.forbidden |= self.forbidden_creation.is_some();
        let Some(parent) = widget.parent_id.and_then(|id| self.widgets.get(&id)) else {
            return;
        };
        if is_drawn_region(widget) {
            widget.forbidden |= parent.forbidden;
        } else if is_frame_type(widget) && parent.forbids_child_frames {
            widget.set_forbidden(true);
        }
        widget.full_lockdown |= parent.is_fully_locked_down();
        widget.access_allowed &= parent.access_allowed;

        // Native SetToDefaults is implied by every nonempty forbidden mask.
        const SET_TO_DEFAULTS: u64 = 1;
        let inherited = parent.inheritable_forbidden_aspects_parent;
        if inherited == 0 {
            return;
        }
        widget.forbidden_aspects |= inherited | SET_TO_DEFAULTS;
        widget.inheritable_forbidden_aspects_parent |= inherited;
        widget.inheritable_forbidden_aspects_layout |=
            inherited & parent.inheritable_forbidden_aspects_layout;
    }

    /// `SetParent` changes the child only below a parent of `SetForbidden`. INFERRED (answer 435).
    pub(crate) fn copy_forbidden_to_moved_child(&mut self, id: u64) {
        let parent_id = self.get(id).and_then(|child| child.parent_id);
        let forbids = parent_id
            .and_then(|parent_id| self.get(parent_id))
            .is_some_and(|parent| parent.forbids_child_frames);
        if forbids && let Some(child) = self.get_mut(id) {
            child.set_forbidden(true);
        }
    }

    pub fn register_preserving_existing_name(&mut self, widget: Frame) -> u64 {
        let existing_name_binding = widget
            .name
            .as_ref()
            .and_then(|name| self.names.get(name).map(|id| (name.clone(), *id)));
        let id = self.register(widget);
        if let Some((name, existing_id)) = existing_name_binding {
            self.names.insert(name, existing_id);
        }
        id
    }

    /// Get a widget by ID.
    pub fn get(&self, id: u64) -> Option<&Frame> {
        self.widgets.get(&id)
    }

    /// Get a mutable widget by ID. Does not mark dirty.
    ///
    /// Use for non-visual mutations (event registration, attributes, input
    /// config, animation offsets, layout cache, parent-child bookkeeping).
    /// For visual mutations, use `get_mut_visual()` instead.
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Frame> {
        self.widgets.get_mut(&id)
    }

    /// Get a mutable widget by ID and mark it visually dirty.
    ///
    /// Use when changing visual properties: texture, text, alpha, color,
    /// visibility, size, anchors, draw_layer, frame_strata, backdrop, etc.
    pub fn get_mut_visual(&mut self, id: u64) -> Option<&mut Frame> {
        self.record_visual_dirty(id);
        self.widgets.get_mut(&id)
    }

    /// Mark a frame as visually dirty (needs re-render).
    ///
    /// Call after changing visual properties: texture, text, alpha, color,
    /// visibility, size, anchors, tex_coords, atlas, blend_mode, vertex_color,
    /// nine_slice, backdrop, rotation, desaturated.
    pub fn mark_visual_dirty(&self, id: u64) {
        self.record_visual_dirty(id);
    }

    /// Mark all frames as visually dirty (e.g. after screen resize).
    pub fn mark_all_visual_dirty(&self) {
        // Insert a sentinel value that consumers check via has_dirty_frames().
        // Avoids iterating all 50K frames just to insert their IDs.
        self.render_dirty_ids.borrow_mut().insert(u64::MAX);
    }

    pub fn set_render_dirty_source(&self, source: Option<RenderDirtySource>) {
        *self.current_dirty_source.borrow_mut() = source;
    }

    /// Set the name of a widget. A widget that already has this name keeps the entry of the names index.
    pub fn set_name(&mut self, id: u64, name: String) {
        self.names.entry(name.clone()).or_insert(id);
        if let Some(frame) = self.widgets.get_mut(&id) {
            frame.name = Some(name);
        }
    }

    /// Get a widget by name.
    pub fn get_by_name(&self, name: &str) -> Option<&Frame> {
        self.names.get(name).and_then(|id| self.widgets.get(id))
    }

    /// Get a widget ID by name.
    pub fn get_id_by_name(&self, name: &str) -> Option<u64> {
        self.names.get(name).copied()
    }

    /// Iterate all (id, name) pairs in the registry.
    pub fn named_frames(&self) -> impl Iterator<Item = (u64, &String)> {
        self.names.iter().map(|(name, &id)| (id, name))
    }

    /// Get all widgets registered for a specific event.
    /// Individual RegisterEvent listeners fire before RegisterAllEvents listeners.
    /// Within each group, frames fire in creation order (ascending ID).
    pub fn get_event_listeners(&self, event: &str) -> Vec<u64> {
        let reaches_all = crate::event::valid_events::reaches_all_events_frames(event);
        let mut individual = self
            .event_listeners
            .get(event)
            .map(|listeners| listeners.iter().copied().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut all_events = self
            .all_event_listeners
            .iter()
            .copied()
            .filter(|id| reaches_all && !individual.contains(id))
            .collect::<Vec<_>>();
        individual.sort_unstable();
        all_events.sort_unstable();
        individual.extend(all_events);
        individual
    }

    pub fn register_event_listener(&mut self, id: u64, event: &str) -> bool {
        let was_inserted = self
            .widgets
            .get_mut(&id)
            .map(|frame| frame.registered_events.insert(event.to_string()))
            .unwrap_or(false);
        if was_inserted {
            self.event_listeners
                .entry(event.to_string())
                .or_default()
                .insert(id);
        }
        was_inserted
    }

    /// Register `event` with `units` replacing any previous filter; an empty
    /// list stores no filter. Returns (newly registered, registration changed).
    pub fn register_unit_event_listener(
        &mut self,
        id: u64,
        event: &str,
        units: Vec<String>,
    ) -> (bool, bool) {
        let Some(frame) = self.widgets.get_mut(&id) else {
            return (false, false);
        };
        let was_inserted = frame.registered_events.insert(event.to_string());
        let previous = if units.is_empty() {
            frame.registered_unit_events.remove(event)
        } else {
            frame
                .registered_unit_events
                .insert(event.to_string(), units.clone())
        };
        let filter_changed = previous.unwrap_or_default() != units;
        if was_inserted {
            self.event_listeners
                .entry(event.to_string())
                .or_default()
                .insert(id);
        }
        (was_inserted, was_inserted || filter_changed)
    }

    /// Remove the unit filter of a registered event; true when one was removed.
    pub fn clear_unit_event_filter(&mut self, id: u64, event: &str) -> bool {
        self.widgets
            .get_mut(&id)
            .is_some_and(|frame| frame.registered_unit_events.remove(event).is_some())
    }

    pub fn unregister_event_listener(&mut self, id: u64, event: &str) -> bool {
        let was_removed = self
            .widgets
            .get_mut(&id)
            .map(|frame| {
                frame.registered_unit_events.remove(event);
                frame.registered_events.remove(event)
            })
            .unwrap_or(false);
        if was_removed {
            self.remove_event_listener_index(id, event);
        }
        was_removed
    }

    pub fn unregister_all_event_listeners(&mut self, id: u64) {
        let registered_events = self
            .widgets
            .get_mut(&id)
            .map(|frame| {
                let registered_events = frame.registered_events.iter().cloned().collect::<Vec<_>>();
                frame.registered_events.clear();
                frame.registered_unit_events.clear();
                frame.register_all_events = false;
                registered_events
            })
            .unwrap_or_default();
        for event in registered_events {
            self.remove_event_listener_index(id, &event);
        }
        self.all_event_listeners.remove(&id);
    }

    pub fn register_all_event_listener(&mut self, id: u64) {
        if let Some(frame) = self.widgets.get_mut(&id) {
            frame.register_all_events = true;
            self.all_event_listeners.insert(id);
        }
    }

    fn remove_event_listener_index(&mut self, id: u64, event: &str) {
        if let Some(listeners) = self.event_listeners.get_mut(event) {
            listeners.remove(&id);
            if listeners.is_empty() {
                self.event_listeners.remove(event);
            }
        }
    }

    /// Frame-family contexts terminate on their stored value; generic
    /// regions delegate to their parent. Other native specializations are unknown.
    pub(crate) fn has_window_movement_context(&self, mut current: Option<u64>) -> bool {
        while let Some(frame) = current.and_then(|id| self.get(id)) {
            if frame.has_frame_carrier() {
                return frame.has_window_movement_context;
            }
            current = frame.parent_id;
        }
        false
    }

    pub(crate) fn copy_window_movement_context(&mut self, child: u64, parent: Option<u64>) {
        if crate::widget::clamp_geometry::uses_retail_clamp_producers() {
            let context = self.has_window_movement_context(parent);
            if let Some(frame) = self.widgets.get_mut(&child)
                && frame.has_frame_carrier()
            {
                frame.has_window_movement_context = context;
            }
        }
    }

    /// Add a child to a parent widget.
    pub fn add_child(&mut self, parent_id: u64, child_id: u64) {
        let (parent_eff_alpha, parent_eff_scale) = self
            .widgets
            .get(&parent_id)
            .map(|p| (p.effective_alpha, p.effective_scale))
            .unwrap_or((1.0, 1.0));
        self.reparent_child_if_needed(parent_id, child_id);
        let new_link = if let Some(parent) = self.widgets.get_mut(&parent_id)
            && self.child_links.insert((parent_id, child_id))
        {
            parent.children.push(child_id);
            true
        } else {
            false
        };
        if new_link {
            self.copy_window_movement_context(child_id, Some(parent_id));
            self.inherit_raised(child_id, Some(parent_id));
        }
        self.propagate_effective_alpha(child_id, parent_eff_alpha);
        self.propagate_effective_scale(child_id, parent_eff_scale);
    }

    /// `SetParent` and construction: the moved frame takes the value of its new
    /// parent, zero without one, by the walk of a raise (answer 210).
    pub(crate) fn inherit_raised(&mut self, child_id: u64, parent_id: Option<u64>) {
        let value = parent_id
            .and_then(|id| self.widgets.get(&id))
            .map_or(0, |parent| parent.raised);
        self.spread_raised(child_id, value);
    }

    /// Write `value` to `root` and downward. A child with a strata other than its
    /// parent's is skipped with its subtree. A frame that holds `value` already
    /// ends the walk there. Only this function writes `Frame::raised` (answers
    /// 208, section 5, and 210). Returns whether a value changed.
    pub(crate) fn spread_raised(&mut self, root: u64, value: u64) -> bool {
        let mut changed = false;
        let mut queue = vec![root];
        while let Some(id) = queue.pop() {
            let Some(frame) = self.widgets.get_mut(&id).filter(|f| f.raised != value) else {
                continue;
            };
            frame.raised = value;
            changed = true;
            let (strata, children) = (frame.frame_strata, frame.children.clone());
            queue.extend(children.into_iter().filter(|child| {
                self.widgets
                    .get(child)
                    .is_some_and(|child| child.frame_strata == strata)
            }));
        }
        if changed {
            self.mark_visual_dirty(root);
        }
        changed
    }

    fn reparent_child_if_needed(&mut self, parent_id: u64, child_id: u64) {
        let old_parent_id = self
            .widgets
            .get(&child_id)
            .and_then(|child| child.parent_id);
        if old_parent_id != Some(parent_id) {
            let was_visible = self.is_ancestor_visible(child_id);
            if let Some(old_parent_id) = old_parent_id {
                self.child_links.remove(&(old_parent_id, child_id));
                if let Some(old_parent) = self.widgets.get_mut(&old_parent_id) {
                    old_parent.children.retain(|&id| id != child_id);
                    old_parent
                        .children_keys
                        .retain(|_, mapped_id| *mapped_id != child_id);
                }
            }
            if let Some(child) = self.widgets.get_mut(&child_id) {
                child.parent_id = Some(parent_id);
            }
            if old_parent_id.is_some() {
                self.note_attached(child_id, was_visible);
            }
            self.wake_deferred_roots_in_subtree(child_id);
        }
    }

    /// Iterate over all widget IDs.
    pub fn iter_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.widgets.keys().copied()
    }

    /// Scan contiguous frame storage; render roots sort independently of scan order.
    pub(crate) fn iter_frames_in_insertion_order(&self) -> impl Iterator<Item = (u64, &Frame)> {
        self.ordered_ids
            .iter()
            .copied()
            .zip(self.widgets.frames_in_insertion_order())
    }

    /// The span of creation IDs, used to size a dense bulk-layout cache.
    pub(crate) fn widget_id_span(&self) -> Option<(u64, u64)> {
        Some((*self.ordered_ids.first()?, *self.ordered_ids.last()?))
    }

    /// IDs of all registered `Cooldown` widgets.
    pub fn cooldown_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.cooldown_ids.iter().copied()
    }

    pub(crate) fn arm_cooldown(&mut self, id: u64) {
        self.armed_cooldown_ids.insert(id);
    }

    pub(crate) fn disarm_cooldown(&mut self, id: u64) {
        self.armed_cooldown_ids.remove(&id);
        if let Some(frame) = self.widgets.get_mut(&id)
            && frame.cooldown_bling_end.take().is_some()
        {
            frame.cooldown_start = 0.0;
            frame.cooldown_mod_rate = 1.0;
        }
    }

    pub(crate) fn armed_cooldown_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.armed_cooldown_ids.iter().copied()
    }

    /// IDs of all registered `EditBox` widgets.
    pub(crate) fn iter_editbox_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.editbox_ids.iter().copied()
    }

    /// True when the next frame update sends an event of an edit box.
    pub fn has_editbox_event(&self) -> bool {
        self.iter_editbox_ids().any(|id| {
            self.get(id).is_some_and(Frame::has_editbox_event) && self.is_ancestor_visible(id)
        })
    }

    /// Invalidate font-dependent presentation caches without losing pending input events.
    pub(crate) fn invalidate_editbox_presentations(&mut self) {
        for id in &self.editbox_ids {
            if let Some(presentation) = self
                .widgets
                .get_mut(id)
                .and_then(|frame| frame.editbox_presentation.as_mut())
            {
                presentation.input = None;
                presentation.shaped_text = None;
                presentation.cursor_geometry = None;
            }
        }
    }

    pub fn storage_estimate_bytes(&self) -> usize {
        storage::registry_storage_estimate_bytes(self)
    }

    /// Collect unique texture paths from all visible frames.
    pub fn visible_texture_paths(&self) -> Vec<String> {
        let mut paths = FxHashSet::default();
        for frame in self.widgets.values() {
            if !self.is_ancestor_visible(frame.id) {
                continue;
            }
            for path in [
                &frame.texture,
                &frame.normal_texture,
                &frame.pushed_texture,
                &frame.highlight_texture,
                &frame.disabled_texture,
            ]
            .into_iter()
            .flatten()
            {
                paths.insert(path.clone());
            }
        }
        paths.into_iter().collect()
    }

    /// Whether the object is a frame, or `None` when there is no such object.
    pub fn is_frame(&self, id: u64) -> Option<bool> {
        self.widgets.get(&id).map(is_frame_type)
    }

    /// The next frame that `EnumerateFrames` returns, in creation order.
    pub fn next_enumerable_id_after(&self, after_id: u64) -> Option<u64> {
        let ids = &self.ordered_ids[self.ordered_ids.partition_point(|&id| id <= after_id)..];
        ids.iter().copied().find(|id| {
            self.widgets
                .get(id)
                .is_some_and(|frame| !frame.forbidden && is_frame_type(frame))
        })
    }

    /// Clear all cached layout rects (e.g. after screen resize).
    pub fn clear_all_layout_rects(&mut self) {
        self.pending_layout_ids.clear();
        self.widgets.for_each_mut(|id, frame| {
            frame.layout_rect = None;
            frame.rect_valid = false;
            frame.anchor_invalidated = false;
            if frame.parent_id.is_none() {
                self.pending_layout_ids.insert(id);
            }
        });
        self.mark_all_visual_dirty();
    }

    /// Check whether any frames have been visually dirtied since last drain.
    pub fn has_dirty_frames(&self) -> bool {
        self.settle_anchor_edits();
        !self.render_dirty_ids.borrow().is_empty()
    }

    /// Drain the set of visually dirty frame IDs and return a per-strata
    /// bitmask indicating which strata contain dirty frames.
    ///
    /// Bit `i` is set when at least one dirty frame lives in strata index `i`.
    /// The sentinel `u64::MAX` (from `mark_all_visual_dirty`) produces the
    /// all-strata mask `(1 << COUNT) - 1`.
    pub fn take_render_dirty(&self) -> u16 {
        self.take_render_dirty_batch().strata_mask
    }

    /// Drain the dirty set, returning both the strata bitmask and the set of
    /// dirty frame IDs. Returns `None` for the ID set when the sentinel
    /// (`u64::MAX`) was present, signalling that a full rebuild is needed.
    pub fn take_render_dirty_with_ids(&self) -> (u16, Option<FxHashSet<u64>>) {
        let batch = self.take_render_dirty_batch();
        (batch.strata_mask, batch.frame_ids)
    }

    pub fn take_render_dirty_batch(&self) -> RenderDirtyBatch {
        self.settle_anchor_edits();
        let mut ids = self.render_dirty_ids.borrow_mut();
        if ids.is_empty() {
            return self.empty_render_dirty_batch();
        }

        self.build_render_dirty_batch(&mut ids)
    }

    fn build_render_dirty_batch(&self, ids: &mut FxHashSet<u64>) -> RenderDirtyBatch {
        let (strata_mask, has_sentinel) = self.render_dirty_mask(ids);
        let strata_mask = strata_mask | self.render_dirty_strata.take();
        let frame_ids = Self::drain_render_dirty_ids(ids, has_sentinel);

        RenderDirtyBatch {
            strata_mask,
            frame_ids,
            sources: self.take_render_dirty_sources(),
        }
    }

    fn empty_render_dirty_batch(&self) -> RenderDirtyBatch {
        RenderDirtyBatch {
            strata_mask: 0,
            frame_ids: Some(FxHashSet::default()),
            sources: FxHashMap::default(),
        }
    }

    fn render_dirty_mask(&self, ids: &FxHashSet<u64>) -> (u16, bool) {
        let all_mask = (1u16 << super::FrameStrata::COUNT) - 1;
        let has_sentinel = ids.contains(&u64::MAX);
        if has_sentinel {
            return (all_mask, true);
        }

        let mut mask: u16 = 0;
        for &id in ids {
            mask |= self.strata_bit_for(id);
            if mask == all_mask {
                break;
            }
        }
        (mask, false)
    }

    fn drain_render_dirty_ids(
        ids: &mut FxHashSet<u64>,
        has_sentinel: bool,
    ) -> Option<FxHashSet<u64>> {
        if has_sentinel {
            ids.clear();
            None
        } else {
            Some(std::mem::take(ids))
        }
    }

    fn take_render_dirty_sources(&self) -> FxHashMap<u64, FxHashSet<RenderDirtySource>> {
        std::mem::take(&mut *self.render_dirty_sources.borrow_mut())
    }

    /// Return the bit of the strata bucket that draws a frame ID.
    fn strata_bit_for(&self, id: u64) -> u16 {
        self.draw_strata(id)
            .map_or(0, |strata| 1u16 << strata.as_index())
    }

    /// Set a widget's visibility flag and mark it visually dirty.
    ///
    /// Prefer `SimState::set_frame_visible` which also updates the OnUpdate cache.
    pub fn set_visible(&mut self, id: u64, visible: bool) {
        if self.get(id).is_none_or(|frame| frame.visible == visible) {
            return;
        }
        let was_visible = self.is_ancestor_visible(id);
        if let Some(frame) = self.widgets.get_mut(&id) {
            frame.visible = visible;
        }
        if visible {
            self.note_region_shown(id);
        }
        self.mark_visual_dirty(id);
        let is_visible = self.is_ancestor_visible(id);
        if was_visible != is_visible {
            self.note_collapse_changes(id);
        }
        if !was_visible && is_visible {
            self.note_frames_visible(id);
            self.wake_deferred_roots_in_subtree(id);
        }
    }

    /// Record that a region changed from hidden to shown: it goes to the end of the draw
    /// list of its frame.
    pub(crate) fn note_region_shown(&mut self, id: u64) {
        if let Some(region) = self.widgets.get_mut(&id)
            && is_region(region.widget_type)
        {
            region.show_order = next_region_order();
        }
    }

    /// Record that `root_id` became visible: each visible frame of its subtree gets a new
    /// number, a parent before its children and these in child-list order
    /// (clean-room answer 490).
    pub(crate) fn note_frames_visible(&mut self, root_id: u64) {
        let mut stack = vec![root_id];
        while let Some(id) = stack.pop() {
            if let Some(frame) = self.widgets.get_mut(&id)
                && frame.is_displayed()
                && !is_region(frame.widget_type)
            {
                frame.show_order = next_region_order();
                stack.extend(frame.children.iter().rev());
            }
        }
    }

    /// Record that a widget got a new parent: it goes to the end of the child list. A frame
    /// that was visible before and stays visible keeps its place among the frames.
    pub(crate) fn note_attached(&mut self, id: u64, was_visible: bool) {
        let Some(widget) = self.widgets.get_mut(&id) else {
            return;
        };
        widget.region_order = next_region_order();
        if is_region(widget.widget_type) {
            widget.show_order = 0;
        } else if !was_visible && self.is_ancestor_visible(id) {
            self.note_frames_visible(id);
        }
        if was_visible != self.is_ancestor_visible(id) {
            self.note_collapse_changes(id);
        }
    }

    /// Check if a frame and all its ancestors are visible (shown).
    ///
    /// Matches WoW's `IsVisible()` semantics: a frame is visible when its
    /// own `visible` flag is true AND all ancestors are visible. A roleset-
    /// filtered frame is never visible, regardless of its shown state. Alpha does
    /// NOT affect visibility — a frame with alpha=0 is still "visible" and
    /// receives OnUpdate, events, etc.
    pub fn is_ancestor_visible(&self, id: u64) -> bool {
        let mut current_id = id;
        loop {
            let Some(f) = self.widgets.get(&current_id) else {
                return false;
            };
            if !f.is_displayed() {
                return false;
            }
            match f.parent_id {
                Some(parent_id) => {
                    current_id = parent_id;
                }
                None => return true,
            }
        }
    }

    /// Recompute `effective_alpha` for a frame and propagate to all descendants.
    ///
    /// Visible frames inherit their parent's effective alpha unless they
    /// explicitly ignore it. Hidden frames always resolve to 0.0.
    /// Also marks frames as visually dirty when their effective_alpha changes,
    /// so cached quad snapshots with baked-in alpha are invalidated.
    pub fn propagate_effective_alpha(&mut self, id: u64, parent_effective_alpha: f32) {
        let Some(f) = self.widgets.get_mut(&id) else {
            return;
        };
        let eff = if f.is_displayed() {
            if f.ignore_parent_alpha {
                f.alpha
            } else {
                parent_effective_alpha * f.alpha
            }
        } else {
            0.0
        };
        let became_dirty = (eff - f.effective_alpha).abs() > f32::EPSILON;
        f.effective_alpha = eff;
        let children: Vec<u64> = f.children.clone();
        let _ = f;
        if became_dirty {
            self.record_visual_dirty(id);
        }
        for child_id in children {
            self.propagate_effective_alpha(child_id, eff);
        }
    }

    /// Propagate effective_alpha for ALL frames from root. Called once at startup
    /// to initialize effective_alpha after all frames are created and parented.
    pub fn propagate_all_effective_alpha(&mut self) {
        self.propagate_all_roots(|registry, id| registry.propagate_effective_alpha(id, 1.0));
    }

    /// Propagate effective_scale for ALL frames from root. Called once at startup.
    pub fn propagate_all_effective_scale(&mut self) {
        self.propagate_all_roots(|registry, id| registry.propagate_effective_scale(id, 1.0));
    }

    fn propagate_all_roots(&mut self, mut propagate: impl FnMut(&mut Self, u64)) {
        let root_ids: Vec<u64> = self
            .widgets
            .keys()
            .copied()
            .filter(|&id| self.widgets.get(&id).is_some_and(|f| f.parent_id.is_none()))
            .collect();
        for id in root_ids {
            propagate(self, id);
        }
    }

    /// Recompute `effective_scale` for a frame and propagate to all descendants.
    ///
    /// Frames that ignore parent scale use only their own scale. All other
    /// frames inherit the parent's effective scale. Each frame whose effective
    /// scale changes loses its valid rectangle (answer 372 b).
    pub fn propagate_effective_scale(&mut self, id: u64, parent_effective_scale: f32) {
        let Some(f) = self.widgets.get_mut(&id) else {
            return;
        };
        let eff = if f.ignore_parent_scale {
            f.scale
        } else {
            parent_effective_scale * f.scale
        };
        let became_dirty = (eff - f.effective_scale).abs() > f32::EPSILON;
        f.effective_scale = eff;
        let children: Vec<u64> = f.children.clone();
        let _ = f;
        if became_dirty {
            self.record_visual_dirty(id);
            self.invalidate_rect_chain(id);
        }
        for child_id in children {
            self.propagate_effective_scale(child_id, eff);
        }
    }

    /// Mark a frame as rect-dirty root. O(1), no subtree walk.
    /// Descendants discover dirtiness lazily via `is_rect_dirty` ancestor walk.
    pub fn mark_rect_dirty(&mut self, id: u64) {
        if self.widgets.contains_key(&id) {
            self.rect_dirty_ids.insert(id);
            self.heartbeat_deferred_ids.remove(&id);
            self.hit_grid_dirty_ids.insert(id);
            self.record_visual_dirty(id);
        }
    }

    /// A layout moved this region: draw it and test hits at its new place. A target
    /// without a valid rect marks no dependents, but they move with it.
    /// Queues no layout.
    fn mark_moved(&mut self, id: u64) {
        self.hit_grid_dirty_ids.insert(id);
        self.record_visual_dirty(id);
    }

    pub fn drain_hit_grid_dirty(&mut self) -> FxHashSet<u64> {
        std::mem::take(&mut self.hit_grid_dirty_ids)
    }

    /// Whether the next layout pass can change one or more cached frame rects.
    pub fn has_pending_layout_work(&self) -> bool {
        !self.pending_layout_ids.is_empty() || !self.rect_dirty_ids.is_empty()
    }

    /// Snapshot pending layout roots before a layout pass drains them.
    pub fn pending_layout_roots(&self) -> Vec<u64> {
        let mut roots: FxHashSet<u64> = self.pending_layout_ids.clone();
        roots.extend(self.rect_dirty_ids.iter().copied());
        self.prune_descendant_layout_roots(roots)
    }

    fn prune_descendant_layout_roots(&self, roots: FxHashSet<u64>) -> Vec<u64> {
        let mut pruned: Vec<u64> = roots
            .iter()
            .copied()
            .filter(|id| !self.has_layout_root_ancestor(*id, &roots))
            .collect();
        pruned.sort_unstable();
        pruned
    }

    fn has_layout_root_ancestor(&self, id: u64, roots: &FxHashSet<u64>) -> bool {
        let mut current = self.widgets.get(&id).and_then(|frame| frame.parent_id);
        while let Some(parent_id) = current {
            if roots.contains(&parent_id) {
                return true;
            }
            current = self
                .widgets
                .get(&parent_id)
                .and_then(|frame| frame.parent_id);
        }
        false
    }

    pub fn is_rect_dirty_self(&self, id: u64) -> bool {
        self.rect_dirty_ids.contains(&id)
    }

    /// Whether any frame is rect-dirty (cheap whole-set check for subtree clears).
    pub fn has_any_rect_dirty(&self) -> bool {
        !self.rect_dirty_ids.is_empty()
    }

    /// Check if a frame or any ancestor is rect-dirty.
    pub fn is_rect_dirty(&self, id: u64) -> bool {
        if self.rect_dirty_ids.is_empty() {
            return false;
        }
        let mut current = Some(id);
        while let Some(cid) = current {
            if self.rect_dirty_ids.contains(&cid) {
                return true;
            }
            current = self.widgets.get(&cid).and_then(|f| f.parent_id);
        }
        false
    }

    pub fn clear_rect_dirty(&mut self, id: u64) {
        self.rect_dirty_ids.remove(&id);
        self.heartbeat_deferred_ids.remove(&id);
    }

    pub fn clear_rect_dirty_subtree(&mut self, id: u64) {
        let mut subtree = Vec::new();
        Self::collect_subtree_ids(&self.widgets, id, &mut subtree);
        for frame_id in subtree {
            self.clear_rect_dirty(frame_id);
        }
    }

    fn collect_subtree_ids(widgets: &frame_storage::FrameStorage, id: u64, out: &mut Vec<u64>) {
        out.push(id);
        if let Some(frame) = widgets.get(&id) {
            for &child_id in &frame.children {
                Self::collect_subtree_ids(widgets, child_id, out);
            }
        }
    }

    pub fn drain_rect_dirty(&mut self) -> FxHashSet<u64> {
        self.heartbeat_deferred_ids.clear();
        std::mem::take(&mut self.rect_dirty_ids)
    }

    pub fn drain_pending_layout(&mut self) -> FxHashSet<u64> {
        std::mem::take(&mut self.pending_layout_ids)
    }

    fn record_visual_dirty(&self, id: u64) {
        let mut ids = self.render_dirty_ids.borrow_mut();
        // The sentinel stands for all frames: the drain discards single ids.
        if !ids.contains(&u64::MAX) {
            ids.insert(id);
        }
        drop(ids);
        let Some(source) = self.current_dirty_source.borrow().clone() else {
            return;
        };
        self.render_dirty_sources
            .borrow_mut()
            .entry(id)
            .or_default()
            .insert(source);
    }
}

#[cfg(test)]
mod tests;
