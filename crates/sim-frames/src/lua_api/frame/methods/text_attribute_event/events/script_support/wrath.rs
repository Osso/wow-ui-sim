//! Script support of Wrath, which has no native list: a hand list, made from
//! `UI.xsd` and the stock sources of the client.

use sim_base::lua_api::frame::methods::text_attribute_event::events::script_support::wrath::is_tooltip_script;
pub(super) use sim_base::lua_api::frame::methods::text_attribute_event::events::script_support::wrath::judges_xml_script;
use crate::widget::{Frame, WidgetType};

pub(super) fn supports(frame: &Frame, script: &str) -> bool {
    match frame.object_type_name.as_deref() {
        Some("AnimationGroup") => is_animation_script(script) || script == "OnLoop",
        Some(name) if is_animation_type(name) => is_animation_script(script),
        object_type => {
            is_shared_script(script)
                || is_movie_script(object_type, script)
                || is_type_script(frame.widget_type, script)
        }
    }
}

fn is_animation_type(name: &str) -> bool {
    matches!(
        name,
        "Alpha"
            | "Translation"
            | "Scale"
            | "Rotation"
            | "LineTranslation"
            | "LineScale"
            | "Path"
            | "FlipBook"
            | "VertexColor"
            | "RadialProgress"
            | "Animation"
    )
}

fn is_animation_script(script: &str) -> bool {
    matches!(
        script,
        "OnLoad" | "OnUpdate" | "OnPlay" | "OnPause" | "OnStop" | "OnFinished"
    )
}

fn is_movie_script(object_type: Option<&str>, script: &str) -> bool {
    object_type == Some("MovieFrame")
        && matches!(
            script,
            "OnMovieFinished" | "OnMovieShowSubtitle" | "OnMovieHideSubtitle"
        )
}

fn is_shared_script(script: &str) -> bool {
    matches!(
        script,
        "OnLoad"
            | "OnEvent"
            | "OnUpdate"
            | "OnShow"
            | "OnHide"
            | "OnEnter"
            | "OnLeave"
            | "OnMouseDown"
            | "OnMouseUp"
            | "OnMouseWheel"
            | "OnDragStart"
            | "OnDragStop"
            | "OnReceiveDrag"
            | "OnSizeChanged"
            | "OnAttributeChanged"
            | "OnDoubleClick"
            | "OnEnterPressed"
            | "OnEscapePressed"
            | "OnTabPressed"
            | "OnSpacePressed"
            | "OnChar"
            | "OnKeyDown"
            | "OnKeyUp"
            | "OnGamePadStick"
            | "OnGamepadStick"
            | "OnHyperlinkClick"
            | "OnHyperlinkEnter"
            | "OnHyperlinkLeave"
    )
}

fn is_type_script(widget_type: WidgetType, script: &str) -> bool {
    match script {
        "OnClick" | "PreClick" | "PostClick" => {
            matches!(widget_type, WidgetType::Button | WidgetType::CheckButton)
        }
        "OnEnable" | "OnDisable" => matches!(
            widget_type,
            WidgetType::Frame
                | WidgetType::Button
                | WidgetType::CheckButton
                | WidgetType::EditBox
                | WidgetType::Slider
                | WidgetType::ScrollFrame
        ),
        "OnTextChanged"
        | "OnTextSet"
        | "OnEditFocusGained"
        | "OnEditFocusLost"
        | "OnInputLanguageChanged"
        | "OnCharComposition"
        | "OnCursorChanged" => widget_type == WidgetType::EditBox,
        "OnCooldownDone" => widget_type == WidgetType::Cooldown,
        "OnValueChanged" | "OnMinMaxChanged" => {
            matches!(widget_type, WidgetType::Slider | WidgetType::StatusBar)
        }
        "OnVerticalScroll" | "OnHorizontalScroll" | "OnScrollRangeChanged" => {
            matches!(widget_type, WidgetType::ScrollFrame | WidgetType::EditBox)
        }
        "OnColorSelect" => widget_type == WidgetType::ColorSelect,
        name if is_tooltip_script(name) => widget_type == WidgetType::GameTooltip,
        "OnModelLoaded" | "OnModelCleared" | "OnDressModel" | "OnAnimStarted" | "OnPanFinished" => {
            matches!(
                widget_type,
                WidgetType::Model | WidgetType::ModelScene | WidgetType::PlayerModel
            )
        }
        _ => false,
    }
}
