//! Type definitions used by Frame: colors, gradients, model state, minimap blobs, text, backdrop.

use super::{AnchorPoint, DrawLayer};

/// Attribute value stored on frames.
///
/// Scalar types (`String`, `Number`, `Boolean`) are stored inline. Lua
/// reference types (tables, functions, userdata) that WoW attributes must
/// also support — Blizzard uses `SetAttribute` + `OnAttributeChanged` as a
/// secure message bus, passing tables and closures across the taint
/// barrier — are stored in a Lua registry table and referenced here by
/// key. See `text_attribute_event::val_to_attribute`.
#[derive(Debug, Clone)]
pub enum AttributeValue {
    String(String),
    Number(f64),
    Boolean(bool),
    /// Key into the `__wow_attr_refs__` registry table.
    LuaRef(String),
    Nil,
}

/// RGBA color value.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

/// A piece of a text. Without a color of its own it has the color of the text.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSegment {
    pub text: String,
    pub color: Option<Color>,
}

/// Convert a Texture alpha scalar to the native byte representation.
pub fn texture_alpha_byte(alpha: f32) -> u8 {
    (alpha.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Widen a stored Texture alpha byte using the native float32 reciprocal.
pub fn texture_alpha_from_byte(alpha: u8) -> f32 {
    f32::from(alpha) * f32::from_bits(0x3b80_8081)
}

/// Vertex color gradient (VERTICAL or HORIZONTAL).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    /// true = vertical (min at bottom, max at top), false = horizontal (min at left, max at right).
    pub vertical: bool,
    pub min_color: Color,
    pub max_color: Color,
}

/// Stored alpha-gradient span in letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaGradient {
    pub start: i32,
    pub length: i32,
}

impl AlphaGradient {
    /// A negative start is stored, but it changes no letter (answer 447).
    pub fn applies(self) -> bool {
        self.start >= 0 && self.length > 0
    }

    /// Alpha of the left and the right edge of a letter of a text with alpha `alpha`.
    /// Each letter falls by two steps of `alpha / length`, in whole alpha bytes (answer 447).
    pub fn edge_alphas(self, letter: i32, alpha: f32) -> [f32; 2] {
        let past_start = letter - self.start;
        if past_start < 0 {
            return [alpha; 2];
        }
        if past_start >= self.length {
            return [0.0; 2];
        }
        let full = (alpha * f32::from(u8::MAX)).round() as i32;
        let step = full / self.length;
        [2 * past_start, 2 * past_start + 1]
            .map(|steps| (full - steps * step).max(0) as f32 / f32::from(u8::MAX))
    }
}

#[derive(Debug, Clone, Default)]
pub struct MinimapBlobLayerStyle {
    pub texture: Option<String>,
    pub alpha: f64,
}

#[derive(Debug, Clone, Default)]
pub struct MinimapBlobRingStyle {
    pub texture: Option<String>,
    pub alpha: f64,
    pub scalar: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelCameraState {
    pub distance: f32,
    pub facing: f32,
    pub target: (f32, f32, f32),
    pub roll: f32,
}

impl Default for ModelCameraState {
    fn default() -> Self {
        Self {
            distance: 0.0,
            facing: 0.0,
            target: (0.0, 0.0, 0.0),
            roll: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelTransformState {
    pub scale: f32,
    pub position: (f32, f32, f32),
    pub facing: f32,
    pub camera: ModelCameraState,
}

impl Default for ModelTransformState {
    fn default() -> Self {
        Self {
            scale: 1.0,
            position: (0.0, 0.0, 0.0),
            facing: 0.0,
            camera: ModelCameraState::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelAppearanceState {
    pub display_info: Option<i32>,
    pub creature_id: Option<i32>,
    pub animation_id: Option<i32>,
    pub sequence_id: Option<i32>,
    pub sequence_time_ms: Option<i32>,
    pub refresh_unit_count: u32,
    pub refresh_camera_count: u32,
    /// Set by `Actor:SetModelByCreatureDisplayID(displayID, useCached)`.
    /// Recorded so addons that round-trip the flag (e.g.
    /// `Blizzard_AlliedRacesFrameUI:UpdateModel`) can observe it; the
    /// simulator's 3D path never reads it because rendering is stubbed.
    pub use_cached_model: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelRenderingState {
    pub alpha: f32,
    pub shadow_effect: f32,
    pub particles_enabled: bool,
    pub use_gbuffer: bool,
}

impl Default for ModelRenderingState {
    fn default() -> Self {
        Self {
            alpha: 1.0,
            shadow_effect: 0.0,
            particles_enabled: false,
            use_gbuffer: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelSceneCameraState {
    pub position: (f32, f32, f32),
    pub forward: (f32, f32, f32),
    pub right: (f32, f32, f32),
    pub up: (f32, f32, f32),
    pub field_of_view: f32,
    pub near_clip: f32,
    pub far_clip: f32,
}

/// A new scene (clean-room answer 489: VERIFIED on Retail, Mists and Forever). INFERRED: the
/// axes are those of the zero orientation.
impl Default for ModelSceneCameraState {
    fn default() -> Self {
        Self {
            position: (0.0, 0.0, 0.0),
            forward: (1.0, 0.0, 0.0),
            right: (0.0, 1.0, 0.0),
            up: (0.0, 0.0, 1.0),
            field_of_view: 54.0_f32.to_radians(),
            near_clip: 0.2,
            far_clip: 100.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelSceneLightState {
    pub light_type: i32,
    pub position: (f32, f32, f32),
    pub direction: (f32, f32, f32),
    pub ambient_color: Color,
    pub diffuse_color: Color,
    pub visible: bool,
}

impl Default for ModelSceneLightState {
    fn default() -> Self {
        Self {
            light_type: 0,
            position: (0.0, 0.0, 0.0),
            direction: (0.0, -1.0, 0.0),
            ambient_color: Color::rgb(1.0, 1.0, 1.0),
            diffuse_color: Color::rgb(1.0, 1.0, 1.0),
            visible: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelSceneFogState {
    pub near: f32,
    pub far: f32,
    pub color: Color,
}

impl Default for ModelSceneFogState {
    fn default() -> Self {
        Self {
            near: 0.0,
            far: 1.0,
            color: Color::rgb(0.0, 0.0, 0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ModelSceneState {
    pub paused: bool,
    pub allow_overlapped_models: bool,
    pub view_insets: (f32, f32, f32, f32),
    pub view_translation: (f32, f32),
    /// Only `MapScene` has methods for it.
    pub model_draw_layer: DrawLayer,
    pub camera: ModelSceneCameraState,
    pub light: ModelSceneLightState,
    pub fog: ModelSceneFogState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerModelState {
    pub do_blend: bool,
    pub keep_model_on_hide: bool,
    pub last_unit: Option<String>,
    pub last_item: Option<String>,
    pub last_item_appearance: Option<String>,
    pub active_anim_kit: Option<i32>,
}

impl Default for PlayerModelState {
    fn default() -> Self {
        Self {
            do_blend: true,
            keep_model_on_hide: false,
            last_unit: None,
            last_item: None,
            last_item_appearance: None,
            active_anim_kit: None,
        }
    }
}

/// How a model shows the transmog of the player (wowless data for the defaults).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmogSwitches {
    pub auto_dress: bool,
    pub obey_hide_flag: bool,
    pub use_choices: bool,
    pub use_skin: bool,
}

impl Default for TransmogSwitches {
    fn default() -> Self {
        Self {
            auto_dress: true,
            obey_hide_flag: false,
            use_choices: false,
            use_skin: false,
        }
    }
}

/// What Lua set on a `ModelSceneActor` and reads back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorState {
    pub animation_variation: i32,
    /// `Enum.ModelBlendOperation`; `Anim` for a new actor (wowless data).
    pub blend_operation: i32,
    pub spell_visual_kit: i32,
    pub center_for_origin: (bool, bool, bool),
}

impl Default for ActorState {
    fn default() -> Self {
        Self {
            animation_variation: 0,
            blend_operation: 1,
            spell_visual_kit: 0,
            center_for_origin: (false, false, false),
        }
    }
}

/// Lazily allocated state used only by model-family widget methods.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelWidgetState {
    pub model_path: Option<String>,
    pub model_file_id: Option<i64>,
    pub model_transform: ModelTransformState,
    pub actor_pitch: f32,
    pub actor_roll: f32,
    pub actor_yaw: f32,
    pub particle_override_scale: Option<f32>,
    pub model_appearance: ModelAppearanceState,
    pub model_rendering: ModelRenderingState,
    pub model_scene_state: ModelSceneState,
    pub model_scene_actor_ids: Vec<u64>,
    pub model_scene_actor_tags: Vec<(String, u64)>,
    pub player_model_state: PlayerModelState,
    pub transmog_switches: TransmogSwitches,
    pub actor: ActorState,
    pub item_transmog: [[i32; 3]; 19],
    pub sheathed: bool,
    pub sheathe_categories: [i32; 19],
}

/// Text justification for FontStrings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextJustify {
    /// Left/Top alignment.
    Left,
    /// Center/Middle alignment (default).
    #[default]
    Center,
    /// Right/Bottom alignment.
    Right,
}

impl TextJustify {
    /// Parse from WoW string (case-insensitive).
    pub fn from_wow_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("LEFT") || s.eq_ignore_ascii_case("TOP") {
            TextJustify::Left
        } else if s.eq_ignore_ascii_case("CENTER") || s.eq_ignore_ascii_case("MIDDLE") {
            TextJustify::Center
        } else if s.eq_ignore_ascii_case("RIGHT") || s.eq_ignore_ascii_case("BOTTOM") {
            TextJustify::Right
        } else {
            TextJustify::Left
        }
    }

    /// Convert to the canonical horizontal WoW string ("LEFT", "CENTER", "RIGHT").
    pub fn as_h_str(self) -> &'static str {
        match self {
            TextJustify::Left => "LEFT",
            TextJustify::Center => "CENTER",
            TextJustify::Right => "RIGHT",
        }
    }

    /// Convert to the canonical vertical WoW string ("TOP", "MIDDLE", "BOTTOM").
    pub fn as_v_str(self) -> &'static str {
        match self {
            TextJustify::Left => "TOP",
            TextJustify::Center => "MIDDLE",
            TextJustify::Right => "BOTTOM",
        }
    }
}

/// Text outline style for FontStrings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextOutline {
    #[default]
    None,
    /// Normal outline (1px).
    Outline,
    /// Thick outline (2px).
    ThickOutline,
}

impl TextOutline {
    /// Parse from WoW flag string (e.g., "OUTLINE", "THICKOUTLINE", "OUTLINE, MONOCHROME").
    pub fn from_wow_str(s: &str) -> Self {
        if contains_ascii_case_insensitive(s, "THICKOUTLINE") {
            TextOutline::ThickOutline
        } else if contains_ascii_case_insensitive(s, "OUTLINE") {
            TextOutline::Outline
        } else {
            TextOutline::None
        }
    }
}

/// Canonical font flags for `FontString:GetFont` (VERIFIED 70688/70707:
/// comma-space joined, order OUTLINE, THICKOUTLINE, MONOCHROME, FILTER,
/// FIXEDHEIGHT, NEVERCULL, SLUG; empty when none). Outline bits stay
/// mirrored on `Frame::font_outline` for rendering.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FontFlags(pub u8);

impl FontFlags {
    pub const OUTLINE: u8 = 1 << 0;
    pub const THICKOUTLINE: u8 = 1 << 1;
    pub const MONOCHROME: u8 = 1 << 2;
    pub const FILTER: u8 = 1 << 3;
    pub const FIXEDHEIGHT: u8 = 1 << 4;
    pub const NEVERCULL: u8 = 1 << 5;
    pub const SLUG: u8 = 1 << 6;
    const NAMES: [(u8, &'static str); 7] = [
        (Self::OUTLINE, "OUTLINE"),
        (Self::THICKOUTLINE, "THICKOUTLINE"),
        (Self::MONOCHROME, "MONOCHROME"),
        (Self::FILTER, "FILTER"),
        (Self::FIXEDHEIGHT, "FIXEDHEIGHT"),
        (Self::NEVERCULL, "NEVERCULL"),
        (Self::SLUG, "SLUG"),
    ];

    /// Parse a Lua flags string (comma-separated, case-insensitive).
    /// Tokenizes on commas so THICKOUTLINE does not also set OUTLINE.
    pub fn from_wow_str(s: &str) -> Self {
        let mut bits = 0u8;
        for token in s.split(',') {
            let token = token.trim();
            for (bit, name) in Self::NAMES {
                if token.eq_ignore_ascii_case(name) {
                    bits |= bit;
                }
            }
        }
        Self(bits)
    }

    pub fn outline(&self) -> TextOutline {
        if self.0 & Self::THICKOUTLINE != 0 {
            TextOutline::ThickOutline
        } else if self.0 & Self::OUTLINE != 0 {
            TextOutline::Outline
        } else {
            TextOutline::None
        }
    }

    pub fn to_wow_string(&self) -> String {
        Self::NAMES
            .iter()
            .filter(|(bit, _)| self.0 & bit != 0)
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    haystack.len() >= needle.len()
        && haystack
            .as_bytes()
            .windows(needle.len())
            .any(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Backdrop configuration for frames.
#[derive(Debug, Clone, Default)]
pub struct Backdrop {
    /// Whether backdrop is enabled.
    pub enabled: bool,
    /// Background texture file path (WoW path format).
    pub bg_file: Option<String>,
    /// Edge/border texture file path (WoW path format).
    pub edge_file: Option<String>,
    /// Background color. `None` until a script or XML sets it; no tint.
    pub bg_color: Option<Color>,
    /// Border color. `None` until a script or XML sets it; no tint.
    pub border_color: Option<Color>,
    /// Edge size (border thickness).
    pub edge_size: f32,
    /// Whether the background texture repeats.
    pub tile: bool,
    /// Size of one background tile.
    pub tile_size: f32,
    /// Background insets: left, right, top, bottom.
    pub insets: [f32; 4],
}

/// Anchor for Line widget start/end points.
#[derive(Debug, Clone, Default)]
pub struct LineAnchor {
    pub point: AnchorPoint,
    pub target_id: Option<u64>,
    pub x_offset: f32,
    pub y_offset: f32,
}

/// Mask textures that `AddMaskTexture` gives one region.
/// VERIFIED (clean-room 132): the ordinary limit of masks on a region.
pub const MASK_TEXTURE_LIMIT: usize = 3;

/// Masks that one region draws with: the own mask of `SetMask` and the added ones.
pub const DRAWN_MASK_LIMIT: usize = MASK_TEXTURE_LIMIT + 1;

/// Drawn changes of a Line region by `LineScale` and `LineTranslation`
/// animations. Layout and `GetRect` do not use them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinePresentation {
    /// Factors of the length and of the thickness.
    pub scale: [f32; 2],
    /// The point that `LineScale` keeps in place: fraction of the length from
    /// the start point, and fraction of the thickness from the centre line
    /// toward the top edge of the line.
    pub pivot: [f32; 2],
    /// Origin offset from that point, along the line and toward its top edge,
    /// in raw units (1 is 1280 layout units).
    pub pivot_offset: [f32; 2],
    /// `LineTranslation` offset as sampled, without a scale.
    pub offset: [f32; 2],
}

impl Default for LinePresentation {
    fn default() -> Self {
        Self {
            scale: [1.0; 2],
            pivot: [0.5, 0.0],
            pivot_offset: [0.0; 2],
            offset: [0.0; 2],
        }
    }
}
