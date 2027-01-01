mod wrath_filter;

use super::{
    FRAME_MT_CACHE_KEY, create_table, registry_table_or_create, table_get_static, table_set_static,
};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::animation::AnimationType;
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    CONTROL_POINT_METHODS, own_animation_methods,
};
use crate::lua_api::frame::methods::misc::group_timer::SCENARIO_POI_METHODS;
use crate::lua_api::frame::methods::widgets::{MAP_SCENE_METHODS, MODEL_FFX_METHODS};
use crate::lua_bridge::table_set_rust_fn_static;
use crate::widget::WidgetType;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::native_widget::NativeWidget;
pub(super) use wrath_filter::seed_world_frame_methods;

/// Object types that share a `WidgetType` with another type but have their own methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MethodVariant {
    Standard,
    WrathMessageFrame,
    CinematicModel,
    ModelSceneActor,
    Browser,
    Checkout,
    Animation(AnimationType),
    ControlPoint,
    ScenarioPoiFrame,
    TabardModel,
}

impl MethodVariant {
    fn of(frame: &crate::widget::Frame) -> Self {
        if crate::lua_api::message_frame::uses_wrath_row_lifecycle(frame) {
            return Self::WrathMessageFrame;
        }
        let Some(name) = frame.object_type_name.as_deref() else {
            return Self::Standard;
        };
        let is_wrath = ACTIVE == ClientProfile::Wrath;
        if name == "TabardModel" {
            return Self::TabardModel;
        }
        match frame.widget_type {
            WidgetType::PlayerModel if !is_wrath && name.eq_ignore_ascii_case("CinematicModel") => {
                Self::CinematicModel
            }
            WidgetType::Frame if !is_wrath && name == "ModelSceneActor" => Self::ModelSceneActor,
            WidgetType::Frame if name.eq_ignore_ascii_case("Browser") => Self::Browser,
            WidgetType::Frame if name.eq_ignore_ascii_case("Checkout") => Self::Checkout,
            WidgetType::Frame if name == "ControlPoint" => Self::ControlPoint,
            WidgetType::Frame
                if (ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Mists)
                    && name.eq_ignore_ascii_case("ScenarioPOIFrame") =>
            {
                Self::ScenarioPoiFrame
            }
            WidgetType::Frame => Self::of_animation(AnimationType::from_str(name)),
            _ => Self::Standard,
        }
    }

    /// `from_str` returns `Animation`, which has no own methods, for a name that is not an animation.
    fn of_animation(anim_type: AnimationType) -> Self {
        if own_animation_methods(anim_type).is_empty() {
            Self::Standard
        } else {
            Self::Animation(anim_type)
        }
    }

    /// The methods that replace or extend the shared index for this variant.
    fn own_methods(self) -> &'static [(&'static str, rilua::RustFn)] {
        match self {
            Self::Animation(anim_type) => own_animation_methods(anim_type),
            Self::ControlPoint => CONTROL_POINT_METHODS,
            Self::ScenarioPoiFrame => SCENARIO_POI_METHODS,
            Self::TabardModel => crate::lua_api::globals::real::tabard_vendor::TABARD_MODEL_METHODS,
            _ => &[],
        }
    }

    fn wrath_cache_key(self, widget_type: WidgetType) -> &'static str {
        match self {
            Self::Standard => widget_type.as_str(),
            Self::WrathMessageFrame => "WrathMessageFrame",
            Self::CinematicModel => "CinematicModel",
            Self::ModelSceneActor => "ModelSceneActor",
            Self::Browser => "Browser",
            Self::Checkout => "Checkout",
            Self::Animation(anim_type) => anim_type.as_str(),
            Self::ControlPoint => "ControlPoint",
            Self::ScenarioPoiFrame => "ScenarioPOIFrame",
            Self::TabardModel => "TabardModel",
        }
    }
}

/// Object type names without a native list. Their objects use the list of their `WidgetType`.
const NAMES_WITHOUT_NATIVE_LIST: [&str; 9] = [
    // XML intrinsics report these names until their intrinsic template is loaded.
    "AuraButton",
    "AuraContainer",
    "EventEditBox",
    "EventFrame",
    "EventScrollFrame",
    "ManagedAuraContainer",
    "ScrollingMessageFrame",
    "UIThemeContainerFrame",
    // `CreateWindow` returns a frame here; its window methods are fields of the object.
    "SimpleWindow",
];

/// A native type that wowless does not list. It inherits the methods of its `WidgetType`.
struct UnlistedType {
    name: &'static str,
    /// The methods of the type itself (clean room answer 273 and the generated API documentation).
    methods: &'static [(&'static str, rilua::RustFn)],
}

static UNLISTED_TYPES: [UnlistedType; 2] = [
    UnlistedType {
        name: "ModelFFX",
        methods: MODEL_FFX_METHODS,
    },
    UnlistedType {
        name: "MapScene",
        methods: MAP_SCENE_METHODS,
    },
];

impl UnlistedType {
    fn find(name: &str) -> Option<&'static Self> {
        UNLISTED_TYPES
            .iter()
            .find(|unlisted| unlisted.name.eq_ignore_ascii_case(name))
    }
}

/// The methods of one kind of object.
#[derive(Clone, Copy)]
pub struct MethodSet {
    widget_type: WidgetType,
    variant: MethodVariant,
    /// `None` on Wrath, which has no native list.
    native: Option<&'static NativeWidget>,
    /// Set when `native` is the list of the parent. `None` on Wrath.
    unlisted: Option<&'static UnlistedType>,
}

impl MethodSet {
    pub fn of_type(widget_type: WidgetType) -> LuaResult<Self> {
        Self::new(widget_type, MethodVariant::Standard, None)
    }

    pub(super) fn of_frame(frame: &crate::widget::Frame) -> LuaResult<Self> {
        let object_type = frame.object_type_name.as_deref();
        Self::new(frame.widget_type, MethodVariant::of(frame), object_type)
    }

    fn new(
        widget_type: WidgetType,
        variant: MethodVariant,
        object_type: Option<&str>,
    ) -> LuaResult<Self> {
        let widget_type = listed_widget_type(widget_type);
        let native = client_native_widget(widget_type, object_type)?;
        let unlisted = native.and(object_type.and_then(UnlistedType::find));
        Ok(Self {
            widget_type,
            variant,
            native,
            unlisted,
        })
    }

    fn cache_key(self) -> &'static str {
        if let Some(unlisted) = self.unlisted {
            return unlisted.name;
        }
        self.native.map_or_else(
            || self.variant.wrath_cache_key(self.widget_type),
            |native| native.name,
        )
    }

    /// Whether the client gives a method of this name to the kind.
    fn method_filter(self) -> impl Fn(&str) -> bool {
        let native = self.native.map(NativeWidget::all_methods);
        move |name| {
            native.as_ref().map_or_else(
                || !wrath_filter::hides(self.widget_type, self.variant, name),
                |native| native.contains(name),
            )
        }
    }
}

fn listed_widget_type(widget_type: WidgetType) -> WidgetType {
    match widget_type {
        WidgetType::WorldFrame => WidgetType::Frame,
        other => other,
    }
}

/// The native type of a frame. `None` on Wrath, which has no native lists.
pub fn frame_native_widget(
    frame: &crate::widget::Frame,
) -> LuaResult<Option<&'static NativeWidget>> {
    client_native_widget(
        listed_widget_type(frame.widget_type),
        frame.object_type_name.as_deref(),
    )
}

fn client_native_widget(
    widget_type: WidgetType,
    object_type: Option<&str>,
) -> LuaResult<Option<&'static NativeWidget>> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(None);
    }
    native_widget(widget_type, object_type).map(Some)
}

fn native_widget(
    widget_type: WidgetType,
    object_type: Option<&str>,
) -> LuaResult<&'static NativeWidget> {
    let has_no_list = |name: &str| {
        NAMES_WITHOUT_NATIVE_LIST
            .iter()
            .any(|listed| listed.eq_ignore_ascii_case(name))
    };
    let name = match object_type {
        // The lists use the class name, not the name that `GetObjectType` returns.
        Some("ModelSceneActor") => "Actor",
        Some("TextureCoordTranslation") => "TextureCoord",
        Some(name) if !has_no_list(name) && UnlistedType::find(name).is_none() => name,
        _ => widget_type.as_str(),
    };
    NativeWidget::find(name)
        .ok_or_else(|| runtime_error(format!("no native method list for widget type '{name}'")))
}

pub fn frame_metatable(
    state: &mut LuaState,
    base_mt_ref: GcRef<Table>,
    methods: MethodSet,
) -> LuaResult<Val> {
    let cache = registry_table_or_create(state, FRAME_MT_CACHE_KEY);
    if let cached @ Val::Table(_) = table_get_static(state, cache, methods.cache_key()) {
        return Ok(cached);
    }
    let mt = build_widget_metatable(state, base_mt_ref, methods)
        .ok_or_else(|| runtime_error("the frame metatable has no method index"))?;
    table_set_static(state, cache, methods.cache_key(), mt);
    Ok(mt)
}

fn build_widget_metatable(
    state: &mut LuaState,
    base_mt_ref: GcRef<Table>,
    methods: MethodSet,
) -> Option<Val> {
    let source_index = metatable_index_table(state, base_mt_ref)?;
    let all_methods = clone_index(state, source_index, |_| true)?;
    apply_own_methods(state, all_methods, methods.widget_type, methods.variant);
    let index_clone = clone_index(state, all_methods, methods.method_filter())?;
    copy_functions(state, index_clone);
    for (name, method) in methods
        .unlisted
        .map_or(&[][..], |unlisted| unlisted.methods)
    {
        table_set_rust_fn_static(state, index_clone, name, *method)
            .expect("register the own methods of an unlisted type");
    }
    let mt_clone = clone_metatable_with_index(state, base_mt_ref, index_clone)?;
    Some(Val::Table(mt_clone))
}

/// Methods that only this widget type or variant has, over the shared index.
fn apply_own_methods(
    state: &mut LuaState,
    index: GcRef<Table>,
    widget_type: WidgetType,
    variant: MethodVariant,
) {
    use crate::lua_api::frame::methods::{text_attribute_event, widgets};

    match variant {
        MethodVariant::WrathMessageFrame => {
            widgets::message_frame::retain_plain_message_frame_methods(state, index);
        }
        MethodVariant::CinematicModel => widgets::register_cinematic_methods(state, index)
            .expect("register CinematicModel methods"),
        MethodVariant::ModelSceneActor => {
            widgets::register_model_scene_actor_methods(state, index)
                .expect("register ModelSceneActor methods");
        }
        _ => {
            for (name, method) in variant.own_methods() {
                table_set_rust_fn_static(state, index, name, *method)
                    .expect("register the methods of one object type");
            }
        }
    }
    if widget_type == WidgetType::FontString {
        text_attribute_event::register_font_string_line_limit(state, index)
            .expect("register FontString line limit");
    }
    if widget_type == WidgetType::Cooldown {
        widgets::register_cooldown_playback_methods(state, index)
            .expect("register the playback methods of Cooldown");
    }
}

fn metatable_index_table(state: &mut LuaState, mt_ref: GcRef<Table>) -> Option<GcRef<Table>> {
    let index_key = state.gc.intern_string_static(b"__index");
    match table_str_value(state, mt_ref, index_key) {
        Val::Table(index_ref) => Some(index_ref),
        _ => None,
    }
}

fn clone_index(
    state: &mut LuaState,
    source_index: GcRef<Table>,
    keep: impl Fn(&str) -> bool,
) -> Option<GcRef<Table>> {
    let Val::Table(index_clone) = create_table(state) else {
        return None;
    };

    for (entry_key, entry_value) in table_entries(state, source_index) {
        if string_key_name(state, entry_key).is_some_and(&keep) {
            raw_set(state, index_clone, entry_key, entry_value);
        }
    }
    state.gc.barrier_back(index_clone);
    Some(index_clone)
}

/// Gives the type a function object of its own for each method
/// (docs/specs/widget-method-functions.md).
fn copy_functions(state: &mut LuaState, index: GcRef<Table>) {
    for (key, value) in table_entries(state, index) {
        let Val::Function(function) = value else {
            continue;
        };
        let Some(Closure::Rust(original)) = state.gc.closures.get(function) else {
            continue;
        };
        let copy = RustClosure {
            func: original.func,
            upvalues: original.upvalues.clone(),
            name: original.name.clone(),
            env: original.env,
            leaf: original.leaf,
        };
        let copy = state.gc.alloc_closure(Closure::Rust(copy));
        raw_set(state, index, key, Val::Function(copy));
    }
    state.gc.barrier_back(index);
}

fn clone_metatable_with_index(
    state: &mut LuaState,
    base_mt_ref: GcRef<Table>,
    index_clone: GcRef<Table>,
) -> Option<GcRef<Table>> {
    let Val::Table(mt_clone) = create_table(state) else {
        return None;
    };

    for (entry_key, entry_value) in table_entries(state, base_mt_ref) {
        let value = if is_string_key(state, entry_key, "__index") {
            Val::Table(index_clone)
        } else {
            entry_value
        };
        raw_set(state, mt_clone, entry_key, value);
    }
    state.gc.barrier_back(mt_clone);
    Some(mt_clone)
}

fn table_entries(state: &LuaState, table_ref: GcRef<Table>) -> Vec<(Val, Val)> {
    state
        .gc
        .tables
        .get(table_ref)
        .map(Table::hash_entries)
        .unwrap_or_default()
}

fn table_str_value(
    state: &LuaState,
    table_ref: GcRef<Table>,
    key_ref: GcRef<rilua::vm::string::LuaString>,
) -> Val {
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn is_string_key(state: &LuaState, key: Val, expected: &str) -> bool {
    string_key_name(state, key) == Some(expected)
}

fn string_key_name(state: &LuaState, key: Val) -> Option<&str> {
    let Val::Str(str_ref) = key else {
        return None;
    };

    state
        .gc
        .string_arena
        .get(str_ref)
        .and_then(|name| std::str::from_utf8(name.data()).ok())
}

fn raw_set(state: &mut LuaState, table_ref: GcRef<Table>, key: Val, value: Val) {
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(key, value, &state.gc.string_arena);
    }
}

#[cfg(all(test, not(feature = "client-wrath")))]
mod tests {
    use super::{MethodSet, MethodVariant};
    use crate::widget::WidgetType;

    #[test]
    fn a_type_name_without_a_native_list_is_an_error() {
        let methods = |name| MethodSet::new(WidgetType::Frame, MethodVariant::Standard, Some(name));
        let error = methods("NoSuchWidgetType").err().unwrap().to_string();
        assert!(error.contains("no native method list for widget type 'NoSuchWidgetType'"));
        assert!(methods("EventFrame").is_ok());
    }
}
