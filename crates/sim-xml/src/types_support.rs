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

/// Scripts container. One table row per handler tag: tag, field, the parameter
/// list of an inline body, and locals bound from its varargs. The parser and
/// every XML installer read this table.
macro_rules! script_handler_fields {
    ($(($name:literal, $field:ident, $params:literal $(, $locals:literal)?)),+ $(,)?) => {
        /// Parameter list and vararg locals of an inline body of `handler`.
        pub fn handler_signature(handler: &str) -> (&'static str, &'static str) {
            match handler {
                $( $name => ($params, concat!($($locals)?)), )+
                _ => ("self, ...", ""),
            }
        }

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

            /// The bodies of each tag, in the order of the file. XML installers
            /// read this, so a parsed tag cannot be dropped.
            pub fn installable_entries(&self) -> Vec<(&'static str, &ScriptBodyXml)> {
                let mut entries = Vec::new();
                $(
                    for body in &self.$field {
                        entries.push(($name, body));
                    }
                )+
                entries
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
    ("OnLoad", on_load, "self, ..."),
    ("OnEvent", on_event, "self, event, ..."),
    ("OnUpdate", on_update, "self, elapsed"),
    ("OnMovieFinished", on_movie_finished, "self, ..."),
    ("OnMovieShowSubtitle", on_movie_show_subtitle, "self, text"),
    ("OnMovieHideSubtitle", on_movie_hide_subtitle, "self, ..."),
    ("OnClick", on_click, "self, button, down"),
    ("OnDoubleClick", on_double_click, "self, button, down"),
    ("PreClick", pre_click, "self, ..."),
    ("PostClick", post_click, "self, button, down"),
    ("OnShow", on_show, "self, ..."),
    ("OnHide", on_hide, "self, ..."),
    ("OnEnter", on_enter, "self, motion"),
    ("OnLeave", on_leave, "self, motion"),
    ("OnMouseDown", on_mouse_down, "self, button"),
    ("OnMouseUp", on_mouse_up, "self, button"),
    ("OnMouseWheel", on_mouse_wheel, "self, ...", "local delta = ...;"),
    ("OnUiMapChanged", on_ui_map_changed, "self, uiMapID"),
    ("OnDragStart", on_drag_start, "self, button"),
    ("OnDragStop", on_drag_stop, "self, ..."),
    ("OnReceiveDrag", on_receive_drag, "self, button"),
    ("OnEnterPressed", on_enter_pressed, "self, ..."),
    ("OnEscapePressed", on_escape_pressed, "self, ..."),
    ("OnTabPressed", on_tab_pressed, "self, ..."),
    ("OnSpacePressed", on_space_pressed, "self, ..."),
    ("OnArrowPressed", on_arrow_pressed, "self, ..."),
    ("OnCursorChanged", on_cursor_changed, "self, ...", "local x, y, w, h = ...;"),
    ("OnTextChanged", on_text_changed, "self, userInput"),
    ("OnTextSet", on_text_set, "self, ..."),
    ("OnChar", on_char, "self, text"),
    ("OnEditFocusGained", on_edit_focus_gained, "self, ..."),
    ("OnEditFocusLost", on_edit_focus_lost, "self, ..."),
    ("OnInputLanguageChanged", on_input_language_changed, "self, language"),
    ("OnKeyDown", on_key_down, "self, key"),
    ("OnKeyUp", on_key_up, "self, key"),
    ("OnGamePadStick", on_game_pad_stick, "self, ..."),
    ("OnValueChanged", on_value_changed, "self, value, userInput"),
    ("OnHorizontalScroll", on_horizontal_scroll, "self, ...", "local offset = ...;"),
    ("OnVerticalScroll", on_vertical_scroll, "self, ...", "local offset = ...;"),
    ("OnScrollRangeChanged", on_scroll_range_changed, "self, ...", "local xrange, yrange = ...;"),
    ("OnEnable", on_enable, "self, ..."),
    ("OnDisable", on_disable, "self, ..."),
    ("OnSizeChanged", on_size_changed, "self, ..."),
    ("OnAttributeChanged", on_attribute_changed, "self, name, value"),
    ("OnHyperlinkClick", on_hyperlink_click, "self, ...", "local link, text, button = ...;"),
    ("OnHyperlinkEnter", on_hyperlink_enter, "self, ..."),
    ("OnHyperlinkLeave", on_hyperlink_leave, "self, ..."),
    ("OnPlay", on_play, "self, ..."),
    ("OnFinished", on_finished, "self, ..."),
    ("OnStop", on_stop, "self, ..."),
    ("OnLoop", on_loop, "self, ..."),
    ("OnPause", on_pause, "self, ..."),
    ("OnTooltipCleared", on_tooltip_cleared, "self, ..."),
    ("OnTooltipAddMoney", on_tooltip_add_money, "self, cost, maxcost"),
    ("OnTooltipSetDefaultAnchor", on_tooltip_set_default_anchor, "self, ..."),
    ("OnTooltipSetFramestack", on_tooltip_set_framestack, "self, ..."),
    ("OnTooltipSetQuest", on_tooltip_set_quest, "self, ..."),
    ("OnTooltipSetSpell", on_tooltip_set_spell, "self, ..."),
    ("OnTooltipSetItem", on_tooltip_set_item, "self, ..."),
    ("OnTooltipSetUnit", on_tooltip_set_unit, "self, ..."),
    ("OnAnimFinished", on_anim_finished, "self, ..."),
    ("OnAnimStarted", on_anim_started, "self"),
    ("OnButtonUpdate", on_button_update, "self, action"),
    ("OnCharComposition", on_char_composition, "self, ..."),
    ("OnColorSelect", on_color_select, "self, r, g, b"),
    ("OnCooldownDone", on_cooldown_done, "self"),
    ("OnDressModel", on_dress_model, "self, itemModifiedAppearanceID, invSlot, removed"),
    ("OnError", on_error, "self, msg"),
    ("OnExternalLink", on_external_link, "self, url"),
    ("OnGamePadButtonDown", on_game_pad_button_down, "self, button"),
    ("OnGamePadButtonUp", on_game_pad_button_up, "self, button"),
    ("OnMinMaxChanged", on_min_max_changed, "self, min, max"),
    ("OnModelCleared", on_model_cleared, "self, ..."),
    ("OnModelLoaded", on_model_loaded, "self, ..."),
    ("OnModelLoading", on_model_loading, "self, ..."),
    ("OnPanFinished", on_pan_finished, "self, ..."),
    ("OnRequestNewSize", on_request_new_size, "self, width, height"),
    ("OnTooltipSetAchievement", on_tooltip_set_achievement, "self, ..."),
    ("OnTooltipSetEquipmentSet", on_tooltip_set_equipment_set, "self, ..."),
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
    pub key: Option<String>,
    #[serde(rename = "@keyType")]
    pub key_type: Option<String>,
    #[serde(rename = "@value")]
    pub value: Option<String>,
    #[serde(rename = "@type")]
    pub value_type: Option<String>,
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
    /// Key that the file binds to the command, `Blizzard_PTRFeedback/Bindings.xml`.
    #[serde(rename = "@default")]
    pub default: Option<String>,
    #[serde(rename = "@bindingContext")]
    pub binding_context: Option<String>,
    /// Tags for the search of the settings, separated by spaces and commas.
    #[serde(rename = "@searchTags")]
    pub search_tags: Option<String>,
    #[serde(rename = "@customBindingID")]
    pub custom_binding_id: Option<String>,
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
