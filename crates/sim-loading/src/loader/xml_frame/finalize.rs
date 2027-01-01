use crate::loader::xml_lifecycle::LifecycleScripts;

pub fn lifecycle_scripts(frame: &crate::xml::FrameXml, inherits: &str) -> LifecycleScripts {
    let mut lifecycle = lifecycle_scripts_for_frame(frame);
    if inherits.is_empty() || (lifecycle.on_load && lifecycle.on_show) {
        return lifecycle;
    }

    let (inherited_on_load, inherited_on_show) = crate::xml::get_template_lifecycle_flags(inherits);
    lifecycle.on_load |= inherited_on_load;
    lifecycle.on_show |= inherited_on_show;

    lifecycle
}

fn lifecycle_scripts_for_frame(frame: &crate::xml::FrameXml) -> LifecycleScripts {
    let Some(scripts) = frame.scripts_merged() else {
        return LifecycleScripts::default();
    };
    LifecycleScripts {
        on_load: !scripts.on_load.is_empty(),
        on_show: !scripts.on_show.is_empty(),
    }
}

/// The array that a child element fills on its enclosing frame; a `parent` replaces that frame.
pub fn enclosing_parent_array(child: &crate::xml::FrameXml) -> Option<String> {
    let array = child.parent_array.as_ref()?;
    crate::xml::resolve_frame_parent(child)
        .is_none()
        .then(|| array.clone())
}

/// Map a FrameElement to its (FrameXml, widget_type, intrinsic_name) triple.
///
/// FrameElement-specific overrides vs the shared `widget_type_for_tag`:
/// - `DropDownToggleButton` / `EventButton` get intrinsic names (shared treats them as unknown)
pub fn frame_element_to_type<'a>(
    child_frame: &'a crate::xml::FrameXml,
    child_tag: &'static str,
) -> Option<(&'a crate::xml::FrameXml, &'static str, Option<&'static str>)> {
    let (wt, intrinsic) = match child_tag {
        "DropDownToggleButton" => ("Button", Some("DropDownToggleButton")),
        "EventButton" => ("Button", Some("EventButton")),
        _ => crate::xml::widget_type_for_tag(child_tag)?,
    };
    let intrinsic = intrinsic.or_else(|| super::registered_intrinsic_tag(child_tag));
    Some((child_frame, wt, intrinsic))
}
