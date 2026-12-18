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
}

impl InsetsXml {
    pub fn left(&self) -> f32 {
        self.left
            .or_else(|| self.abs_inset.as_ref()?.left)
            .unwrap_or(0.0)
    }

    pub fn right(&self) -> f32 {
        self.right
            .or_else(|| self.abs_inset.as_ref()?.right)
            .unwrap_or(0.0)
    }

    pub fn top(&self) -> f32 {
        self.top
            .or_else(|| self.abs_inset.as_ref()?.top)
            .unwrap_or(0.0)
    }

    pub fn bottom(&self) -> f32 {
        self.bottom
            .or_else(|| self.abs_inset.as_ref()?.bottom)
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
    #[serde(rename = "OnAnimFinished", default)]
    pub on_anim_finished: Vec<ScriptBodyXml>,
    #[serde(rename = "OnAnimStarted", default)]
    pub on_anim_started: Vec<ScriptBodyXml>,
    #[serde(rename = "OnButtonUpdate", default)]
    pub on_button_update: Vec<ScriptBodyXml>,
    #[serde(rename = "OnCharComposition", default)]
    pub on_char_composition: Vec<ScriptBodyXml>,
    #[serde(rename = "OnColorSelect", default)]
    pub on_color_select: Vec<ScriptBodyXml>,
    #[serde(rename = "OnCooldownDone", default)]
    pub on_cooldown_done: Vec<ScriptBodyXml>,
    #[serde(rename = "OnDressModel", default)]
    pub on_dress_model: Vec<ScriptBodyXml>,
    #[serde(rename = "OnError", default)]
    pub on_error: Vec<ScriptBodyXml>,
    #[serde(rename = "OnExternalLink", default)]
    pub on_external_link: Vec<ScriptBodyXml>,
    #[serde(rename = "OnGamePadButtonDown", default)]
    pub on_game_pad_button_down: Vec<ScriptBodyXml>,
    #[serde(rename = "OnGamePadButtonUp", default)]
    pub on_game_pad_button_up: Vec<ScriptBodyXml>,
    #[serde(rename = "OnMinMaxChanged", default)]
    pub on_min_max_changed: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelCleared", default)]
    pub on_model_cleared: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelLoaded", default)]
    pub on_model_loaded: Vec<ScriptBodyXml>,
    #[serde(rename = "OnModelLoading", default)]
    pub on_model_loading: Vec<ScriptBodyXml>,
    #[serde(rename = "OnPanFinished", default)]
    pub on_pan_finished: Vec<ScriptBodyXml>,
    #[serde(rename = "OnRequestNewSize", default)]
    pub on_request_new_size: Vec<ScriptBodyXml>,
    #[serde(rename = "OnSignal", default)]
    pub on_signal: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetAchievement", default)]
    pub on_tooltip_set_achievement: Vec<ScriptBodyXml>,
    #[serde(rename = "OnTooltipSetEquipmentSet", default)]
    pub on_tooltip_set_equipment_set: Vec<ScriptBodyXml>,
}

impl ScriptsXml {
    pub fn present_entries(&self) -> Vec<(&'static str, &[ScriptBodyXml])> {
        let all = [
            ("OnAnimFinished", self.on_anim_finished.as_slice()),
            ("OnAnimStarted", self.on_anim_started.as_slice()),
            ("OnArrowPressed", self.on_arrow_pressed.as_slice()),
            ("OnAttributeChanged", self.on_attribute_changed.as_slice()),
            ("OnButtonUpdate", self.on_button_update.as_slice()),
            ("OnChar", self.on_char.as_slice()),
            ("OnCharComposition", self.on_char_composition.as_slice()),
            ("OnClick", self.on_click.as_slice()),
            ("OnColorSelect", self.on_color_select.as_slice()),
            ("OnCooldownDone", self.on_cooldown_done.as_slice()),
            ("OnCursorChanged", self.on_cursor_changed.as_slice()),
            ("OnDisable", self.on_disable.as_slice()),
            ("OnDoubleClick", self.on_double_click.as_slice()),
            ("OnDragStart", self.on_drag_start.as_slice()),
            ("OnDragStop", self.on_drag_stop.as_slice()),
            ("OnDressModel", self.on_dress_model.as_slice()),
            ("OnEditFocusGained", self.on_edit_focus_gained.as_slice()),
            ("OnEditFocusLost", self.on_edit_focus_lost.as_slice()),
            ("OnEnable", self.on_enable.as_slice()),
            ("OnEnter", self.on_enter.as_slice()),
            ("OnEnterPressed", self.on_enter_pressed.as_slice()),
            ("OnError", self.on_error.as_slice()),
            ("OnEscapePressed", self.on_escape_pressed.as_slice()),
            ("OnEvent", self.on_event.as_slice()),
            ("OnExternalLink", self.on_external_link.as_slice()),
            ("OnFinished", self.on_finished.as_slice()),
            (
                "OnGamePadButtonDown",
                self.on_game_pad_button_down.as_slice(),
            ),
            ("OnGamePadButtonUp", self.on_game_pad_button_up.as_slice()),
            ("OnGamePadStick", self.on_game_pad_stick.as_slice()),
            ("OnHide", self.on_hide.as_slice()),
            ("OnHorizontalScroll", self.on_horizontal_scroll.as_slice()),
            ("OnHyperlinkClick", self.on_hyperlink_click.as_slice()),
            ("OnHyperlinkEnter", self.on_hyperlink_enter.as_slice()),
            ("OnHyperlinkLeave", self.on_hyperlink_leave.as_slice()),
            (
                "OnInputLanguageChanged",
                self.on_input_language_changed.as_slice(),
            ),
            ("OnKeyDown", self.on_key_down.as_slice()),
            ("OnKeyUp", self.on_key_up.as_slice()),
            ("OnLeave", self.on_leave.as_slice()),
            ("OnLoad", self.on_load.as_slice()),
            ("OnLoop", self.on_loop.as_slice()),
            ("OnMinMaxChanged", self.on_min_max_changed.as_slice()),
            ("OnModelCleared", self.on_model_cleared.as_slice()),
            ("OnModelLoaded", self.on_model_loaded.as_slice()),
            ("OnModelLoading", self.on_model_loading.as_slice()),
            ("OnMouseDown", self.on_mouse_down.as_slice()),
            ("OnMouseUp", self.on_mouse_up.as_slice()),
            ("OnMouseWheel", self.on_mouse_wheel.as_slice()),
            ("OnMovieFinished", self.on_movie_finished.as_slice()),
            ("OnPanFinished", self.on_pan_finished.as_slice()),
            ("OnPause", self.on_pause.as_slice()),
            ("OnPlay", self.on_play.as_slice()),
            ("OnReceiveDrag", self.on_receive_drag.as_slice()),
            ("OnRequestNewSize", self.on_request_new_size.as_slice()),
            (
                "OnScrollRangeChanged",
                self.on_scroll_range_changed.as_slice(),
            ),
            ("OnShow", self.on_show.as_slice()),
            ("OnSignal", self.on_signal.as_slice()),
            ("OnSizeChanged", self.on_size_changed.as_slice()),
            ("OnSpacePressed", self.on_space_pressed.as_slice()),
            ("OnStop", self.on_stop.as_slice()),
            ("OnTabPressed", self.on_tab_pressed.as_slice()),
            ("OnTextChanged", self.on_text_changed.as_slice()),
            ("OnTextSet", self.on_text_set.as_slice()),
            ("OnTooltipAddMoney", self.on_tooltip_add_money.as_slice()),
            ("OnTooltipCleared", self.on_tooltip_cleared.as_slice()),
            (
                "OnTooltipSetAchievement",
                self.on_tooltip_set_achievement.as_slice(),
            ),
            (
                "OnTooltipSetDefaultAnchor",
                self.on_tooltip_set_default_anchor.as_slice(),
            ),
            (
                "OnTooltipSetEquipmentSet",
                self.on_tooltip_set_equipment_set.as_slice(),
            ),
            (
                "OnTooltipSetFramestack",
                self.on_tooltip_set_framestack.as_slice(),
            ),
            ("OnTooltipSetItem", self.on_tooltip_set_item.as_slice()),
            ("OnTooltipSetQuest", self.on_tooltip_set_quest.as_slice()),
            ("OnTooltipSetSpell", self.on_tooltip_set_spell.as_slice()),
            ("OnTooltipSetUnit", self.on_tooltip_set_unit.as_slice()),
            ("OnUiMapChanged", self.on_ui_map_changed.as_slice()),
            ("OnUpdate", self.on_update.as_slice()),
            ("OnValueChanged", self.on_value_changed.as_slice()),
            ("OnVerticalScroll", self.on_vertical_scroll.as_slice()),
            ("PostClick", self.post_click.as_slice()),
            ("PreClick", self.pre_click.as_slice()),
        ];
        all.into_iter()
            .filter(|(_, scripts)| !scripts.is_empty())
            .collect()
    }

    pub fn handler_scripts(&self, handler: &str) -> ScriptsXml {
        let mut out = ScriptsXml::default();
        match handler {
            "OnAnimFinished" => out.on_anim_finished = self.on_anim_finished.clone(),
            "OnAnimStarted" => out.on_anim_started = self.on_anim_started.clone(),
            "OnArrowPressed" => out.on_arrow_pressed = self.on_arrow_pressed.clone(),
            "OnAttributeChanged" => out.on_attribute_changed = self.on_attribute_changed.clone(),
            "OnButtonUpdate" => out.on_button_update = self.on_button_update.clone(),
            "OnChar" => out.on_char = self.on_char.clone(),
            "OnCharComposition" => out.on_char_composition = self.on_char_composition.clone(),
            "OnClick" => out.on_click = self.on_click.clone(),
            "OnColorSelect" => out.on_color_select = self.on_color_select.clone(),
            "OnCooldownDone" => out.on_cooldown_done = self.on_cooldown_done.clone(),
            "OnCursorChanged" => out.on_cursor_changed = self.on_cursor_changed.clone(),
            "OnDisable" => out.on_disable = self.on_disable.clone(),
            "OnDoubleClick" => out.on_double_click = self.on_double_click.clone(),
            "OnDragStart" => out.on_drag_start = self.on_drag_start.clone(),
            "OnDragStop" => out.on_drag_stop = self.on_drag_stop.clone(),
            "OnDressModel" => out.on_dress_model = self.on_dress_model.clone(),
            "OnEditFocusGained" => out.on_edit_focus_gained = self.on_edit_focus_gained.clone(),
            "OnEditFocusLost" => out.on_edit_focus_lost = self.on_edit_focus_lost.clone(),
            "OnEnable" => out.on_enable = self.on_enable.clone(),
            "OnEnter" => out.on_enter = self.on_enter.clone(),
            "OnEnterPressed" => out.on_enter_pressed = self.on_enter_pressed.clone(),
            "OnError" => out.on_error = self.on_error.clone(),
            "OnEscapePressed" => out.on_escape_pressed = self.on_escape_pressed.clone(),
            "OnEvent" => out.on_event = self.on_event.clone(),
            "OnExternalLink" => out.on_external_link = self.on_external_link.clone(),
            "OnFinished" => out.on_finished = self.on_finished.clone(),
            "OnGamePadButtonDown" => {
                out.on_game_pad_button_down = self.on_game_pad_button_down.clone()
            }
            "OnGamePadButtonUp" => out.on_game_pad_button_up = self.on_game_pad_button_up.clone(),
            "OnGamePadStick" => out.on_game_pad_stick = self.on_game_pad_stick.clone(),
            "OnHide" => out.on_hide = self.on_hide.clone(),
            "OnHorizontalScroll" => out.on_horizontal_scroll = self.on_horizontal_scroll.clone(),
            "OnHyperlinkClick" => out.on_hyperlink_click = self.on_hyperlink_click.clone(),
            "OnHyperlinkEnter" => out.on_hyperlink_enter = self.on_hyperlink_enter.clone(),
            "OnHyperlinkLeave" => out.on_hyperlink_leave = self.on_hyperlink_leave.clone(),
            "OnInputLanguageChanged" => {
                out.on_input_language_changed = self.on_input_language_changed.clone()
            }
            "OnKeyDown" => out.on_key_down = self.on_key_down.clone(),
            "OnKeyUp" => out.on_key_up = self.on_key_up.clone(),
            "OnLeave" => out.on_leave = self.on_leave.clone(),
            "OnLoad" => out.on_load = self.on_load.clone(),
            "OnLoop" => out.on_loop = self.on_loop.clone(),
            "OnMinMaxChanged" => out.on_min_max_changed = self.on_min_max_changed.clone(),
            "OnModelCleared" => out.on_model_cleared = self.on_model_cleared.clone(),
            "OnModelLoaded" => out.on_model_loaded = self.on_model_loaded.clone(),
            "OnModelLoading" => out.on_model_loading = self.on_model_loading.clone(),
            "OnMouseDown" => out.on_mouse_down = self.on_mouse_down.clone(),
            "OnMouseUp" => out.on_mouse_up = self.on_mouse_up.clone(),
            "OnMouseWheel" => out.on_mouse_wheel = self.on_mouse_wheel.clone(),
            "OnMovieFinished" => out.on_movie_finished = self.on_movie_finished.clone(),
            "OnPanFinished" => out.on_pan_finished = self.on_pan_finished.clone(),
            "OnPause" => out.on_pause = self.on_pause.clone(),
            "OnPlay" => out.on_play = self.on_play.clone(),
            "OnReceiveDrag" => out.on_receive_drag = self.on_receive_drag.clone(),
            "OnRequestNewSize" => out.on_request_new_size = self.on_request_new_size.clone(),
            "OnScrollRangeChanged" => {
                out.on_scroll_range_changed = self.on_scroll_range_changed.clone()
            }
            "OnShow" => out.on_show = self.on_show.clone(),
            "OnSignal" => out.on_signal = self.on_signal.clone(),
            "OnSizeChanged" => out.on_size_changed = self.on_size_changed.clone(),
            "OnSpacePressed" => out.on_space_pressed = self.on_space_pressed.clone(),
            "OnStop" => out.on_stop = self.on_stop.clone(),
            "OnTabPressed" => out.on_tab_pressed = self.on_tab_pressed.clone(),
            "OnTextChanged" => out.on_text_changed = self.on_text_changed.clone(),
            "OnTextSet" => out.on_text_set = self.on_text_set.clone(),
            "OnTooltipAddMoney" => out.on_tooltip_add_money = self.on_tooltip_add_money.clone(),
            "OnTooltipCleared" => out.on_tooltip_cleared = self.on_tooltip_cleared.clone(),
            "OnTooltipSetAchievement" => {
                out.on_tooltip_set_achievement = self.on_tooltip_set_achievement.clone()
            }
            "OnTooltipSetDefaultAnchor" => {
                out.on_tooltip_set_default_anchor = self.on_tooltip_set_default_anchor.clone()
            }
            "OnTooltipSetEquipmentSet" => {
                out.on_tooltip_set_equipment_set = self.on_tooltip_set_equipment_set.clone()
            }
            "OnTooltipSetFramestack" => {
                out.on_tooltip_set_framestack = self.on_tooltip_set_framestack.clone()
            }
            "OnTooltipSetItem" => out.on_tooltip_set_item = self.on_tooltip_set_item.clone(),
            "OnTooltipSetQuest" => out.on_tooltip_set_quest = self.on_tooltip_set_quest.clone(),
            "OnTooltipSetSpell" => out.on_tooltip_set_spell = self.on_tooltip_set_spell.clone(),
            "OnTooltipSetUnit" => out.on_tooltip_set_unit = self.on_tooltip_set_unit.clone(),
            "OnUiMapChanged" => out.on_ui_map_changed = self.on_ui_map_changed.clone(),
            "OnUpdate" => out.on_update = self.on_update.clone(),
            "OnValueChanged" => out.on_value_changed = self.on_value_changed.clone(),
            "OnVerticalScroll" => out.on_vertical_scroll = self.on_vertical_scroll.clone(),
            "PostClick" => out.post_click = self.post_click.clone(),
            "PreClick" => out.pre_click = self.pre_click.clone(),
            _ => {}
        }
        out
    }
}
#[derive(Debug, Deserialize, Clone, Default)]
pub struct ScriptBodyXml {
    #[serde(rename = "@wowline", default)]
    pub source_line: Option<usize>,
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
