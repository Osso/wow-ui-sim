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
#[derive(Debug, Deserialize, Clone, Default)]
pub struct ScriptsXml {
    #[serde(rename = "OnLoad", default)]
    pub on_load: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEvent", default)]
    pub on_event: Vec<ScriptBodyXml>,
    #[serde(rename = "OnUpdate", default)]
    pub on_update: Vec<ScriptBodyXml>,
    #[serde(rename = "OnMovieFinished", default)]
    pub on_movie_finished: Vec<ScriptBodyXml>,
    #[serde(rename = "OnClick", default)]
    pub on_click: Vec<ScriptBodyXml>,
    #[serde(rename = "OnDoubleClick", default)]
    pub on_double_click: Vec<ScriptBodyXml>,
    #[serde(rename = "OnShow", default)]
    pub on_show: Vec<ScriptBodyXml>,
    #[serde(rename = "OnHide", default)]
    pub on_hide: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEnter", default)]
    pub on_enter: Vec<ScriptBodyXml>,
    #[serde(rename = "OnLeave", default)]
    pub on_leave: Vec<ScriptBodyXml>,
    #[serde(rename = "OnMouseDown", default)]
    pub on_mouse_down: Vec<ScriptBodyXml>,
    #[serde(rename = "OnMouseUp", default)]
    pub on_mouse_up: Vec<ScriptBodyXml>,
    #[serde(rename = "OnMouseWheel", default)]
    pub on_mouse_wheel: Vec<ScriptBodyXml>,
    #[serde(rename = "OnUiMapChanged", default)]
    pub on_ui_map_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnDragStart", default)]
    pub on_drag_start: Vec<ScriptBodyXml>,
    #[serde(rename = "OnDragStop", default)]
    pub on_drag_stop: Vec<ScriptBodyXml>,
    #[serde(rename = "OnReceiveDrag", default)]
    pub on_receive_drag: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEnterPressed", default)]
    pub on_enter_pressed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEscapePressed", default)]
    pub on_escape_pressed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTabPressed", default)]
    pub on_tab_pressed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnSpacePressed", default)]
    pub on_space_pressed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnArrowPressed", default)]
    pub on_arrow_pressed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnCursorChanged", default)]
    pub on_cursor_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTextChanged", default)]
    pub on_text_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTextSet", default)]
    pub on_text_set: Vec<ScriptBodyXml>,
    #[serde(rename = "OnChar", default)]
    pub on_char: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEditFocusGained", default)]
    pub on_edit_focus_gained: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEditFocusLost", default)]
    pub on_edit_focus_lost: Vec<ScriptBodyXml>,
    #[serde(rename = "OnInputLanguageChanged", default)]
    pub on_input_language_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnKeyDown", default)]
    pub on_key_down: Vec<ScriptBodyXml>,
    #[serde(rename = "OnKeyUp", default)]
    pub on_key_up: Vec<ScriptBodyXml>,
    #[serde(rename = "OnGamePadStick", default)]
    pub on_game_pad_stick: Vec<ScriptBodyXml>,
    #[serde(rename = "OnValueChanged", default)]
    pub on_value_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnHorizontalScroll", default)]
    pub on_horizontal_scroll: Vec<ScriptBodyXml>,
    #[serde(rename = "OnVerticalScroll", default)]
    pub on_vertical_scroll: Vec<ScriptBodyXml>,
    #[serde(rename = "OnScrollRangeChanged", default)]
    pub on_scroll_range_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnEnable", default)]
    pub on_enable: Vec<ScriptBodyXml>,
    #[serde(rename = "OnDisable", default)]
    pub on_disable: Vec<ScriptBodyXml>,
    #[serde(rename = "OnSizeChanged", default)]
    pub on_size_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnAttributeChanged", default)]
    pub on_attribute_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnHyperlinkClick", default)]
    pub on_hyperlink_click: Vec<ScriptBodyXml>,
    #[serde(rename = "OnHyperlinkEnter", default)]
    pub on_hyperlink_enter: Vec<ScriptBodyXml>,
    #[serde(rename = "OnHyperlinkLeave", default)]
    pub on_hyperlink_leave: Vec<ScriptBodyXml>,
    #[serde(rename = "OnPlay", default)]
    pub on_play: Vec<ScriptBodyXml>,
    #[serde(rename = "OnFinished", default)]
    pub on_finished: Vec<ScriptBodyXml>,
    #[serde(rename = "OnStop", default)]
    pub on_stop: Vec<ScriptBodyXml>,
    #[serde(rename = "OnLoop", default)]
    pub on_loop: Vec<ScriptBodyXml>,
    #[serde(rename = "OnPause", default)]
    pub on_pause: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipCleared", default)]
    pub on_tooltip_cleared: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipAddMoney", default)]
    pub on_tooltip_add_money: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetDefaultAnchor", default)]
    pub on_tooltip_set_default_anchor: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetFramestack", default)]
    pub on_tooltip_set_framestack: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetQuest", default)]
    pub on_tooltip_set_quest: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetSpell", default)]
    pub on_tooltip_set_spell: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetItem", default)]
    pub on_tooltip_set_item: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetUnit", default)]
    pub on_tooltip_set_unit: Vec<ScriptBodyXml>,
    #[serde(rename = "PreClick", default)]
    pub pre_click: Vec<ScriptBodyXml>,
    #[serde(rename = "PostClick", default)]
    pub post_click: Vec<ScriptBodyXml>,
    /// Earlier duplicate handlers from merged Scripts blocks (compiled, then overwritten).
    #[serde(skip)]
    pub precompile: Vec<(String, ScriptBodyXml)>,
    #[serde(rename = "OnAnimFinished", default)]
    pub on_anim_finished: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelCleared", default)]
    pub on_model_cleared: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelLoaded", default)]
    pub on_model_loaded: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelLoading", default)]
    pub on_model_loading: Vec<ScriptBodyXml>,
}

impl ScriptsXml {
    /// Merge another Scripts block into this one, preserving source order.
    pub fn merge_from(&mut self, other: &ScriptsXml) {
        let mut precompile = std::mem::take(&mut self.precompile);
        let groups: [(&str, &mut Vec<ScriptBodyXml>, &Vec<ScriptBodyXml>); 62] = [
            (
                "OnAnimFinished",
                &mut self.on_anim_finished,
                &other.on_anim_finished,
            ),
            ("OnLoad", &mut self.on_load, &other.on_load),
            (
                "OnModelCleared",
                &mut self.on_model_cleared,
                &other.on_model_cleared,
            ),
            (
                "OnModelLoaded",
                &mut self.on_model_loaded,
                &other.on_model_loaded,
            ),
            (
                "OnModelLoading",
                &mut self.on_model_loading,
                &other.on_model_loading,
            ),
            ("OnEvent", &mut self.on_event, &other.on_event),
            ("OnUpdate", &mut self.on_update, &other.on_update),
            (
                "OnMovieFinished",
                &mut self.on_movie_finished,
                &other.on_movie_finished,
            ),
            ("OnClick", &mut self.on_click, &other.on_click),
            (
                "OnDoubleClick",
                &mut self.on_double_click,
                &other.on_double_click,
            ),
            ("OnShow", &mut self.on_show, &other.on_show),
            ("OnHide", &mut self.on_hide, &other.on_hide),
            ("OnEnter", &mut self.on_enter, &other.on_enter),
            ("OnLeave", &mut self.on_leave, &other.on_leave),
            ("OnMouseDown", &mut self.on_mouse_down, &other.on_mouse_down),
            ("OnMouseUp", &mut self.on_mouse_up, &other.on_mouse_up),
            (
                "OnMouseWheel",
                &mut self.on_mouse_wheel,
                &other.on_mouse_wheel,
            ),
            (
                "OnUiMapChanged",
                &mut self.on_ui_map_changed,
                &other.on_ui_map_changed,
            ),
            ("OnDragStart", &mut self.on_drag_start, &other.on_drag_start),
            ("OnDragStop", &mut self.on_drag_stop, &other.on_drag_stop),
            (
                "OnReceiveDrag",
                &mut self.on_receive_drag,
                &other.on_receive_drag,
            ),
            (
                "OnEnterPressed",
                &mut self.on_enter_pressed,
                &other.on_enter_pressed,
            ),
            (
                "OnEscapePressed",
                &mut self.on_escape_pressed,
                &other.on_escape_pressed,
            ),
            (
                "OnTabPressed",
                &mut self.on_tab_pressed,
                &other.on_tab_pressed,
            ),
            (
                "OnSpacePressed",
                &mut self.on_space_pressed,
                &other.on_space_pressed,
            ),
            (
                "OnArrowPressed",
                &mut self.on_arrow_pressed,
                &other.on_arrow_pressed,
            ),
            (
                "OnCursorChanged",
                &mut self.on_cursor_changed,
                &other.on_cursor_changed,
            ),
            (
                "OnTextChanged",
                &mut self.on_text_changed,
                &other.on_text_changed,
            ),
            ("OnTextSet", &mut self.on_text_set, &other.on_text_set),
            ("OnChar", &mut self.on_char, &other.on_char),
            (
                "OnEditFocusGained",
                &mut self.on_edit_focus_gained,
                &other.on_edit_focus_gained,
            ),
            (
                "OnEditFocusLost",
                &mut self.on_edit_focus_lost,
                &other.on_edit_focus_lost,
            ),
            (
                "OnInputLanguageChanged",
                &mut self.on_input_language_changed,
                &other.on_input_language_changed,
            ),
            ("OnKeyDown", &mut self.on_key_down, &other.on_key_down),
            ("OnKeyUp", &mut self.on_key_up, &other.on_key_up),
            (
                "OnGamePadStick",
                &mut self.on_game_pad_stick,
                &other.on_game_pad_stick,
            ),
            (
                "OnValueChanged",
                &mut self.on_value_changed,
                &other.on_value_changed,
            ),
            (
                "OnHorizontalScroll",
                &mut self.on_horizontal_scroll,
                &other.on_horizontal_scroll,
            ),
            (
                "OnVerticalScroll",
                &mut self.on_vertical_scroll,
                &other.on_vertical_scroll,
            ),
            (
                "OnScrollRangeChanged",
                &mut self.on_scroll_range_changed,
                &other.on_scroll_range_changed,
            ),
            ("OnEnable", &mut self.on_enable, &other.on_enable),
            ("OnDisable", &mut self.on_disable, &other.on_disable),
            (
                "OnSizeChanged",
                &mut self.on_size_changed,
                &other.on_size_changed,
            ),
            (
                "OnAttributeChanged",
                &mut self.on_attribute_changed,
                &other.on_attribute_changed,
            ),
            (
                "OnHyperlinkClick",
                &mut self.on_hyperlink_click,
                &other.on_hyperlink_click,
            ),
            (
                "OnHyperlinkEnter",
                &mut self.on_hyperlink_enter,
                &other.on_hyperlink_enter,
            ),
            (
                "OnHyperlinkLeave",
                &mut self.on_hyperlink_leave,
                &other.on_hyperlink_leave,
            ),
            ("OnPlay", &mut self.on_play, &other.on_play),
            ("OnFinished", &mut self.on_finished, &other.on_finished),
            ("OnStop", &mut self.on_stop, &other.on_stop),
            ("OnLoop", &mut self.on_loop, &other.on_loop),
            ("OnPause", &mut self.on_pause, &other.on_pause),
            (
                "OnTooltipCleared",
                &mut self.on_tooltip_cleared,
                &other.on_tooltip_cleared,
            ),
            (
                "OnTooltipAddMoney",
                &mut self.on_tooltip_add_money,
                &other.on_tooltip_add_money,
            ),
            (
                "OnTooltipSetDefaultAnchor",
                &mut self.on_tooltip_set_default_anchor,
                &other.on_tooltip_set_default_anchor,
            ),
            (
                "OnTooltipSetFramestack",
                &mut self.on_tooltip_set_framestack,
                &other.on_tooltip_set_framestack,
            ),
            (
                "OnTooltipSetQuest",
                &mut self.on_tooltip_set_quest,
                &other.on_tooltip_set_quest,
            ),
            (
                "OnTooltipSetSpell",
                &mut self.on_tooltip_set_spell,
                &other.on_tooltip_set_spell,
            ),
            (
                "OnTooltipSetItem",
                &mut self.on_tooltip_set_item,
                &other.on_tooltip_set_item,
            ),
            (
                "OnTooltipSetUnit",
                &mut self.on_tooltip_set_unit,
                &other.on_tooltip_set_unit,
            ),
            ("PreClick", &mut self.pre_click, &other.pre_click),
            ("PostClick", &mut self.post_click, &other.post_click),
        ];
        for (handler_name, mine, theirs) in groups {
            if !mine.is_empty() && !theirs.is_empty() {
                for previous in mine.iter() {
                    precompile.push((handler_name.to_string(), previous.clone()));
                }
                mine.clear();
            }
            mine.extend_from_slice(theirs);
        }
        self.precompile = precompile;
    }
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
