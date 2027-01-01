use crate::loader::helpers::rand_id;
use crate::lua_api::globals::create_frame::replace_parent_prefix;

pub struct PreparedFrameCreation {
    pub name: String,
    pub subst_parent: String,
    /// `$parent` text for the name and the anchors of the frame itself.
    pub name_parent: String,
    pub explicit_parent: Option<String>,
    /// The element or a template names the parent; the enclosing frame does not count.
    pub names_parent: bool,
    pub parent: String,
    pub inherits: String,
}

/// Prepend intrinsic base template to the inherits chain.
pub fn build_inherits_chain(
    frame: &crate::xml::FrameXml,
    intrinsic_base: Option<&str>,
) -> Option<String> {
    let explicit = frame.inherits.as_deref().unwrap_or("");
    match intrinsic_base {
        Some(base) if !explicit.is_empty() => Some(format!("{}, {}", base, explicit)),
        Some(base) => Some(base.to_string()),
        None => None,
    }
}

/// Resolve the frame name, applying `$parent` substitution and generating anonymous names.
/// Returns `None` if the frame should be skipped (anonymous top-level frame).
pub fn resolve_frame_name(
    frame: &crate::xml::FrameXml,
    parent_for_name: Option<&str>,
    creator: Option<&str>,
) -> Option<String> {
    match &frame.name {
        Some(n) => Some(replace_parent_prefix(n, parent_for_name.unwrap_or("Top")).into_owned()),
        None if parent_for_name.is_some() || crate::loader::helpers::private_xml_children() => {
            Some(format!("__{}_{}", creator.unwrap_or("anon"), rand_id()))
        }
        None => None,
    }
}

pub fn resolve_subst_parent(
    frame: &crate::xml::FrameXml,
    resolved_name: &str,
    subst_parent_override: Option<&str>,
    parent_override: Option<&str>,
) -> String {
    if frame.name.is_some() {
        resolved_name.to_string()
    } else {
        frame
            .parent
            .as_deref()
            .or(subst_parent_override)
            .or(parent_override)
            .unwrap_or(resolved_name)
            .to_string()
    }
}
