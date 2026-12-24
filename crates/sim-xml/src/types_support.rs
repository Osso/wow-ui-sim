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
    #[serde(rename = "TileSize")]
    pub tile_size: Option<BackdropValueXml>,
    #[serde(rename = "EdgeSize")]
    pub edge_size: Option<BackdropValueXml>,
    #[serde(rename = "BackgroundInsets")]
    pub background_insets: Option<InsetsXml>,
    #[serde(rename = "Color")]
    pub color: Option<ColorXml>,
    #[serde(rename = "BorderColor")]
    pub border_color: Option<ColorXml>,
}

/// `<EdgeSize>` and `<TileSize>` of a backdrop.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct BackdropValueXml {
    #[serde(rename = "AbsValue")]
    pub abs_value: Option<AbsValueXml>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct AbsValueXml {
    #[serde(rename = "@val")]
    pub val: Option<f32>,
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
macro_rules! script_handler_fields {
    ($(($name:literal, $field:ident)),+ $(,)?) => {
        #[derive(Debug, Deserialize, Clone, Default)]
        pub struct ScriptsXml {
            $(
                #[serde(rename = $name, default)]
                pub $field: Vec<ScriptBodyXml>,
            )+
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
                            precompile.push(($name.to_string(), previous.clone()));
                        }
                        self.$field.clear();
                    }
                    self.$field.extend_from_slice(&other.$field);
                )+
                self.precompile = precompile;
            }

            pub fn ordered_entries(&self) -> Vec<(&'static str, &ScriptBodyXml)> {
                let mut entries = Vec::new();
                $(
                    for body in &self.$field {
                        entries.push(($name, body, body.declaration_id.unwrap_or(0)));
                    }
                )+
                entries.sort_by_key(|(_, body, declaration)| {
                    (*declaration, body.source_line.unwrap_or(0))
                });
                entries
                    .into_iter()
                    .map(|(name, body, _)| (name, body))
                    .collect()
            }

            pub fn handler_scripts(&self, handler: &str) -> ScriptsXml {
                let mut out = ScriptsXml::default();
                match handler {
                    $( $name => out.$field = self.$field.clone(), )+
                    _ => {}
                }
                out
            }

            pub fn handler_count(&self, handler: &str) -> usize {
                match handler {
                    $( $name => self.$field.len(), )+
                    _ => 0,
                }
            }
        }
    };
}

script_handler_fields! {
    ("OnLoad", on_load),
    ("OnEvent", on_event),
    ("OnUpdate", on_update),
    ("OnMovieFinished", on_movie_finished),
    ("OnClick", on_click),
    ("OnDoubleClick", on_double_click),
    ("OnShow", on_show),
    ("OnHide", on_hide),
    ("OnEnter", on_enter),
    ("OnLeave", on_leave),
    ("OnMouseDown", on_mouse_down),
    ("OnMouseUp", on_mouse_up),
    ("OnMouseWheel", on_mouse_wheel),
    ("OnUiMapChanged", on_ui_map_changed),
    ("OnDragStart", on_drag_start),
    ("OnDragStop", on_drag_stop),
    ("OnReceiveDrag", on_receive_drag),
    ("OnEnterPressed", on_enter_pressed),
    ("OnEscapePressed", on_escape_pressed),
    ("OnTabPressed", on_tab_pressed),
    ("OnSpacePressed", on_space_pressed),
    ("OnArrowPressed", on_arrow_pressed),
    ("OnCursorChanged", on_cursor_changed),
    ("OnTextChanged", on_text_changed),
    ("OnTextSet", on_text_set),
    ("OnChar", on_char),
    ("OnEditFocusGained", on_edit_focus_gained),
    ("OnEditFocusLost", on_edit_focus_lost),
    ("OnInputLanguageChanged", on_input_language_changed),
    ("OnKeyDown", on_key_down),
    ("OnKeyUp", on_key_up),
    ("OnGamePadStick", on_game_pad_stick),
    ("OnValueChanged", on_value_changed),
    ("OnHorizontalScroll", on_horizontal_scroll),
    ("OnVerticalScroll", on_vertical_scroll),
    ("OnScrollRangeChanged", on_scroll_range_changed),
    ("OnEnable", on_enable),
    ("OnDisable", on_disable),
    ("OnSizeChanged", on_size_changed),
    ("OnAttributeChanged", on_attribute_changed),
    ("OnHyperlinkClick", on_hyperlink_click),
    ("OnHyperlinkEnter", on_hyperlink_enter),
    ("OnHyperlinkLeave", on_hyperlink_leave),
    ("OnPlay", on_play),
    ("OnFinished", on_finished),
    ("OnStop", on_stop),
    ("OnLoop", on_loop),
    ("OnPause", on_pause),
    ("OnTooltipCleared", on_tooltip_cleared),
    ("OnTooltipAddMoney", on_tooltip_add_money),
    ("OnTooltipSetDefaultAnchor", on_tooltip_set_default_anchor),
    ("OnTooltipSetFramestack", on_tooltip_set_framestack),
    ("OnTooltipSetQuest", on_tooltip_set_quest),
    ("OnTooltipSetSpell", on_tooltip_set_spell),
    ("OnTooltipSetItem", on_tooltip_set_item),
    ("OnTooltipSetUnit", on_tooltip_set_unit),
    ("PreClick", pre_click),
    ("PostClick", post_click),
    ("OnAnimFinished", on_anim_finished),
    ("OnAnimStarted", on_anim_started),
    ("OnButtonUpdate", on_button_update),
    ("OnCharComposition", on_char_composition),
    ("OnColorSelect", on_color_select),
    ("OnCooldownDone", on_cooldown_done),
    ("OnDressModel", on_dress_model),
    ("OnError", on_error),
    ("OnExternalLink", on_external_link),
    ("OnGamePadButtonDown", on_game_pad_button_down),
    ("OnGamePadButtonUp", on_game_pad_button_up),
    ("OnMinMaxChanged", on_min_max_changed),
    ("OnModelCleared", on_model_cleared),
    ("OnModelLoaded", on_model_loaded),
    ("OnModelLoading", on_model_loading),
    ("OnPanFinished", on_pan_finished),
    ("OnRequestNewSize", on_request_new_size),
    ("OnSignal", on_signal),
    ("OnTooltipSetAchievement", on_tooltip_set_achievement),
    ("OnTooltipSetEquipmentSet", on_tooltip_set_equipment_set),
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ScriptBodyXml {
    #[serde(rename = "@wowline", default)]
    pub source_line: Option<usize>,
    #[serde(rename = "@wowdecl", default)]
    pub declaration_id: Option<u64>,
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
    #[serde(rename = "@hidden", default)]
    pub hidden: bool,
    #[serde(rename = "@platform")]
    pub platform: Option<String>,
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
