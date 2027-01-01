const INTERNAL_GENERATED_NAME_PREFIXES: &[&str] = &[
    "__tpl_",
    "__tex_",
    "__font_",
    "__line_",
    "__anim_",
    "__frame_",
    "__Blizzard_",
];

pub fn debug_name(sim: &crate::lua_api::state::SimState, id: u64) -> String {
    sim.widgets
        .get(id)
        .map(|frame| {
            frame
                .name
                .clone()
                .unwrap_or_else(|| format!("{}:{id}", frame.widget_type.as_str()))
        })
        .unwrap_or_else(|| format!("Frame:{id}"))
}

pub(crate) fn is_internal_generated_name(name: &str) -> bool {
    INTERNAL_GENERATED_NAME_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// The name that Lua can see. An internal generated name counts as no name.
pub fn public_name(frame: &crate::widget::Frame) -> Option<&str> {
    let name = frame.name.as_deref()?;
    (!is_internal_generated_name(name)).then_some(name)
}

/// The result of `GetObjectType`.
pub fn object_type_name(frame: &crate::widget::Frame) -> &str {
    if matches!(frame.widget_type, crate::widget::WidgetType::WorldFrame) {
        return "Frame";
    }
    match frame.object_type_name.as_deref() {
        // `CreateFrame` knows the type by another name (clean room answer 238).
        Some("Checkout") if crate::client_profile::ACTIVE.shares_retail_12_api() => {
            "BlizzardCheckout"
        }
        Some(name) => name,
        None => frame.widget_type.as_str(),
    }
}
