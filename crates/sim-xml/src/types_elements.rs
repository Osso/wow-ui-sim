//! XML element type definitions: layers, textures, fontstrings, etc.

use serde::{Deserialize, Deserializer};

use super::types::FrameXml;
use super::types_support::{
    AbsDimensionXml, AnchorsXml, AnimationsXml, ColorXml, KeyValuesXml, ScriptsXml, SizeXml,
};

/// Layers container (for textures and font strings).
#[derive(Debug, Deserialize, Clone)]
pub struct LayersXml {
    #[serde(rename = "Layer", default)]
    pub layers: Vec<LayerXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LayerXml {
    #[serde(rename = "@level")]
    pub level: Option<String>,
    #[serde(rename = "@textureSubLevel", default)]
    pub texture_sub_level: Option<i32>,
    #[serde(rename = "$value", default)]
    pub elements: Vec<LayerElement>,
}

impl LayerXml {
    /// Get all Texture elements in this layer (includes MaskTextures — they
    /// need to exist as child widgets so Lua code can reference them via parentKey).
    /// Returns (texture, is_mask, is_line) triples.
    pub fn textures(&self) -> impl Iterator<Item = (&TextureXml, bool, bool)> {
        self.elements.iter().filter_map(|e| match e {
            LayerElement::Texture(t) => Some((t, false, false)),
            LayerElement::Line(t) => Some((t, false, true)),
            LayerElement::MaskTexture(t) => Some((t, true, false)),
            _ => None,
        })
    }

    /// Get all FontString elements in this layer.
    pub fn font_strings(&self) -> impl Iterator<Item = &FontStringXml> {
        self.elements.iter().filter_map(|e| match e {
            LayerElement::FontString(f) => Some(f),
            _ => None,
        })
    }
}

/// Elements that can appear inside a Layer.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub enum LayerElement {
    Texture(TextureXml),
    #[serde(alias = "Fontstring")]
    FontString(FontStringXml),
    Line(TextureXml),
    MaskTexture(TextureXml),
    VectorGraphics(VectorGraphicsXml),
}

#[derive(Debug, Deserialize, Clone)]
pub struct VectorGraphicsXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    /// A vector file, not an image.
    #[serde(rename = "@file")]
    pub file: Option<String>,
    #[serde(rename = "@mixin")]
    pub mixin: Option<String>,
    #[serde(rename = "@parentKey", alias = "@parentkey")]
    pub parent_key: Option<String>,
    #[serde(rename = "@parentArray")]
    pub parent_array: Option<String>,
    #[serde(rename = "@setAllPoints")]
    pub set_all_points: Option<bool>,
    #[serde(rename = "@hidden")]
    pub hidden: Option<bool>,
    #[serde(rename = "@alpha")]
    pub alpha: Option<f32>,
    #[serde(rename = "Size")]
    pub size: Option<SizeXml>,
    #[serde(rename = "Anchors")]
    pub anchors: Option<AnchorsXml>,
    #[serde(rename = "KeyValues")]
    pub key_values: Option<KeyValuesXml>,
    #[serde(rename = "Scripts")]
    pub scripts: Option<ScriptsXml>,
    #[serde(rename = "Animations")]
    pub animations: Option<AnimationsXml>,
    #[serde(rename = "Color", default)]
    pub colors: Vec<ColorXml>,
    #[serde(skip)]
    pub inherited_node_prefix: Option<String>,
}

/// The `parentKey` and `parentArray` of one node of a region.
#[derive(Debug, Default, Clone)]
pub struct ParentLink {
    pub key: Option<String>,
    pub array: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct TextureXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
    #[serde(skip)]
    pub inherited_node_prefix: Option<String>,
    /// The addon that declares this template.
    #[serde(skip)]
    pub declaration_taint: Option<String>,
    #[serde(rename = "@parentKey", alias = "@parentkey")]
    pub parent_key: Option<String>,
    #[serde(rename = "@file")]
    pub file: Option<String>,
    /// The file of a `<VectorGraphics>` node, which no texture shows.
    #[serde(skip)]
    pub vector_file: Option<String>,
    #[serde(rename = "@atlas")]
    pub atlas: Option<String>,
    #[serde(rename = "@useAtlasSize")]
    pub use_atlas_size: Option<bool>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    #[serde(rename = "@mixin")]
    pub mixin: Option<String>,
    #[serde(rename = "@texelSnappingBias")]
    pub texel_snapping_bias: Option<f32>,
    #[serde(rename = "@snapToPixelGrid")]
    pub snap_to_pixel_grid: Option<bool>,
    #[serde(rename = "@ignoreParentAlpha")]
    pub ignore_parent_alpha: Option<bool>,
    #[serde(rename = "@ignoreParentScale")]
    pub ignore_parent_scale: Option<bool>,
    #[serde(rename = "@roundLayoutToNearestPixel")]
    pub round_layout_to_nearest_pixel: Option<bool>,
    #[serde(rename = "@collapsesLayout")]
    pub collapses_layout: Option<bool>,
    #[serde(rename = "@horizTile")]
    pub horiz_tile: Option<bool>,
    #[serde(rename = "@vertTile")]
    pub vert_tile: Option<bool>,
    #[serde(rename = "@hWrapMode")]
    pub h_wrap_mode: Option<String>,
    #[serde(rename = "@vWrapMode")]
    pub v_wrap_mode: Option<String>,
    /// File of the own mask, as `SetMask` sets it.
    #[serde(rename = "@mask")]
    pub mask: Option<String>,
    #[serde(rename = "@thickness")]
    pub thickness: Option<f32>,
    #[serde(rename = "@hidden")]
    pub hidden: Option<bool>,
    #[serde(rename = "@alpha")]
    pub alpha: Option<f32>,
    #[serde(rename = "@desaturated")]
    pub desaturated: Option<bool>,
    /// Degrees, counter-clockwise.
    #[serde(rename = "@rotation")]
    pub rotation: Option<f32>,
    #[serde(rename = "@scale")]
    pub scale: Option<f32>,
    #[serde(rename = "@alphaMode", alias = "@alphamode")]
    pub alpha_mode: Option<String>,
    #[serde(rename = "@blendMode", alias = "@blendmode")]
    pub blend_mode: Option<String>,
    #[serde(rename = "@setAllPoints")]
    pub set_all_points: Option<bool>,
    #[serde(rename = "@parentArray")]
    pub parent_array: Option<String>,
    #[serde(rename = "Size")]
    pub size: Option<SizeXml>,
    #[serde(rename = "Anchors")]
    pub anchors: Option<AnchorsXml>,
    /// The ends of a `<Line>`.
    #[serde(rename = "StartAnchor")]
    pub start_anchor: Option<crate::AnchorXml>,
    #[serde(rename = "EndAnchor")]
    pub end_anchor: Option<crate::AnchorXml>,
    #[serde(rename = "Color")]
    pub color: Option<ColorXml>,
    #[serde(rename = "Gradient")]
    pub gradient: Option<crate::GradientXml>,
    #[serde(rename = "Animations")]
    pub animations: Option<AnimationsXml>,
    #[serde(rename = "Scripts")]
    pub scripts: Option<ScriptsXml>,
    #[serde(rename = "KeyValues")]
    pub key_values: Option<KeyValuesXml>,
    /// Texture coordinates (left, right, top, bottom) for UV mapping.
    #[serde(rename = "TexCoords")]
    pub tex_coords: Option<TexCoordsXml>,
    #[serde(rename = "RadialProgressBar")]
    pub radial_progress_bar: Option<RadialProgressBarXml>,
    /// MaskedTextures — declares which sibling textures this mask applies to.
    #[serde(rename = "MaskedTextures")]
    pub masked_textures: Option<MaskedTexturesXml>,
    /// The links of all nodes, bases first. Only a resolved texture has them.
    #[serde(skip)]
    pub parent_links: Vec<ParentLink>,
}

impl TextureXml {
    pub(crate) fn parent_link(&self) -> ParentLink {
        ParentLink {
            key: self.parent_key.clone(),
            array: self.parent_array.clone(),
        }
    }

    /// Effective blend mode from either WoW XML spelling.
    pub fn effective_blend_mode(&self) -> Option<&str> {
        let mode = self.blend_mode.as_deref().or(self.alpha_mode.as_deref())?;
        Some(match mode.to_ascii_uppercase().as_str() {
            "ADD" => "ADD",
            "ALPHAKEY" => "ALPHAKEY",
            "DISABLE" => "DISABLE",
            "MOD" => "MOD",
            _ => "BLEND",
        })
    }

    pub fn wants_horiz_tile(&self) -> bool {
        let stored = self.xml_wrap_modes()[0];
        wants_tile(self.horiz_tile, self.h_wrap_mode.as_deref(), stored)
    }

    pub fn wants_vert_tile(&self) -> bool {
        let stored = self.xml_wrap_modes()[1];
        wants_tile(self.vert_tile, self.v_wrap_mode.as_deref(), stored)
    }

    /// The wrap mode that the XML states per axis. TexCoords outside 0..1 select
    /// REPEAT over `hWrapMode`/`vWrapMode`, which win over the tile attribute.
    pub fn xml_wrap_modes(&self) -> [Option<&str>; 2] {
        let coords = self.tex_coords.as_ref();
        [
            axis_wrap_mode(
                coords.is_some_and(|c| leaves_unit_range([c.left, c.right])),
                self.h_wrap_mode.as_deref(),
                self.horiz_tile,
            ),
            axis_wrap_mode(
                coords.is_some_and(|c| leaves_unit_range([c.top, c.bottom])),
                self.v_wrap_mode.as_deref(),
                self.vert_tile,
            ),
        ]
    }
}

/// The tile flag draws repeats, so it needs REPEAT as the wrap mode of its
/// axis: `hWrapMode="CLAMP"` also stops `horizTile`.
fn wants_tile(tile: Option<bool>, wrap: Option<&str>, stored: Option<&str>) -> bool {
    let repeat = |mode: Option<&str>| mode.is_some_and(|mode| mode.eq_ignore_ascii_case("REPEAT"));
    (tile == Some(true) || repeat(wrap)) && repeat(stored)
}

fn leaves_unit_range(coords: [Option<f32>; 2]) -> bool {
    coords
        .into_iter()
        .flatten()
        .any(|value| !(0.0..=1.0).contains(&value))
}

fn axis_wrap_mode(beyond: bool, wrap: Option<&str>, tile: Option<bool>) -> Option<&str> {
    if beyond {
        return Some("REPEAT");
    }
    wrap.or((tile == Some(true)).then_some("REPEAT"))
}

/// `<RadialProgressBar>`: the part of a full turn that a texture draws (12.1).
#[derive(Debug, Deserialize, Default, Clone)]
pub struct RadialProgressBarXml {
    #[serde(rename = "@barFillPercent")]
    pub bar_fill_percent: Option<f32>,
    #[serde(rename = "@startOffset")]
    pub start_offset: Option<f32>,
    #[serde(rename = "@endOffset")]
    pub end_offset: Option<f32>,
    #[serde(rename = "@reverse")]
    pub reverse: Option<bool>,
    #[serde(rename = "@feather")]
    pub feather: Option<f32>,
}

/// TexCoords element with left/right/top/bottom UV coordinates.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct TexCoordsXml {
    #[serde(rename = "@left")]
    pub left: Option<f32>,
    #[serde(rename = "@right")]
    pub right: Option<f32>,
    #[serde(rename = "@top")]
    pub top: Option<f32>,
    #[serde(rename = "@bottom")]
    pub bottom: Option<f32>,
    #[serde(rename = "Rect")]
    pub rect: Option<TexCoordsRectXml>,
}

impl TexCoordsXml {
    /// The arguments of `SetTexCoord`: the eight corner values of `<Rect>`, or the four edges.
    pub fn set_tex_coord_arguments(&self) -> String {
        let values = match &self.rect {
            Some(rect) => rect.corners().to_vec(),
            None => vec![
                self.left.unwrap_or(0.0),
                self.right.unwrap_or(1.0),
                self.top.unwrap_or(0.0),
                self.bottom.unwrap_or(1.0),
            ],
        };
        let values: Vec<String> = values.iter().map(f32::to_string).collect();
        values.join(", ")
    }
}

/// Rect child for TexCoords — corner-based UV coordinates.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct TexCoordsRectXml {
    #[serde(rename = "@ULx")]
    pub ul_x: Option<f32>,
    #[serde(rename = "@ULy")]
    pub ul_y: Option<f32>,
    #[serde(rename = "@LLx")]
    pub ll_x: Option<f32>,
    #[serde(rename = "@LLy")]
    pub ll_y: Option<f32>,
    #[serde(rename = "@URx")]
    pub ur_x: Option<f32>,
    #[serde(rename = "@URy")]
    pub ur_y: Option<f32>,
    #[serde(rename = "@LRx")]
    pub lr_x: Option<f32>,
    #[serde(rename = "@LRy")]
    pub lr_y: Option<f32>,
}

impl TexCoordsRectXml {
    /// Upper left, lower left, upper right, lower right: the order of `SetTexCoord`.
    fn corners(&self) -> [f32; 8] {
        [
            self.ul_x, self.ul_y, self.ll_x, self.ll_y, self.ur_x, self.ur_y, self.lr_x, self.lr_y,
        ]
        .map(Option::unwrap_or_default)
    }
}

/// Container for MaskedTexture entries inside a MaskTexture element.
#[derive(Debug, Default, Clone)]
pub struct MaskedTexturesXml {
    pub entries: Vec<MaskedTextureEntryXml>,
}

impl<'de> Deserialize<'de> for MaskedTexturesXml {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawMaskedTexturesXml {
            #[serde(rename = "$value", default)]
            nodes: Vec<MaskedTextureNodeXml>,
        }

        let raw = RawMaskedTexturesXml::deserialize(deserializer)?;
        let entries = raw
            .nodes
            .into_iter()
            .filter_map(|node| match node {
                MaskedTextureNodeXml::MaskedTexture(entry) => Some(entry),
                MaskedTextureNodeXml::Text(text) => {
                    drop(text);
                    None
                }
            })
            .collect();

        Ok(Self { entries })
    }
}

#[derive(Debug, Deserialize, Clone)]
enum MaskedTextureNodeXml {
    #[serde(rename = "MaskedTexture")]
    MaskedTexture(MaskedTextureEntryXml),
    #[serde(rename = "$text")]
    Text(String),
}

/// A single MaskedTexture entry referencing a sibling texture by childKey.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct MaskedTextureEntryXml {
    #[serde(rename = "@childKey")]
    pub child_key: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontStringXml {
    #[serde(rename = "@spacing")]
    pub spacing: Option<f32>,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@parentKey", alias = "@parentkey")]
    pub parent_key: Option<String>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
    #[serde(rename = "@font")]
    pub font: Option<String>,
    #[serde(rename = "@mixin")]
    pub mixin: Option<String>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    #[serde(rename = "@hidden")]
    pub hidden: Option<bool>,
    #[serde(rename = "@alpha")]
    pub alpha: Option<f32>,
    #[serde(rename = "@text")]
    pub text: Option<String>,
    /// The size of the text buffer, with its end byte.
    #[serde(rename = "@bytes")]
    pub bytes: Option<u32>,
    #[serde(rename = "@justifyH", alias = "@justifyh")]
    pub justify_h: Option<String>,
    #[serde(rename = "@justifyV", alias = "@justifyv")]
    pub justify_v: Option<String>,
    #[serde(rename = "Size", default)]
    pub size: Vec<SizeXml>,
    #[serde(rename = "Anchors")]
    pub anchors: Option<AnchorsXml>,
    #[serde(rename = "Color")]
    pub color: Option<ColorXml>,
    #[serde(rename = "Shadow")]
    pub shadow: Option<ShadowXml>,
    #[serde(rename = "Animations")]
    pub animations: Option<AnimationsXml>,
    #[serde(rename = "Scripts")]
    pub scripts: Option<ScriptsXml>,
    #[serde(rename = "KeyValues")]
    pub key_values: Option<KeyValuesXml>,
    #[serde(rename = "@setAllPoints")]
    pub set_all_points: Option<bool>,
    #[serde(rename = "@parentArray")]
    pub parent_array: Option<String>,
    #[serde(rename = "@wordwrap")]
    pub word_wrap: Option<bool>,
    #[serde(rename = "@maxLines")]
    pub max_lines: Option<u32>,
    #[serde(rename = "@indented")]
    pub indented: Option<bool>,
    #[serde(rename = "@smoothScaling")]
    pub smooth_scaling: Option<bool>,
    #[serde(rename = "@nonspacewrap")]
    pub non_space_wrap: Option<bool>,
    #[serde(rename = "@ignoreParentAlpha")]
    pub ignore_parent_alpha: Option<bool>,
    #[serde(rename = "@ignoreParentScale")]
    pub ignore_parent_scale: Option<bool>,
    #[serde(rename = "@roundLayoutToNearestPixel")]
    pub round_layout_to_nearest_pixel: Option<bool>,
    #[serde(rename = "@collapsesLayout")]
    pub collapses_layout: Option<bool>,
    #[serde(rename = "@scaleAnimationMode", alias = "@scaleanimationmode")]
    pub scale_animation_mode: Option<String>,
    #[serde(rename = "FontHeight")]
    pub font_height: Option<FontHeightXml>,
    #[serde(rename = "@outline")]
    pub outline: Option<String>,
    #[serde(rename = "@monochrome")]
    pub monochrome: Option<bool>,
    #[serde(skip)]
    pub inherited_node_prefix: Option<String>,
    /// The addon that declares this template.
    #[serde(skip)]
    pub declaration_taint: Option<String>,
}

impl FontStringXml {
    pub(crate) fn parent_link(&self) -> ParentLink {
        ParentLink {
            key: self.parent_key.clone(),
            array: self.parent_array.clone(),
        }
    }

    /// `SetFont` flags that this element names.
    pub fn xml_font_flags(&self) -> Option<String> {
        crate::types_fonts::xml_font_flags(self.outline.as_deref(), self.monochrome)
    }

    pub fn xml_scale_animation_mode(&self) -> Option<u8> {
        let mode = self.scale_animation_mode.as_deref()?;
        // FontSize = 0 (also the default); Vertex = 1.
        Some(u8::from(mode.eq_ignore_ascii_case("Vertex")))
    }

    pub fn xml_justify_h(&self) -> Option<&'static str> {
        Some(
            match self.justify_h.as_deref()?.to_ascii_uppercase().as_str() {
                "LEFT" => "LEFT",
                "RIGHT" => "RIGHT",
                _ => "CENTER",
            },
        )
    }

    pub fn xml_justify_v(&self) -> Option<&'static str> {
        Some(
            match self.justify_v.as_deref()?.to_ascii_uppercase().as_str() {
                "TOP" => "TOP",
                "BOTTOM" => "BOTTOM",
                _ => "MIDDLE",
            },
        )
    }
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontHeightXml {
    #[serde(rename = "@val")]
    pub val: Option<f32>,
    #[serde(rename = "AbsValue")]
    pub abs_value: Option<AbsValueXml>,
}

impl FontHeightXml {
    pub fn value(&self) -> Option<f32> {
        self.val.or_else(|| self.abs_value.as_ref()?.val)
    }
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct AbsValueXml {
    #[serde(rename = "@val")]
    pub val: Option<f32>,
}

/// `<Shadow>` of a font, font string or text element.
#[derive(Debug, Deserialize, Clone, Default)]
pub struct ShadowXml {
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
    #[serde(rename = "Offset")]
    pub offset: Option<ShadowOffsetXml>,
    #[serde(rename = "Color")]
    pub color: Option<ColorXml>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ShadowOffsetXml {
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
    #[serde(rename = "$value", default)]
    pub children: Vec<ShadowDimensionXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub enum ShadowDimensionXml {
    AbsDimension(AbsDimensionXml),
    RelDimension(AbsDimensionXml),
    #[serde(other)]
    Other,
}

impl ShadowXml {
    /// The client multiplies `x` and `y` written directly on `<Offset>` by
    /// `1 / (768 * sqrt(1 + aspect^2))` and never converts them back. This is
    /// the value for 4:3, with which the client starts. UNKNOWN: whether it uses
    /// the real screen before the stock fonts load. The drawn pixels are the same.
    const DIRECT_OFFSET_SCALE: f32 = 0.000_781_25;

    /// The numbers of `GetShadowOffset` (clean-room answer 290). An `<Offset>`
    /// wins over `x` and `y` of `<Shadow>`, and its first dimension over its own.
    pub fn stored_offset(&self) -> (f32, f32) {
        let pair = |x: Option<f32>, y: Option<f32>| (x.unwrap_or(0.0), y.unwrap_or(0.0));
        let Some(offset) = &self.offset else {
            return pair(self.x, self.y);
        };
        if let Some(dimension) = offset.first_dimension() {
            return pair(dimension.x, dimension.y);
        }
        let (x, y) = pair(offset.x, offset.y);
        (x * Self::DIRECT_OFFSET_SCALE, y * Self::DIRECT_OFFSET_SCALE)
    }
}

impl ShadowOffsetXml {
    fn first_dimension(&self) -> Option<&AbsDimensionXml> {
        self.children.iter().find_map(|child| match child {
            ShadowDimensionXml::AbsDimension(dimension)
            | ShadowDimensionXml::RelDimension(dimension) => Some(dimension),
            ShadowDimensionXml::Other => None,
        })
    }
}

/// Child frames container - can contain any frame-like element.
#[derive(Debug, Deserialize, Clone)]
pub struct FramesXml {
    #[serde(rename = "$value", default)]
    pub elements: Vec<FrameElement>,
}

/// Frame-like elements that can appear inside a <Frames> container.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub enum FrameElement {
    Frame(FrameXml),
    #[cfg(feature = "aura-xml-widgets")]
    AuraContainer(FrameXml),
    #[cfg(feature = "aura-xml-widgets")]
    ManagedAuraContainer(FrameXml),
    Button(FrameXml),
    #[cfg(feature = "aura-xml-widgets")]
    AuraButton(FrameXml),
    ItemButton(FrameXml),
    CheckButton(FrameXml),
    EditBox(FrameXml),
    ScrollFrame(FrameXml),
    Slider(FrameXml),
    StatusBar(FrameXml),
    GameTooltip(FrameXml),
    ColorSelect(FrameXml),
    Model(FrameXml),
    ModelScene(FrameXml),
    EventFrame(FrameXml),
    CinematicModel(FrameXml),
    PlayerModel(FrameXml),
    DressUpModel(FrameXml),
    Browser(FrameXml),
    Minimap(FrameXml),
    MessageFrame(FrameXml),
    MovieFrame(FrameXml),
    ScrollingMessageFrame(FrameXml),
    SimpleHTML(FrameXml),
    WorldFrame(FrameXml),
    DropDownToggleButton(FrameXml),
    DropdownButton(FrameXml),
    EventButton(FrameXml),
    EventEditBox(FrameXml),
    Cooldown(FrameXml),
    TaxiRouteFrame(FrameXml),
    ModelFFX(FrameXml),
    TabardModel(FrameXml),
    UiCamera(FrameXml),
    UnitPositionFrame(FrameXml),
    OffScreenFrame(FrameXml),
    Checkout(FrameXml),
    FogOfWarFrame(FrameXml),
    QuestPOIFrame(FrameXml),
    ArchaeologyDigSiteFrame(FrameXml),
    ScenarioPOIFrame(FrameXml),
    UIThemeContainerFrame(FrameXml),
    EventScrollFrame(FrameXml),
    ContainedAlertFrame(FrameXml),
    MapScene(FrameXml),
    ScopedModifier(super::types::ScopedModifierXml),
    Line(FrameXml),
    #[serde(other)]
    Unknown,
}

type WidgetMapping = (&'static str, Option<&'static str>);
type WidgetTagMapping = (&'static str, WidgetMapping);

/// Element tags and native type names, each with its widget type and its intrinsic template.
const WIDGET_TAGS: &[WidgetTagMapping] = &[
    ("Frame", ("Frame", None)),
    ("EventFrame", ("EventFrame", None)),
    ("UnitPositionFrame", ("UnitPositionFrame", None)),
    ("OffScreenFrame", ("OffScreenFrame", None)),
    ("Checkout", ("Checkout", None)),
    ("FogOfWarFrame", ("FogOfWarFrame", None)),
    ("QuestPOIFrame", ("QuestPOIFrame", None)),
    ("ArchaeologyDigSiteFrame", ("ArchaeologyDigSiteFrame", None)),
    ("ScenarioPOIFrame", ("ScenarioPOIFrame", None)),
    ("Browser", ("Browser", None)),
    ("MovieFrame", ("MovieFrame", None)),
    ("TaxiRouteFrame", ("TaxiRouteFrame", None)),
    ("ModelFFX", ("ModelFFX", None)),
    ("UiCamera", ("UiCamera", None)),
    ("UIThemeContainerFrame", ("Frame", None)),
    ("MapScene", ("MapScene", None)),
    ("Line", ("Frame", None)),
    ("WorldFrame", ("Frame", None)),
    #[cfg(feature = "aura-xml-widgets")]
    ("AuraContainer", ("Frame", Some("AuraContainer"))),
    #[cfg(feature = "aura-xml-widgets")]
    (
        "ManagedAuraContainer",
        ("Frame", Some("ManagedAuraContainer")),
    ),
    ("Button", ("Button", None)),
    #[cfg(feature = "aura-xml-widgets")]
    ("AuraButton", ("Button", Some("AuraButton"))),
    ("ItemButton", ("Button", Some("ItemButton"))),
    ("CheckButton", ("CheckButton", None)),
    ("EditBox", ("EditBox", None)),
    ("EventEditBox", ("EditBox", Some("EventEditBox"))),
    ("ScrollFrame", ("ScrollFrame", None)),
    (
        "EventScrollFrame",
        ("ScrollFrame", Some("EventScrollFrame")),
    ),
    ("Slider", ("Slider", None)),
    ("StatusBar", ("StatusBar", None)),
    ("Cooldown", ("Cooldown", None)),
    ("GameTooltip", ("GameTooltip", None)),
    ("ColorSelect", ("ColorSelect", None)),
    ("Model", ("Model", None)),
    ("PlayerModel", ("PlayerModel", None)),
    ("CinematicModel", ("CinematicModel", None)),
    ("DressUpModel", ("DressUpModel", None)),
    ("TabardModel", ("TabardModel", None)),
    ("ModelScene", ("ModelScene", None)),
    ("MessageFrame", ("MessageFrame", None)),
    (
        "ScrollingMessageFrame",
        ("MessageFrame", Some("ScrollingMessageFrame")),
    ),
    ("SimpleHTML", ("SimpleHTML", None)),
    ("Minimap", ("Minimap", None)),
    ("DropdownButton", ("Button", Some("DropdownButton"))),
    (
        "DropDownToggleButton",
        ("Button", Some("DropDownToggleButton")),
    ),
    ("EventButton", ("Button", Some("EventButton"))),
    (
        "ContainedAlertFrame",
        ("Button", Some("ContainedAlertFrame")),
    ),
];

/// Clean room answer 257: the client finds each type name without regard to ASCII case.
fn widget_tag(tag: &str) -> Option<&'static WidgetTagMapping> {
    WIDGET_TAGS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(tag))
}

/// The native spelling of a type name.
pub fn native_type_spelling(name: &str) -> Option<&'static str> {
    widget_tag(name).map(|(name, _)| *name)
}

/// Shared mapping from XML element tag name to `(widget_type, intrinsic_name)`.
///
/// Covers the common mappings used by both `FrameElement` (inside `<Frames>`)
/// and `XmlElement` (top-level). Callers handle divergences before calling this.
pub fn widget_type_for_tag(tag: &str) -> Option<(&'static str, Option<&'static str>)> {
    widget_tag(tag).map(|(_, mapping)| *mapping)
}

#[cfg(test)]
mod tests {
    use super::{native_type_spelling, widget_type_for_tag};

    #[test]
    fn widget_type_for_tag_preserves_alias_widgets() {
        assert_eq!(
            widget_type_for_tag("EventFrame"),
            Some(("EventFrame", None))
        );
        assert_eq!(
            widget_type_for_tag("FogOfWarFrame"),
            Some(("FogOfWarFrame", None))
        );
    }

    #[test]
    fn widget_type_for_tag_maps_intrinsic_widget_aliases() {
        assert_eq!(
            widget_type_for_tag("ItemButton"),
            Some(("Button", Some("ItemButton")))
        );
        assert_eq!(
            widget_type_for_tag("EventScrollFrame"),
            Some(("ScrollFrame", Some("EventScrollFrame")))
        );
        assert_eq!(
            widget_type_for_tag("ContainedAlertFrame"),
            Some(("Button", Some("ContainedAlertFrame")))
        );
        assert_eq!(
            widget_type_for_tag("DropDownToggleButton"),
            Some(("Button", Some("DropDownToggleButton")))
        );
        assert_eq!(
            widget_type_for_tag("EventButton"),
            Some(("Button", Some("EventButton")))
        );
    }

    #[test]
    fn widget_type_for_tag_maps_widget_families_and_fallbacks() {
        assert_eq!(
            widget_type_for_tag("DressUpModel"),
            Some(("DressUpModel", None))
        );
        assert_eq!(widget_type_for_tag("MapScene"), Some(("MapScene", None)));
        assert_eq!(widget_type_for_tag("UnknownTag"), None);
    }

    #[test]
    fn a_type_name_is_found_in_any_case() {
        assert_eq!(widget_type_for_tag("modelffx"), Some(("ModelFFX", None)));
        assert_eq!(native_type_spelling("modelffx"), Some("ModelFFX"));
        assert_eq!(native_type_spelling("QUESTPOIFRAME"), Some("QuestPOIFrame"));
        assert_eq!(native_type_spelling("UnknownTag"), None);
    }
}

/// Script include (file attribute is optional for inline scripts).
#[derive(Debug, Deserialize, Clone)]
pub struct ScriptXml {
    #[serde(rename = "@file")]
    pub file: Option<String>,
    #[serde(rename = "$text")]
    pub inline: Option<String>,
}

/// XML include.
#[derive(Debug, Deserialize, Clone)]
pub struct IncludeXml {
    #[serde(rename = "@file")]
    pub file: String,
}

/// Actors container for ModelScene.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ActorsXml {
    #[serde(rename = "Actor", default)]
    pub actors: Vec<ActorXml>,
}

/// Actor definition for ModelScene.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ActorXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@parentKey", alias = "@parentkey")]
    pub parent_key: Option<String>,
    #[serde(rename = "@mixin")]
    pub mixin: Option<String>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
    #[serde(rename = "Scripts", default)]
    pub scripts: Option<ScriptsXml>,
    #[serde(skip)]
    pub declaration_taint: Option<String>,
}
