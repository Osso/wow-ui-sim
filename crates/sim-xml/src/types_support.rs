use serde::Deserialize;

use super::types_animation::AnimationGroupXml;
use super::types_elements::FrameElement;

/// Animations container.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct AnimationsXml {
    #[serde(rename = "$value", default)]
    pub animations: Vec<AnimationGroupXml>,
}

/// Literal frame mixin list (`<Mixins><Mixin key="..."/></Mixins>`).
#[derive(Debug, Deserialize, Default, Clone)]
pub struct MixinsXml {
    #[serde(rename = "Mixin", default)]
    pub entries: Vec<MixinXml>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct MixinXml {
    #[serde(rename = "@key")]
    pub key: String,
    #[serde(rename = "@source")]
    pub source: Option<String>,
    #[serde(rename = "@targetPartition")]
    pub target_partition: Option<String>,
    #[serde(rename = "@inboundPartition")]
    pub inbound_partition: Option<String>,
    #[serde(rename = "@secureDelegates")]
    pub secure_delegates: Option<bool>,
}

/// Font reference (for NormalFont, HighlightFont, etc.)
#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontRefXml {
    #[serde(rename = "@style")]
    pub style: Option<String>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
}

/// ScrollChild element.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ScrollChildXml {
    #[serde(rename = "$value", default)]
    pub children: Vec<FrameElement>,
}

/// Backdrop element (legacy).
#[derive(Debug, Deserialize, Default, Clone)]
pub struct BackdropXml {
    #[serde(rename = "@bgFile")]
    pub bg_file: Option<String>,
    #[serde(rename = "@edgeFile")]
    pub edge_file: Option<String>,
    #[serde(rename = "@tile")]
    pub tile: Option<bool>,
}

/// ResizeBounds element.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ResizeBoundsXml {
    #[serde(rename = "@minWidth")]
    pub min_width: Option<f32>,
    #[serde(rename = "@minHeight")]
    pub min_height: Option<f32>,
    #[serde(rename = "@maxWidth")]
    pub max_width: Option<f32>,
    #[serde(rename = "@maxHeight")]
    pub max_height: Option<f32>,
}

/// Insets element.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct InsetsXml {
    #[serde(rename = "@left")]
    pub left: Option<f32>,
    #[serde(rename = "@right")]
    pub right: Option<f32>,
    #[serde(rename = "@top")]
    pub top: Option<f32>,
    #[serde(rename = "@bottom")]
    pub bottom: Option<f32>,
    #[serde(rename = "AbsInset")]
    pub abs_inset: Option<AbsInsetXml>,
    #[serde(rename = "RelInset")]
    pub rel_inset: Option<AbsInsetXml>,
}

impl InsetsXml {
    pub fn left(&self) -> f32 {
        self.left
            .or_else(|| self.abs_inset.as_ref()?.left)
            .or_else(|| self.rel_inset.as_ref()?.left)
            .unwrap_or(0.0)
    }

    pub fn right(&self) -> f32 {
        self.right
            .or_else(|| self.abs_inset.as_ref()?.right)
            .or_else(|| self.rel_inset.as_ref()?.right)
            .unwrap_or(0.0)
    }

    pub fn top(&self) -> f32 {
        self.top
            .or_else(|| self.abs_inset.as_ref()?.top)
            .or_else(|| self.rel_inset.as_ref()?.top)
            .unwrap_or(0.0)
    }

    pub fn bottom(&self) -> f32 {
        self.bottom
            .or_else(|| self.abs_inset.as_ref()?.bottom)
            .or_else(|| self.rel_inset.as_ref()?.bottom)
            .unwrap_or(0.0)
    }
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct AbsInsetXml {
    #[serde(rename = "@left")]
    pub left: Option<f32>,
    #[serde(rename = "@right")]
    pub right: Option<f32>,
    #[serde(rename = "@top")]
    pub top: Option<f32>,
    #[serde(rename = "@bottom")]
    pub bottom: Option<f32>,
}

/// Size definition.
#[derive(Debug, Deserialize, Clone)]
pub struct SizeXml {
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
    #[serde(rename = "AbsDimension")]
    pub abs_dimension: Option<AbsDimensionXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AbsDimensionXml {
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
}

/// Anchors container.
#[derive(Debug, Deserialize, Clone)]
pub struct AnchorsXml {
    #[serde(rename = "Anchor", default)]
    pub anchors: Vec<AnchorXml>,
}

/// Single anchor definition.
#[derive(Debug, Deserialize, Clone)]
pub struct AnchorXml {
    #[serde(rename = "@point")]
    pub point: Option<String>,
    #[serde(rename = "@relativeTo")]
    pub relative_to: Option<String>,
    /// Relative key like "$parent.ScrollBox" or "$parent.Performance"
    #[serde(rename = "@relativeKey")]
    pub relative_key: Option<String>,
    #[serde(rename = "@relativePoint")]
    pub relative_point: Option<String>,
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
    #[serde(rename = "Offset")]
    pub offset: Option<OffsetXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OffsetXml {
    #[serde(rename = "@x")]
    pub x: Option<f32>,
    #[serde(rename = "@y")]
    pub y: Option<f32>,
    #[serde(rename = "AbsDimension")]
    pub abs_dimension: Option<AbsDimensionXml>,
}

/// Scripts container.
macro_rules! scripts_xml_handlers {
    ($(($field:ident, $xml:literal)),* $(,)?) => {
        #[derive(Debug, Deserialize, Clone, Default)]
        pub struct ScriptsXml {
            $(
                #[serde(rename = $xml, default)]
                pub $field: Vec<ScriptBodyXml>,
            )*
            /// Earlier duplicate handlers from merged Scripts blocks (compiled, then overwritten).
            #[serde(skip)]
            pub precompile: Vec<(String, ScriptBodyXml)>,
        }

        impl ScriptsXml {
            /// Merge another Scripts block into this one, preserving source order.
            pub fn merge_from(&mut self, other: &ScriptsXml) {
                let mut precompile = std::mem::take(&mut self.precompile);
                $(
                    if !self.$field.is_empty() && !other.$field.is_empty() {
                        for previous in &self.$field {
                            precompile.push(($xml.to_string(), previous.clone()));
                        }
                        self.$field.clear();
                    }
                    self.$field.extend_from_slice(&other.$field);
                )*
                self.precompile = precompile;
            }
        }
    };
}

scripts_xml_handlers! {
    (on_load, "OnLoad"),
    (on_event, "OnEvent"),
    (on_update, "OnUpdate"),
    (on_movie_finished, "OnMovieFinished"),
    (on_click, "OnClick"),
    (on_double_click, "OnDoubleClick"),
    (on_show, "OnShow"),
    (on_hide, "OnHide"),
    (on_enter, "OnEnter"),
    (on_leave, "OnLeave"),
    (on_mouse_down, "OnMouseDown"),
    (on_mouse_up, "OnMouseUp"),
    (on_mouse_wheel, "OnMouseWheel"),
    (on_ui_map_changed, "OnUiMapChanged"),
    (on_drag_start, "OnDragStart"),
    (on_drag_stop, "OnDragStop"),
    (on_receive_drag, "OnReceiveDrag"),
    (on_enter_pressed, "OnEnterPressed"),
    (on_escape_pressed, "OnEscapePressed"),
    (on_tab_pressed, "OnTabPressed"),
    (on_space_pressed, "OnSpacePressed"),
    (on_arrow_pressed, "OnArrowPressed"),
    (on_cursor_changed, "OnCursorChanged"),
    (on_text_changed, "OnTextChanged"),
    (on_text_set, "OnTextSet"),
    (on_char, "OnChar"),
    (on_edit_focus_gained, "OnEditFocusGained"),
    (on_edit_focus_lost, "OnEditFocusLost"),
    (on_input_language_changed, "OnInputLanguageChanged"),
    (on_key_down, "OnKeyDown"),
    (on_key_up, "OnKeyUp"),
    (on_game_pad_stick, "OnGamePadStick"),
    (on_value_changed, "OnValueChanged"),
    (on_horizontal_scroll, "OnHorizontalScroll"),
    (on_vertical_scroll, "OnVerticalScroll"),
    (on_scroll_range_changed, "OnScrollRangeChanged"),
    (on_enable, "OnEnable"),
    (on_disable, "OnDisable"),
    (on_size_changed, "OnSizeChanged"),
    (on_attribute_changed, "OnAttributeChanged"),
    (on_hyperlink_click, "OnHyperlinkClick"),
    (on_hyperlink_enter, "OnHyperlinkEnter"),
    (on_hyperlink_leave, "OnHyperlinkLeave"),
    (on_play, "OnPlay"),
    (on_finished, "OnFinished"),
    (on_stop, "OnStop"),
    (on_loop, "OnLoop"),
    (on_pause, "OnPause"),
    (on_tooltip_cleared, "OnTooltipCleared"),
    (on_tooltip_add_money, "OnTooltipAddMoney"),
    (on_tooltip_set_default_anchor, "OnTooltipSetDefaultAnchor"),
    (on_tooltip_set_framestack, "OnTooltipSetFramestack"),
    (on_tooltip_set_quest, "OnTooltipSetQuest"),
    (on_tooltip_set_spell, "OnTooltipSetSpell"),
    (on_tooltip_set_item, "OnTooltipSetItem"),
    (on_tooltip_set_unit, "OnTooltipSetUnit"),
    (pre_click, "PreClick"),
    (post_click, "PostClick"),
    (on_anim_finished, "OnAnimFinished"),
    (on_model_cleared, "OnModelCleared"),
    (on_model_loaded, "OnModelLoaded"),
    (on_model_loading, "OnModelLoading"),
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ScriptBodyXml {
    #[serde(rename = "$text")]
    pub body: Option<String>,
    #[serde(rename = "@function")]
    pub function: Option<String>,
    #[serde(rename = "@method")]
    pub method: Option<String>,
    #[serde(rename = "@inherit")]
    pub inherit: Option<String>,
    #[serde(rename = "@intrinsicOrder")]
    pub intrinsic_order: Option<String>,
    #[serde(rename = "@autoEnableInput")]
    pub auto_enable_input: Option<bool>,
    #[serde(rename = "@__wow_line", default)]
    pub source_line: usize,
}

/// Attributes container for frame attributes set via XML.
#[derive(Debug, Deserialize, Clone)]
pub struct AttributesXml {
    #[serde(rename = "Attribute", default)]
    pub entries: Vec<AttributeXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AttributeXml {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@type")]
    pub attr_type: Option<String>,
    #[serde(rename = "@value")]
    pub value: Option<String>,
}

/// KeyValues container for custom properties.
#[derive(Debug, Deserialize, Clone)]
pub struct KeyValuesXml {
    #[serde(rename = "KeyValue", default)]
    pub values: Vec<KeyValueXml>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct KeyValueXml {
    #[serde(rename = "@key")]
    pub key: String,
    #[serde(rename = "@value", default)]
    pub value: String,
    #[serde(rename = "@type")]
    pub value_type: Option<String>,
    #[serde(rename = "@source")]
    pub source: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ColorXml {
    #[serde(rename = "@r")]
    pub r: Option<f32>,
    #[serde(rename = "@g")]
    pub g: Option<f32>,
    #[serde(rename = "@b")]
    pub b: Option<f32>,
    #[serde(rename = "@a")]
    pub a: Option<f32>,
    #[serde(rename = "@color")]
    pub color: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct BindingXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@category")]
    pub category: Option<String>,
    #[serde(rename = "@header")]
    pub header: Option<String>,
    #[serde(rename = "@runOnUp", default)]
    pub run_on_up: bool,
    #[serde(rename = "$text")]
    pub body: Option<String>,
    #[serde(skip)]
    pub source_path: Option<std::path::PathBuf>,
    #[serde(skip)]
    pub source_line: usize,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct ModifiedClickXml {
    #[serde(rename = "@action")]
    pub action: Option<String>,
    #[serde(rename = "@default")]
    pub default: Option<String>,
}

/// `<Gradient orientation="VERTICAL"><MinColor .../><MaxColor .../></Gradient>`
#[derive(Debug, Deserialize, Clone)]
pub struct GradientXml {
    #[serde(rename = "@orientation")]
    pub orientation: Option<String>,
    #[serde(rename = "MinColor")]
    pub min_color: Option<ColorXml>,
    #[serde(rename = "MaxColor")]
    pub max_color: Option<ColorXml>,
}
