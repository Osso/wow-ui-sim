//! Frame widget - the base container for UI elements.

pub use super::frame_types::*;
use super::{Anchor, AnchorPoint, WidgetType, next_region_order, next_widget_id};
use crate::BlendMode;
use crate::atlas::NineSliceAtlasInfo;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

/// A Frame is the base widget type in WoW's UI system.
#[derive(Debug)]
#[repr(C)]
pub struct Frame {
    /// Unique widget ID.
    pub id: u64,
    /// Widget type.
    pub widget_type: WidgetType,
    /// Parent widget ID.
    pub parent_id: Option<u64>,
    pub visible: bool,
    /// Hidden by the active `C_Roleset` filters (or `alwaysBlocked`) while
    /// `visible` keeps the frame's own shown state.
    pub roleset_filtered: bool,
    /// Frame strata (major draw order).
    pub frame_strata: FrameStrata,
    /// Frame level (draw order within strata).
    pub frame_level: i32,
    /// Raised value: sorts before `frame_level`. Written by the raise operation
    /// (`SimState::raise_frame`) and copied from a new parent.
    pub raised: u64,
    /// Whether frame level was explicitly set (not inherited from parent).
    pub has_fixed_frame_level: bool,
    /// Optional level offset from parent (from XML frameLevel attribute).
    /// `level_under` uses it instead of the default parent level + 1.
    pub frame_level_offset: Option<i32>,
    /// Whether `useParentLevel`/`SetUsingParentLevel(true)` was explicitly
    /// requested. This is what `IsUsingParentLevel()` reports — distinct from
    /// merely being non-fixed: a bare XML `frameLevel` is non-fixed (it shifts
    /// with parent level changes) yet reports `IsUsingParentLevel() == false`
    /// (verified against retail 12.0.5 via XmlFrameLevelProbe).
    pub uses_parent_level: bool,
    /// Whether automatic parent-strata propagation is blocked for this frame.
    pub has_fixed_frame_strata: bool,
    /// Whether this frame locally flattens descendant render layers.
    pub flattens_render_layers: bool,
    /// Top-level frame: auto-raised above siblings when shown.
    pub toplevel: bool,
    /// Alpha transparency (0.0 - 1.0).
    pub alpha: f32,
    /// Whether this frame ignores its parent's effective alpha.
    pub ignore_parent_alpha: bool,
    /// Effective alpha (product of all ancestor alphas × own alpha).
    /// Updated eagerly when visibility or alpha changes. 0.0 when any ancestor is hidden.
    pub effective_alpha: f32,
    /// Scale factor (affects visible size; default 1.0).
    pub scale: f32,
    /// Whether this frame ignores its parent's effective scale.
    pub ignore_parent_scale: bool,
    /// Effective scale (product of all ancestor scales × own scale).
    /// Updated eagerly when scale changes or frame is reparented.
    pub effective_scale: f32,
    /// Round requested dimensions and anchor offsets during layout, retaining raw inputs.
    pub round_layout_to_nearest_pixel: bool,
    /// Eagerly computed layout rect (updated on SetPoint, SetSize, etc.).
    pub layout_rect: Option<crate::LayoutRect>,
    /// Cached Lua rectangle-validity flag; `layout_rect` may exist when false.
    pub rect_valid: bool,
    /// Validity with the last stored layout; false before the first one. Only
    /// `WidgetRegistry::store_resolved_layout` writes it, and marks each change.
    /// An invalidation clears `rect_valid` alone, before the layout runs.
    pub laid_out_valid: bool,
    /// Geometry must be resolved again, even when only a dependency was queued.
    pub rect_needs_resolution: bool,
    /// The last anchor resolution was invalidated before its target could be used.
    pub anchor_invalidated: bool,
    /// Size last reported to OnSizeChanged, in frame units (starts at 0x0).
    pub reported_size: (f32, f32),
    /// Width in pixels.
    pub width: f32,
    /// Height in pixels.
    pub height: f32,
    /// Whether width was set by text auto-sizing (vs explicit SetWidth/anchors).
    pub width_is_text_auto: bool,
    /// Whether height was set by text auto-sizing (vs explicit SetHeight/anchors).
    pub height_is_text_auto: bool,
    /// The string height of a FontString since its last clear; see `string_height.rs`.
    pub string_height: Option<super::StoredStringHeight>,
    /// Clamp rect insets (left, right, top, bottom) applied during layout resolution.
    pub clamp_rect_insets: (f32, f32, f32, f32),
    pub clamped_to_screen: bool,
    /// R88n.5r dedicated geometry bit; not equivalent to moving/user placement.
    pub screen_clamp_suppressed: bool,
    pub show_hide_depth: u16, // reentry depth for Show/Hide mutual recursion limit
    pub click_depth: u16,     // reentry depth for programmatic Button:Click recursion limit
    pub collapses_layout: bool,
    /// SimpleHTML styles shared by measurement, rendering and pointer dispatch.
    pub simple_html: Option<Box<crate::lua_api::simple_html::SimpleHtmlData>>,
    /// Original type name for GetObjectType() when mapped to a generic WidgetType.
    /// E.g., "ArchaeologyDigSiteFrame" maps to WidgetType::Frame but GetObjectType
    /// should still return "ArchaeologyDigSiteFrame".
    pub object_type_name: Option<String>,
    /// Global name (optional).
    pub name: Option<String>,
    /// Simulator bootstrap stand-in, eligible for replacement by an authored definition.
    pub is_simulator_placeholder: bool,
    /// Child widget IDs.
    pub children: Vec<u64>,
    /// Anchors defining position.
    pub anchors: Vec<Anchor>,
    /// XML template declared `setAllPoints="true"`.
    ///
    /// Some Blizzard object pools clear anchors immediately after creating a
    /// frame, then reparent the pooled frame to its live owner. Keeping the XML
    /// intent lets the hierarchy path restore parent-fill anchors for those
    /// pooled template instances.
    pub xml_set_all_points: bool,
    /// Roleset tags from `AddRoleset`/`SetRolesets`/XML `roleset`, in add order.
    pub rolesets: Vec<String>,
    /// Derived only from authenticated secret inputs, not declared secret aspects.
    pub secret_shown: bool,
    pub secret_text: bool,
    pub secret_timing: bool,
    pub secret_width: bool,
    pub secret_height: bool,
    pub secret_anchor_points: Vec<AnchorPoint>,
    pub secret_texture: bool,
    /// INFERRED: per-input origins keep shared aspects secret until both clear.
    pub secret_button_state: bool,
    pub secret_button_enabled: bool,
    pub secret_scroll_horizontal: bool,
    pub secret_scroll_vertical: bool,
    /// Events this frame is registered to receive.
    pub registered_events: HashSet<String>,
    /// Unit filters registered via RegisterUnitEvent; no entry means no filter.
    pub registered_unit_events: HashMap<String, Vec<String>>,
    /// Lazily retained presentation, also allocated by real text edits.
    pub editbox_presentation: Option<Box<super::EditBoxPresentation>>,
    /// Cold widget-specific state behind one allocation; Deref forwards access.
    pub cold: Box<FrameCold>,
}
/// Widget-specific state not touched by layout, strata or quad hot passes.
#[derive(Debug, Default)]
#[repr(C)]
pub struct FrameCold {
    /// Whether mouse clicks are enabled (SetMouseClickEnabled; EnableMouse sets both flags).
    pub mouse_enabled: bool,
    /// Whether mouse wheel events are enabled for this frame.
    pub mouse_wheel_enabled: bool,
    /// Whether hover/wheel motion scripts should still run while the frame is disabled.
    pub motion_scripts_while_disabled: bool,
    /// Whether gamepad button input is enabled for this frame.
    pub gamepad_button_enabled: bool,
    /// Whether gamepad stick input is enabled for this frame.
    pub gamepad_stick_enabled: bool,
    /// Whether mouse clicks propagate to parent frames.
    pub propagate_mouse_clicks: bool,
    /// Whether mouse motion propagates to parent frames.
    pub propagate_mouse_motion: bool,
    /// Whether hyperlinks propagate to parent frames.
    pub propagate_hyperlinks_to_parent: bool,
    /// Whether the links in this frame's text run hyperlink scripts.
    pub hyperlinks_enabled: bool,
    /// Mouse buttons that should click through this frame to underlying targets.
    pub pass_through_buttons: HashSet<String>,
    /// Hit rect insets (left, right, top, bottom) — shrinks the clickable area.
    pub hit_rect_insets: (f32, f32, f32, f32),
    /// Whether keyboard input is enabled for this frame.
    pub keyboard_enabled: bool,
    /// Whether keyboard input propagates to parent frames.
    pub propagate_keyboard_input: bool,
    /// Texture path (for Texture widgets).
    pub texture: Option<String>,
    /// Decoded source image dimensions in pixels, used by explicit texture slicing.
    pub texture_source_dimensions: Option<(u32, u32)>,
    pub texture_file_data_id: Option<i64>,
    /// Solid color texture (from SetColorTexture).
    pub color_texture: Option<Color>,
    /// Vertex color for textures (tinting).
    pub vertex_color: Option<super::VertexColor>,
    /// Vertex color gradient for textures.
    pub gradient: Option<Gradient>,
    /// Optional slot-zero FontString alpha gradient; only allocated on use.
    pub alpha_gradient: Option<Box<AlphaGradient>>,
    /// Text content (for FontString widgets).
    pub text: Option<String>,
    /// Pre-stripped text (WoW markup removed). Updated when `text` is set.
    pub text_stripped: Option<String>,
    /// Per-run colors for pre-stripped text, used for WoW inline color markup.
    pub text_segments: Vec<TextSegment>,
    /// Title text (for DefaultPanelTemplate frames).
    pub title: Option<String>,
    /// Text color for FontStrings.
    pub text_color: Color,
    /// `SetFixedColor(true)` pins the FontString color against state-driven
    /// updates (button highlight, disabled gray, theme switches). Explicit
    /// `SetTextColor` calls still apply.
    pub text_color_fixed: bool,
    /// `SetDesaturateEmbeddedTextures`: desaturate inline `|T`/`|A` textures.
    /// Stored only; inline textures are stripped by the text renderer.
    pub desaturate_embedded_textures: bool,
    /// Shadow color for FontStrings (defaults to transparent = no shadow).
    pub shadow_color: Color,
    /// Shadow offset (x, y) in pixels for FontStrings.
    pub shadow_offset: (f32, f32),
    /// Font name (for FontString widgets).
    pub font: Option<String>,
    /// Font size (for FontString widgets).
    pub font_size: f32,
    /// The size the font was loaded in, when `SetTextHeight` changed `font_size`
    /// since.
    pub loaded_font_size: Option<f32>,
    /// Font outline style (OUTLINE, THICKOUTLINE). Mirrors `font_flags`.
    pub font_outline: TextOutline,
    /// Canonical font flags for GetFont (all seven names, VERIFIED order).
    pub font_flags: FontFlags,
    /// Horizontal text justification (LEFT, CENTER, RIGHT).
    pub justify_h: TextJustify,
    /// Vertical text justification (TOP, MIDDLE, BOTTOM).
    pub justify_v: TextJustify,
    pub indented_word_wrap: bool,
    /// Font properties set on this FontString; its linked Font does not change them.
    pub explicit_font_properties: super::FontProperties,
    /// Named attributes (for secure frames, unit frames, etc.).
    pub attributes: super::FrameAttributes,
    /// Backdrop configuration.
    pub backdrop: Backdrop,
    /// Named child references (e.g., "Text" -> FontString child ID for CheckButtons).
    pub children_keys: HashMap<String, u64>,
    /// Key under which this frame is stored on its parent (e.g., "NormalTexture").
    pub parent_key: Option<String>,
    /// Only anonymous children declared by a runtime template forward descendant keys.
    pub anonymous_template_child: bool,
    pub movable: bool,
    pub resizable: bool,
    pub resize_bounds_min: (f32, f32),
    /// A zero width or height is no limit.
    pub resize_bounds_max: (f32, f32),
    pub user_placed: bool,
    pub dont_save_position: bool,
    pub registered_mouse_buttons: HashSet<String>,
    pub registered_click_buttons: HashSet<String>,
    pub registered_drag_buttons: HashSet<String>,
    pub highlight_locked: bool,
    pub ignoring_children_for_bounds: bool,
    /// Last requested/effective anchor propagation state, distinct from suppression.
    pub anchor_propagation: bool,
    /// True stops propagation as well as the entire branch below this region.
    pub anchor_propagation_guard: bool,
    /// Geometry projection of the Frame-family stored Window context.
    pub has_window_movement_context: bool,
    /// Host-supplied inputs for the UNKNOWN GameTooltip ancestor predicate.
    pub clamp_notification_ancestor_eligible: bool,
    pub clamp_geometry_aux: super::ClampGeometryAuxWord,
    pub clamp_notification_boundary: bool,
    /// Separate R88n.5r-q3.3 marks, independent from layout invalidation.
    pub clamp_secret_notified: bool,
    pub clamp_geometry_notified: bool,
    pub clamp_parent_notification_byte: u8,
    pub is_moving: bool,
    /// Whether the frame is currently being resized via StartSizing.
    pub is_sizing: bool,
    /// Which corner/edge is being dragged for sizing (e.g., BottomRight).
    pub sizing_point: crate::widget::AnchorPoint,
    /// Whether text should word-wrap (for FontString widgets).
    pub word_wrap: bool,
    /// Maximum number of lines to display (0 = unlimited, for FontString widgets).
    pub max_lines: u32,
    /// XML `bytes` of a FontString (0 = no limit).
    pub text_byte_limit: u32,
    /// Text scale factor (for FontString widgets).
    pub text_scale: f64,
    pub font_string_scale_animation_mode: u8,
    /// The last `SetSmoothScaling` or XML `smoothScaling` value.
    pub font_string_smooth_scaling: bool,
    /// The line height is the unrounded font height, not the rounded face
    /// height. Never cleared once set (answer 211).
    pub font_string_exact_line_height: bool,
    /// Normal texture path (for Button widgets).
    pub normal_texture: Option<String>,
    /// Normal texture UV coords (left, right, top, bottom) for atlas-based buttons.
    pub normal_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Pushed texture path (for Button widgets).
    pub pushed_texture: Option<String>,
    /// Pushed texture UV coords for atlas-based buttons.
    pub pushed_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Highlight texture path (for Button widgets).
    pub highlight_texture: Option<String>,
    /// Highlight texture UV coords for atlas-based buttons.
    pub highlight_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Disabled texture path (for Button widgets).
    pub disabled_texture: Option<String>,
    /// Disabled texture UV coords for atlas-based buttons.
    pub disabled_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Checked texture path (for CheckButton widgets).
    pub checked_texture: Option<String>,
    /// Checked texture UV coords for atlas-based check buttons.
    pub checked_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Disabled-checked texture path (for CheckButton widgets).
    pub disabled_checked_texture: Option<String>,
    /// Disabled-checked texture UV coords for atlas-based check buttons.
    pub disabled_checked_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Left cap texture for 3-slice buttons.
    pub left_texture: Option<String>,
    /// Middle (stretchable) texture for 3-slice buttons.
    pub middle_texture: Option<String>,
    /// Right cap texture for 3-slice buttons.
    pub right_texture: Option<String>,
    /// Draw layer for regions (textures/fontstrings).
    pub draw_layer: DrawLayer,
    /// Sub-layer within draw layer (for fine-grained ordering).
    pub draw_sub_layer: i32,
    /// Place in the child list of the parent: creation, a new parent, or the XML
    /// place of a button slot. See `docs/specs/region-draw-order.md`.
    pub region_order: u64,
    /// On the counter of `region_order`. A frame: when it last became visible, or its
    /// creation. A region: when it last changed from hidden to shown, 0 if that did not
    /// happen since it was created or got its parent.
    pub show_order: u64,
    /// Place in the mouse list: at a full tie the earlier entry takes input. Set
    /// at creation, when the frame is shown and when it enters the hit grid.
    pub mouse_entry: u64,
    /// Parent-controlled disabled region layers.
    pub disabled_draw_layers: BTreeSet<DrawLayer>,
    /// Tile texture horizontally.
    pub horiz_tile: bool,
    /// Horizontal and vertical wrap modes for UVs outside 0..1.
    pub wrap_modes: [super::WrapMode; 2],
    /// `filterMode` of `SetTexture` and `SetAtlas`.
    pub texture_filter: super::TextureFilter,
    /// Tile texture vertically.
    pub vert_tile: bool,
    /// Texture coordinates (left, right, top, bottom), relative to the atlas entry if there is one.
    /// `None` is the whole picture. `file_tex_coords` maps them to the file.
    pub tex_coords: Option<(f32, f32, f32, f32)>,
    /// Raw 8-arg SetTexCoord values: [ULx, ULy, LLx, LLy, URx, URy, LRx, LRy].
    /// Stored when 8-arg SetTexCoord is called, used by tiling code to detect
    /// UV-based repeat tiling (BackdropTemplateMixin) where values >1.0 encode repeat counts.
    pub tex_coords_quad: Option<[f32; 8]>,
    /// Atlas base texture coordinates — the sub-region on the texture file.
    pub atlas_tex_coords: Option<(f32, f32, f32, f32)>,
    /// Atlas name (if set via SetAtlas).
    pub atlas: Option<String>,
    /// NineSlice layout type (e.g., "PortraitFrameTemplate", "ButtonFrameTemplateNoPortrait").
    pub nine_slice_layout: Option<String>,
    /// Nine-slice atlas kit (detected from SetAtlas when name is a kit prefix).
    pub nine_slice_atlas: Option<NineSliceAtlasInfo>,
    /// Horizontal three-slice caps for stretched atlas textures.
    /// (left_cap_px, right_cap_px, atlas_entry_width_px)
    pub three_slice_h: Option<(f32, f32, f32)>,
    /// Raw WoW blend mode string from SetBlendMode/XML (e.g. "ADD", "MOD").
    pub alpha_mode: Option<String>,
    /// Blend mode for texture rendering (Alpha or Additive).
    pub blend_mode: BlendMode,
    /// Whether texture sampling should snap to the pixel grid.
    pub snap_to_pixel_grid: bool,
    /// Bias applied to texel snapping for textures.
    pub texel_snapping_bias: f32,
    /// Manually configured nine-slice margins (left, right, top, bottom).
    pub texture_slice_margins: (f32, f32, f32, f32),
    /// Manually configured nine-slice mode.
    pub texture_slice_mode: i32,
    /// Whether this frame receives ALL events (set by RegisterAllEvents).
    pub register_all_events: bool,
    /// Whether this frame clips its children to its bounds.
    pub clips_children: bool,
    /// Whether this frame should behave like a frame buffer for texture rotation APIs.
    pub is_frame_buffer: bool,
    /// Stored Minimap blip atlas/texture asset.
    pub minimap_blip_texture: Option<String>,
    /// FogOfWar background asset rendered by FogOfWarFrame.
    pub fog_of_war_background_atlas: Option<String>,
    /// FogOfWar mask asset configured on FogOfWarFrame.
    pub fog_of_war_mask_atlas: Option<String>,
    /// FogOfWar mask scalar configured on FogOfWarFrame.
    pub fog_of_war_mask_scalar: Option<f32>,
    /// UiMapID currently bound to this FogOfWarFrame.
    pub fog_of_war_ui_map_id: Option<i32>,
    /// Stored Minimap mask asset.
    pub minimap_mask_texture: Option<String>,
    /// Stored Minimap icon texture asset.
    pub minimap_icon_texture: Option<String>,
    /// `Minimap:SetIconScale` value. No minimap icons are drawn.
    pub minimap_icon_scale: f32,
    /// Stored Minimap player arrow texture asset.
    pub minimap_player_texture: Option<String>,
    /// Stored Minimap POI arrow texture asset.
    pub minimap_poi_arrow_texture: Option<String>,
    /// Stored Minimap corpse POI arrow texture asset.
    pub minimap_corpse_poi_arrow_texture: Option<String>,
    /// Stored Minimap static POI arrow texture asset.
    pub minimap_static_poi_arrow_texture: Option<String>,
    /// Latest Minimap ping position in normalized map coordinates.
    pub minimap_ping_position: Option<(f32, f32)>,
    /// Monotonic revision bumped by UpdateBlips().
    pub minimap_blip_update_revision: u64,
    /// Stored Minimap quest blob inside style.
    pub quest_blob_inside: MinimapBlobLayerStyle,
    /// Stored Minimap quest blob outside style.
    pub quest_blob_outside: MinimapBlobLayerStyle,
    /// Stored Minimap quest blob ring style.
    pub quest_blob_ring: MinimapBlobRingStyle,
    /// Stored Minimap task blob inside style.
    pub task_blob_inside: MinimapBlobLayerStyle,
    /// Stored Minimap task blob outside style.
    pub task_blob_outside: MinimapBlobLayerStyle,
    /// Stored Minimap task blob ring style.
    pub task_blob_ring: MinimapBlobRingStyle,
    /// Stored Minimap archaeology blob inside style.
    pub arch_blob_inside: MinimapBlobLayerStyle,
    /// Stored Minimap archaeology blob outside style.
    pub arch_blob_outside: MinimapBlobLayerStyle,
    /// Stored Minimap archaeology blob ring style.
    pub arch_blob_ring: MinimapBlobRingStyle,
    /// Whether this texture is a MaskTexture (should not render).
    pub is_mask: bool,
    /// Mask texture IDs applied to this texture (for circular clipping etc.).
    pub mask_textures: Vec<u64>,
    /// The mask texture that `SetMask` made. It is in use while `mask_textures` holds it.
    pub own_mask: Option<u64>,
    /// Texture rotation in radians (for SetRotation on Texture widgets).
    pub rotation: f32,
    /// Normalized pivot of `rotation`; y counts up from the bottom edge.
    pub rotation_point: (f32, f32),
    /// Lazily allocated model, actor, scene, and player-model state.
    pub model_state: Option<Box<ModelWidgetState>>,
    /// MovieFrame subtitle preference; playback and subtitles are not rendered.
    pub movie_subtitles_enabled: bool,
    /// Whether mouse motion (hover, OnEnter/OnLeave) is enabled (SetMouseMotionEnabled).
    pub mouse_motion_enabled: bool,
    /// User-set frame ID (from XML `id` attribute or SetID()).
    pub user_id: i32,
    /// Button state: 0=NORMAL, 1=PUSHED (set by SetButtonState and by the mouse).
    pub button_state: u8,
    /// Second argument of SetButtonState: the mouse does not change the state.
    pub button_state_locked: bool,
    /// Text offset applied while a button is visually pressed.
    pub pushed_text_offset: (f32, f32),
    // --- Slider fields ---
    /// Current slider value.
    pub slider_value: f64,
    /// Slider minimum value.
    pub slider_min: f64,
    /// Slider maximum value.
    pub slider_max: f64,
    /// Slider step size.
    pub slider_step: f64,
    /// Slider orientation ("HORIZONTAL" or "VERTICAL").
    pub slider_orientation: String,
    /// Whether slider obeys step on drag.
    pub slider_obey_step_on_drag: bool,
    /// Number of steps per page for slider.
    pub slider_steps_per_page: i32,
    /// ScrollController-compatible position for slider-backed scrollbars.
    pub slider_scroll_percentage: f64,
    /// ScrollController-compatible visible extent percentage.
    pub slider_visible_extent_percentage: f64,
    /// ScrollController-compatible pan extent percentage.
    pub slider_pan_extent_percentage: f64,

    // --- StatusBar fields ---
    /// Current statusbar value.
    pub statusbar_value: f64,
    /// Whether the statusbar ever got a value from XML or Lua.
    pub statusbar_has_value: bool,
    /// Whether the statusbar ever got a range from XML or Lua. Without one it takes no value.
    pub statusbar_has_range: bool,
    /// `Enum.StatusBarTimerDirection` of the duration that drives the bar instead of a value.
    pub statusbar_timer_direction: Option<u8>,
    /// StatusBar minimum value.
    pub statusbar_min: f64,
    /// StatusBar maximum value.
    pub statusbar_max: f64,
    /// Currently displayed interpolated status bar value.
    pub statusbar_interpolated_value: f64,
    /// Target value when the status bar is interpolating.
    pub statusbar_interpolation_target: Option<f64>,
    /// StatusBar bar texture child ID (set by SetStatusBarTexture).
    pub statusbar_bar_id: Option<u64>,
    /// This texture is the state texture of its button or the thumb of its slider, not only a
    /// child with the key of that slot.
    pub is_slot_texture: bool,
    /// Whether the bar texture is rotated by a quarter turn.
    pub statusbar_rotates_texture: bool,
    /// StatusBar desaturation amount in the normalized 0..1 range.
    pub statusbar_desaturation: f64,
    /// Numeric Enum.StatusBarFillStyle value (0..3).
    pub statusbar_fill_style: u8,
    /// StatusBar orientation ("HORIZONTAL" or "VERTICAL").
    pub statusbar_orientation: String,

    // --- EditBox fields ---
    /// Pending OnTextChanged origin: None = no change, Some(user_input) = pending.
    pub editbox_pending_text_change: Option<bool>,
    /// Cursor position in editbox.
    pub editbox_cursor_pos: i32,
    /// Maximum letters allowed (0 = unlimited).
    pub editbox_max_letters: i32,
    /// Maximum bytes allowed (0 = unlimited).
    pub editbox_max_bytes: i32,
    /// Whether editbox is multi-line.
    pub editbox_multi_line: bool,
    /// Whether editbox auto-focuses.
    pub editbox_auto_focus: bool,
    /// Whether editbox is numeric-only.
    pub editbox_numeric: bool,
    /// Whether editbox masks input as password.
    pub editbox_password: bool,
    /// Cursor blink speed in seconds.
    pub editbox_blink_speed: f64,
    /// History slots: None is unused; Some("") is a stored empty entry.
    pub editbox_history: Vec<Option<String>>,
    /// Wrath capacity (zero disables); other profiles retain their existing limit semantics.
    pub editbox_history_max: i32,
    /// Wrath's shared insertion/navigation index.
    pub editbox_history_cursor: usize,
    /// Text insets (left, right, top, bottom).
    pub editbox_text_insets: (f32, f32, f32, f32),
    /// Additional distance between rendered text lines, set by `SetSpacing`.
    pub text_line_spacing: f32,
    /// Whether to count invisible letters.
    pub editbox_count_invisible_letters: bool,
    /// Whether the editbox is currently in IME composition mode.
    pub editbox_in_ime_composition_mode: bool,
    /// Whether only alphabetic input should be accepted.
    pub editbox_alphabetic_only: bool,
    /// Whether alt+arrow mode is enabled.
    pub editbox_alt_arrow_key_mode: bool,
    /// Whether numeric input should use the full range behavior.
    pub editbox_numeric_full_range: bool,
    /// Whether the text is marked as secure.
    pub editbox_secure_text: bool,
    /// XML-declared host reference for the editbox.
    pub editbox_secure_reference_key: Option<String>,
    /// Whether SetText should be disabled for the editbox.
    pub editbox_security_disable_set_text: bool,
    /// Whether paste is disabled for the editbox.
    pub editbox_security_disable_paste: bool,
    /// Maximum number of visible text bytes (0 = unlimited).
    pub editbox_visible_text_byte_limit: i32,
    /// Current input language identifier.
    pub editbox_input_language: String,
    /// Currently highlighted text range as character offsets.
    pub editbox_highlight_range: Option<(i32, i32)>,
    /// Highlight color for selected text.
    pub editbox_highlight_color: Color,
    /// Whether this EditBox currently has keyboard focus.
    pub editbox_focused: bool,

    // --- ScrollFrame fields ---
    /// Scroll child frame ID.
    pub scroll_child_id: Option<u64>,
    /// Cached scroll child subtree bounds after UpdateScrollChildRect().
    pub scroll_child_rect_size: Option<(f32, f32)>,
    /// Horizontal scroll offset.
    pub scroll_horizontal: f64,
    /// Vertical scroll offset.
    pub scroll_vertical: f64,

    // --- Cooldown fields ---
    /// Cooldown start time: seconds of the UI clock, or Unix seconds.
    pub cooldown_start: f64,
    /// Set by `SetCooldownUNIX`: `cooldown_start` is Unix time and the end
    /// follows the server time in whole seconds.
    pub cooldown_unix: bool,
    /// Cooldown duration in seconds, divided by `cooldown_mod_rate`.
    pub cooldown_duration: f64,
    /// Whether cooldown is reversed.
    pub cooldown_reverse: bool,
    /// Whether to draw the swipe animation.
    pub cooldown_draw_swipe: bool,
    /// Whether to draw the edge highlight.
    pub cooldown_draw_edge: bool,
    /// Whether to draw the bling animation at end.
    pub cooldown_draw_bling: bool,
    /// Whether to hide countdown numbers.
    pub cooldown_hide_countdown: bool,
    /// Optional swipe fill texture path.
    pub cooldown_swipe_texture: Option<String>,
    /// Optional edge overlay texture path.
    pub cooldown_edge_texture: Option<String>,
    /// Optional bling overlay texture path.
    pub cooldown_bling_texture: Option<String>,
    /// End of the bling after a finished cooldown, in seconds of the UI clock.
    pub cooldown_bling_end: Option<f64>,
    /// Countdown display duration in milliseconds, unaffected by modRate.
    pub cooldown_display_duration_ms: f64,
    /// Cooldown modRate value from SetCooldown* APIs.
    pub cooldown_mod_rate: f64,
    /// Edge highlight scale factor.
    pub cooldown_edge_scale: f64,
    /// Whether edge rendering should use a circular clip.
    pub cooldown_use_circular_edge: bool,
    /// Threshold in seconds at which countdown text switches to abbreviated output.
    pub cooldown_countdown_abbrev_threshold_seconds: f64,
    /// Stored milliseconds-display threshold in seconds; no rendering behavior modeled.
    pub cooldown_countdown_milliseconds_threshold_seconds: f64,
    /// Text shows only if `cooldown_duration` is longer than this, in milliseconds.
    pub cooldown_min_countdown_duration_ms: f64,
    /// Whether countdown text should use aura-style display rules.
    pub cooldown_use_aura_display_time: bool,
    /// Edge highlight color.
    pub cooldown_edge_color: Color,
    /// UV range for cooldown swipe atlases: (low_x, low_y, high_x, high_y).
    pub cooldown_tex_coord_range: Option<(f32, f32, f32, f32)>,
    /// Countdown font string child used by GetCountdownFontString.
    pub cooldown_countdown_font_string_id: Option<u64>,
    /// The Texture region that draws the edge of a Cooldown.
    pub cooldown_edge_region_id: Option<u64>,
    /// Whether private Lua registry storage holds a live countdown formatter.
    pub cooldown_has_countdown_formatter: bool,
    /// Trusted renderer-only text; never assigned to Lua-readable child text.
    pub cooldown_formatted_countdown_text: Option<String>,
    /// Whether cooldown is paused.
    pub cooldown_paused: bool,

    // --- Line fields ---
    /// Line start anchor (for Line widgets).
    pub line_start: Option<LineAnchor>,
    /// Line end anchor (for Line widgets).
    pub line_end: Option<LineAnchor>,
    /// Line thickness in pixels (for Line widgets).
    pub line_thickness: f32,
    /// Extra width of the pointer area of a Line (`SetHitRectThickness`).
    pub line_hit_thickness: f32,
    /// What Line animations currently change in the drawing.
    pub line_presentation: LinePresentation,

    // --- Rendering effect fields ---
    /// Whether this texture/frame is desaturated (greyscale).
    pub desaturated: bool,

    /// Index into `SimState.addons` identifying which addon owns this frame.
    /// Set during frame creation based on `SimState.loading_addon_index`.
    pub owner_addon: Option<u16>,
    /// File and line captured by Retail `CreateTexture` at object creation.
    pub source_location: Option<String>,

    /// Whether `CreateFrame` supplied `UIParent` for a missing parent. Such a parent does not
    /// give its name to `$parent`.
    pub default_parent: bool,

    /// Whether this frame is forbidden (secure-restricted, e.g. created inside ScopedModifier forbidden="true").
    /// Forbidden frames are exposed as proxy tables in _G with a "Forbidden" metatable.
    pub forbidden: bool,
    /// Set by `SetForbidden` (native bit 0x2): a frame with this parent becomes forbidden too. The
    /// XML scope and `CreateForbiddenFrame` do not set it (clean-room answer 435).
    pub forbids_child_frames: bool,
    /// Explicit full-lockdown flag, separate from ordinary forbidden state.
    pub full_lockdown: bool,
    /// Native access-allowed flag; absence also means fully locked down.
    pub access_allowed: bool,
    /// Owned native forbidden aspects, including inherited and implied aspects.
    pub forbidden_aspects: u64,
    /// Owned aspects that propagate through parent-child relationships.
    pub inheritable_forbidden_aspects_parent: u64,
    /// Owned aspects that propagate through anchor dependencies.
    pub inheritable_forbidden_aspects_layout: u64,

    /// Conditional access restrictions applied to this object, independent of forbidden state.
    pub access_restrictions: u32,

    /// Whether this frame is protected (inherits SecureFrameTemplate).
    /// Protected frames can use secure handler execution (SecureHandlerExecute, SetFrameRef, etc.).
    pub is_protected: bool,

    /// Whether this frame marks script-visible values as secret.
    pub prevent_secret_values: bool,

    /// Secret-aspect bits explicitly recorded on this object.
    pub explicit_secret_aspects: u32,

    /// Supplied anchoring secrecy, independent of prevention and recorded aspects.
    /// WM61 S6 establishes the reader; native writers remain unknown.
    pub is_anchoring_secret: bool,

    /// ID of the frame that owns this tooltip (set via `SetOwner`).
    ///
    /// `None` when the tooltip is not bound to any frame. Blizzard code
    /// reads this via `GetOwner()` (returns the owning frame) and
    /// `IsOwned(frame)` (checks identity) to decide whether to refresh or
    /// clear tooltip contents.
    pub tooltip_owner_id: Option<u64>,

    /// Whether this texture requests blocking (synchronous) loads.
    /// Stored for round-trip via SetBlockingLoadsRequested / IsBlockingLoadRequested.
    pub blocking_loads_requested: bool,

    /// Per-vertex offset overrides set by SetVertexOffset.
    /// Index 0..3 correspond to the four corners (TL, BL, TR, BR).
    /// None when no overrides have been set.
    pub vertex_offsets: Option<[(f32, f32); 4]>,
}

impl Frame {
    /// The only level change of an existing frame: a fixed level stays and
    /// ends the update for the descendants. Returns whether the level is set.
    pub fn move_level(&mut self, level: i32) -> bool {
        if self.has_fixed_frame_level {
            return false;
        }
        self.frame_level = level;
        true
    }

    /// The level this frame gets from a parent on `parent_level`.
    pub fn level_under(&self, parent_level: i32) -> i32 {
        if self.uses_parent_level {
            parent_level
        } else {
            parent_level + self.frame_level_offset.unwrap_or(1)
        }
    }
}

impl std::ops::Deref for Frame {
    type Target = FrameCold;

    fn deref(&self) -> &FrameCold {
        &self.cold
    }
}

impl std::ops::DerefMut for Frame {
    fn deref_mut(&mut self) -> &mut FrameCold {
        &mut self.cold
    }
}

// The `frame_defaults!` macro lives in `frame_defaults.rs` (included here
// so it shares the same scope as the struct definition).
include!("frame_defaults.rs");

impl Default for Frame {
    fn default() -> Self {
        let id = next_widget_id();
        frame_defaults!(id)
    }
}

/// 1 UI unit, the least width and height of a FontString region (answer 217).
pub(crate) const MINIMUM_FONTSTRING_EXTENT: f32 = 1.0;

impl Frame {
    /// Elapsed cooldown time at `elapsed_secs` of the UI clock, divided by the
    /// rate like `cooldown_duration`, so the rate does not move the end. Unix
    /// mode ignores that clock and changes at most once per second.
    pub fn cooldown_elapsed_since_start(&self, elapsed_secs: f64) -> f64 {
        let now = if self.cooldown_unix {
            crate::server_time::server_time_seconds().floor()
        } else {
            elapsed_secs
        };
        let elapsed = (now - self.cooldown_start).max(0.0) / self.cooldown_mod_rate;
        if self.cooldown_unix {
            elapsed.round()
        } else {
            elapsed
        }
    }

    pub fn cooldown_remaining_seconds(&self, elapsed_secs: f64) -> Option<f64> {
        if self.cooldown_hide_countdown || self.cooldown_duration <= 0.0 {
            return None;
        }
        let remaining =
            (self.cooldown_duration - self.cooldown_elapsed_since_start(elapsed_secs)).max(0.0);
        if remaining <= 0.0
            || self.cooldown_duration * 1000.0 <= self.cooldown_min_countdown_duration_ms
        {
            return None;
        }
        Some(remaining)
    }
}

impl Frame {
    pub fn is_fully_locked_down(&self) -> bool {
        self.full_lockdown || !self.access_allowed
    }

    /// The effect of `SetForbidden`.
    pub(crate) fn set_forbidden(&mut self, forbidden: bool) {
        self.forbidden = forbidden;
        self.forbids_child_frames = forbidden;
    }

    pub(crate) fn editbox_selection(&self) -> Option<std::ops::Range<usize>> {
        self.editbox_highlight_range
            .and_then(|(start, end)| (start != end).then(|| start as usize..end as usize))
    }

    pub(crate) fn take_editbox_selection(&mut self) -> Option<std::ops::Range<usize>> {
        let selection = self.editbox_selection();
        self.editbox_highlight_range = None;
        selection
    }

    /// `tex_coords` as a part of the texture file.
    pub fn file_tex_coords(&self) -> Option<(f32, f32, f32, f32)> {
        let (Some(entry), Some(inner)) = (self.atlas_tex_coords, self.tex_coords) else {
            return self.tex_coords.or(self.atlas_tex_coords);
        };
        let (width, height) = (entry.1 - entry.0, entry.3 - entry.2);
        Some((
            entry.0 + inner.0 * width,
            entry.0 + inner.1 * width,
            entry.2 + inner.2 * height,
            entry.2 + inner.3 * height,
        ))
    }

    /// The stored rectangle when it is valid. A region without one is not drawn, takes
    /// no mouse and clips everything below it away. An ancestor has no part in this.
    pub fn placed_rect(&self) -> Option<crate::LayoutRect> {
        self.layout_rect.filter(|_| self.laid_out_valid)
    }

    /// Own shown state after roleset filtering; ancestors are not consulted.
    pub fn is_displayed(&self) -> bool {
        self.visible && !self.roleset_filtered
    }

    pub fn model_state(&self) -> &ModelWidgetState {
        static DEFAULT: OnceLock<ModelWidgetState> = OnceLock::new();
        self.model_state
            .as_deref()
            .unwrap_or_else(|| DEFAULT.get_or_init(ModelWidgetState::default))
    }

    pub fn model_state_mut(&mut self) -> &mut ModelWidgetState {
        self.model_state
            .get_or_insert_with(|| Box::new(ModelWidgetState::default()))
    }

    pub fn existing_model_state_mut(&mut self) -> Option<&mut ModelWidgetState> {
        self.model_state.as_deref_mut()
    }

    pub fn update_model_state(
        &mut self,
        value_is_non_default: bool,
        update: impl FnOnce(&mut ModelWidgetState),
    ) {
        if value_is_non_default || self.model_state.is_some() {
            update(self.model_state_mut());
        }
    }

    pub fn new(widget_type: WidgetType, name: Option<String>, parent_id: Option<u64>) -> Self {
        let mut frame = Self {
            widget_type,
            name,
            parent_id,
            ..Default::default()
        };
        frame.clips_children = false;
        frame.initialize_for_type();
        frame
    }

    /// The defaults that only one object type has.
    fn initialize_for_type(&mut self) {
        self.initialize_input_for_type();
        if self.widget_type == WidgetType::GameTooltip {
            self.frame_strata = FrameStrata::Tooltip;
            self.has_fixed_frame_strata = true;
        }
        if self.widget_type == WidgetType::EditBox {
            self.initialize_editbox();
        }
        if self.widget_type == WidgetType::FontString {
            self.initialize_font_string();
        }
    }

    /// The input a new object takes (`docs/specs/frame-input.md`). The wheel
    /// is off for every type. SimpleHTML takes its links, not the mouse.
    fn initialize_input_for_type(&mut self) {
        self.set_mouse_enabled(matches!(
            self.widget_type,
            WidgetType::Button
                | WidgetType::CheckButton
                | WidgetType::EditBox
                | WidgetType::Slider
                | WidgetType::ColorSelect
        ));
        self.keyboard_enabled = self.widget_type == WidgetType::EditBox;
        self.hyperlinks_enabled = self.widget_type == WidgetType::SimpleHTML;
    }

    fn initialize_font_string(&mut self) {
        self.width = 1.0;
        self.height = 1.0;
        self.width_is_text_auto = true;
        self.height_is_text_auto = true;
    }

    /// The extent of a dimension whose stored or measured size is `size`: a
    /// FontString is at least 1 UI unit wide and high, in its own units, also
    /// with a smaller explicit size (answers 217 and 219).
    pub(crate) fn minimum_extent(&self, size: f32) -> f32 {
        if self.widget_type == WidgetType::FontString {
            size.max(MINIMUM_FONTSTRING_EXTENT)
        } else {
            size
        }
    }

    /// Whether `SetSecurityDisableSetText` blocks Lua text writes to this box (VERIFIED for
    /// Retail, PTR, Mists and Forever, INFERRED for Era and Anniversary, clean-room 266). The
    /// Wrath client has no such method (INFERRED).
    pub(crate) fn editbox_rejects_lua_text(&self) -> bool {
        crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath
            && self.widget_type == WidgetType::EditBox
            && self.editbox_security_disable_set_text
    }

    /// Whether anchors fix both edges, horizontally and vertically.
    pub(crate) fn anchored_spans(&self) -> (bool, bool) {
        use AnchorPoint::{Bottom, BottomLeft, BottomRight, Left, Right, Top, TopLeft, TopRight};
        let has = |points: [AnchorPoint; 3]| {
            self.anchors
                .iter()
                .any(|anchor| points.contains(&anchor.point))
        };
        (
            has([TopLeft, Left, BottomLeft]) && has([TopRight, Right, BottomRight]),
            has([TopLeft, Top, TopRight]) && has([BottomLeft, Bottom, BottomRight]),
        )
    }

    pub(crate) fn has_no_text(&self) -> bool {
        self.text.as_deref().is_none_or(str::is_empty) && self.text_segments.is_empty()
    }

    /// The clients with the measured item 45 invalidation and exact extents.
    pub(crate) fn uses_item45_fontstring_measurement(&self) -> bool {
        cfg!(any(
            feature = "retail-12-1-5",
            feature = "client-wowforever"
        )) && self.widget_type == WidgetType::FontString
    }

    fn initialize_editbox(&mut self) {
        // The client starts EditBox text at the left, unlike FontString.
        self.justify_h = TextJustify::Left;
        // VERIFIED R88h259 (Retail 70688 and Forever 70707): pending flag 2,
        // user-input origin flag 16 clear. Delivery uses the existing queue.
        if cfg!(any(
            feature = "retail-12-1-5",
            feature = "client-wowforever"
        )) {
            self.editbox_pending_text_change = Some(false);
        }
    }

    /// EnableMouse: clicks and motion together.
    pub fn set_mouse_enabled(&mut self, enable: bool) {
        self.mouse_enabled = enable;
        self.mouse_motion_enabled = enable;
    }

    /// Whether the frame takes part in click or hover hit testing.
    /// INFERRED: either click or motion input qualifies; EditBoxes always do.
    pub fn accepts_mouse(&self) -> bool {
        self.mouse_enabled || self.mouse_motion_enabled || self.widget_type == WidgetType::EditBox
    }

    /// False only after `Disable` or `SetEnabled(false)`.
    pub fn is_enabled(&self) -> bool {
        !matches!(
            self.attributes.get("__enabled"),
            Some(AttributeValue::Boolean(false))
        )
    }

    /// The checked value of a CheckButton.
    pub fn is_checked(&self) -> bool {
        matches!(
            self.attributes.get("__checked"),
            Some(AttributeValue::Boolean(true))
        )
    }

    /// Whether the frame runs `OnEnter` and `OnLeave`: a disabled button needs
    /// `SetMotionScriptsWhileDisabled`.
    pub fn allows_motion_scripts(&self) -> bool {
        self.is_enabled() || self.motion_scripts_while_disabled
    }

    /// The pointer can be on a hyperlink of this frame's text. A link needs no
    /// mouse input (clean-room answer 199a).
    pub fn takes_hyperlinks(&self) -> bool {
        self.hyperlinks_enabled || self.propagate_hyperlinks_to_parent
    }

    pub fn has_hit_grid_input(&self) -> bool {
        self.accepts_mouse() || self.mouse_wheel_enabled || self.takes_hyperlinks()
    }

    pub(crate) fn fits_simple_html_contents(&self) -> bool {
        self.simple_html
            .as_ref()
            .is_some_and(|html| html.resize_to_fit_contents)
    }

    /// Opposing horizontal edges override even a previously measured text width.
    pub(crate) fn has_pinned_horizontal_span(&self) -> bool {
        self.anchors
            .iter()
            .any(|anchor| anchor.point.pins_left_edge())
            && self
                .anchors
                .iter()
                .any(|anchor| anchor.point.pins_right_edge())
    }

    pub fn text_width_is_constrained(&self) -> bool {
        !self.width_is_text_auto || self.has_pinned_horizontal_span()
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        self.height_is_text_auto = false;
    }

    pub fn set_point(
        &mut self,
        point: AnchorPoint,
        relative_to_id: Option<usize>,
        relative_point: AnchorPoint,
        x_offset: f32,
        y_offset: f32,
    ) {
        self.upsert_anchor(Anchor {
            point,
            relative_to_id,
            relative_point,
            x_offset,
            y_offset,
        });
    }

    /// Replace an existing anchor with the same point, or append a new one.
    fn upsert_anchor(&mut self, anchor: Anchor) {
        if let Some(existing) = self.anchors.iter_mut().find(|a| a.point == anchor.point) {
            *existing = anchor;
        } else {
            self.anchors.push(anchor);
        }
    }

    pub(crate) fn has_frame_carrier(&self) -> bool {
        !matches!(
            self.widget_type,
            WidgetType::FontString | WidgetType::Texture | WidgetType::Line
        )
    }

    pub fn effective_screen_clamp(&self) -> bool {
        self.clamped_to_screen
            && (!crate::client_profile::ACTIVE.uses_retail_model() || !self.screen_clamp_suppressed)
    }

    pub fn clear_all_points(&mut self) {
        self.anchors.clear();
        self.secret_anchor_points.clear();
    }

    pub fn register_event(&mut self, event: &str) {
        self.registered_events.insert(event.to_string());
    }

    pub fn unregister_event(&mut self, event: &str) {
        self.registered_events.remove(event);
    }

    pub fn is_registered_for_event(&self, event: &str) -> bool {
        self.register_all_events || self.registered_events.contains(event)
    }

    pub fn is_draw_layer_enabled(&self, layer: DrawLayer) -> bool {
        !self.disabled_draw_layers.contains(&layer)
    }

    pub fn set_draw_layer_enabled(&mut self, layer: DrawLayer, enabled: bool) {
        if enabled {
            self.disabled_draw_layers.remove(&layer);
        } else {
            self.disabled_draw_layers.insert(layer);
        }
    }
}

pub use super::frame_enums::{DrawLayer, FrameStrata};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_frame_defaults_clips_children_false() {
        let frame = Frame::new(WidgetType::ScrollFrame, None, None);
        assert!(
            !frame.clips_children,
            "ScrollFrame should not clip children by default (clipChildren defaults to false per XSD)"
        );
    }

    #[test]
    fn regular_frame_defaults_clips_children_false() {
        let frame = Frame::new(WidgetType::Frame, None, None);
        assert!(
            !frame.clips_children,
            "Regular Frame should not clip children by default"
        );
    }
}
