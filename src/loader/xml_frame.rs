//! Frame creation from XML definitions.

use crate::lua_api::LoaderEnv;

use crate::loader::LoadTiming;
use crate::loader::error::LoadError;

use finalize::finalize_frame;
use preparation::{PreparedFrameCreation, prepare_frame_creation, register_virtual_or_intrinsic};
use setup::{SetupFrame, setup_frame};

pub(crate) use finalize::frame_element_to_type;
pub(crate) use preparation::current_loading_template_taint;

#[path = "xml_frame/finalize.rs"]
mod finalize;
#[path = "xml_frame/preparation.rs"]
mod preparation;
#[path = "xml_frame/secure_mixin.rs"]
mod secure_mixin;
#[path = "xml_frame/setup.rs"]
mod setup;

#[cfg(test)]
#[path = "xml_frame/tests.rs"]
mod tests;

/// Resolve a cached intrinsic declaration for tags not already mapped as intrinsics.
pub(super) fn registered_intrinsic_tag(tag: &'static str) -> Option<&'static str> {
    crate::xml::get_template(tag)
        .filter(|template| template.frame.intrinsic == Some(true))
        .map(|_| tag)
}

/// Create a frame from XML and return its resolved name, or None if skipped.
///
/// `intrinsic_base` is set when the XML element is an intrinsic type (e.g.
/// `<ContainedAlertFrame>`) whose registered template should be implicitly
/// inherited before any explicit `inherits` attribute.
pub fn create_frame_from_xml(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    widget_type: &str,
    parent_override: Option<&str>,
    subst_parent_override: Option<&str>,
    intrinsic_base: Option<&str>,
    timing: &mut LoadTiming,
) -> Result<Option<String>, LoadError> {
    let created = create_frame_from_xml_with_parent_id(
        env,
        frame,
        widget_type,
        parent_override,
        None,
        subst_parent_override,
        intrinsic_base,
        timing,
    )?;
    Ok(created.map(|(_, name)| name))
}

pub(super) fn create_frame_from_xml_with_parent_id(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    widget_type: &str,
    parent_override: Option<&str>,
    parent_id_override: Option<u64>,
    subst_parent_override: Option<&str>,
    intrinsic_base: Option<&str>,
    timing: &mut LoadTiming,
) -> Result<Option<(u64, String)>, LoadError> {
    let _profile = crate::loader::chunk_cache::GeneratedChunkScope::enter("xml-frame");
    if register_virtual_or_intrinsic(env, frame, widget_type, parent_override, intrinsic_base)
        .is_some()
    {
        return Ok(None);
    }
    let screen = env.state().borrow().screen_kind;
    if crate::lua_api::globals::create_frame::log_uncreatable_xml_type(widget_type, screen) {
        return Ok(None);
    }
    let Some(prepared) = prepare_frame_creation(
        env,
        frame,
        parent_override,
        subst_parent_override,
        intrinsic_base,
    ) else {
        return Ok(None);
    };
    let frame_id = create_prepared_frame_from_xml(
        env,
        frame,
        widget_type,
        parent_override,
        parent_id_override,
        &prepared,
        intrinsic_base,
        timing,
    )?;
    Ok(Some((frame_id, prepared.name)))
}

fn create_prepared_frame_from_xml(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    widget_type: &str,
    parent_override: Option<&str>,
    parent_id_override: Option<u64>,
    prepared: &PreparedFrameCreation,
    intrinsic_base: Option<&str>,
    timing: &mut LoadTiming,
) -> Result<u64, LoadError> {
    let parent_id = resolve_xml_parent_id(
        env,
        frame,
        parent_override,
        parent_id_override,
        &prepared.parent,
    )?;
    let frame_id = build_and_setup_frame(
        env,
        timing,
        frame,
        widget_type,
        prepared,
        parent_id,
        intrinsic_base,
    )?;
    finalize_prepared_frame(env, frame, frame_id, prepared, timing)?;
    Ok(frame_id)
}

fn finalize_prepared_frame(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    id: u64,
    prepared: &PreparedFrameCreation,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let reference = format!("__frame_{id}");
    let name = super::helpers::xml_frame_name(frame, &prepared.name).unwrap_or(&reference);
    finalize_frame(
        env,
        frame,
        id,
        name,
        &prepared.subst_parent,
        &prepared.inherits,
        timing,
    )
}

fn resolve_xml_parent_id(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    parent_override: Option<&str>,
    parent_id_override: Option<u64>,
    parent_name: &str,
) -> Result<u64, LoadError> {
    let inherited_parent_id = if frame.parent.is_none() && parent_override.is_some() {
        parent_id_override
    } else {
        None
    };
    let named_parent_id = env.state().borrow().widgets.get_id_by_name(parent_name);
    inherited_parent_id
        .or(named_parent_id)
        .ok_or_else(|| LoadError::Lua(format!("Failed to locate XML parent frame {parent_name}")))
}

pub fn fast_create_frame_profile_report() -> Option<String> {
    setup::fast_create_frame_profile_report()
}

pub fn fast_create_frame_profile_body_report() -> Option<String> {
    setup::fast_create_frame_profile_body_report()
}

/// Run setup with the resolved parent and build Lua only if setup needs it.
fn build_and_setup_frame(
    env: &LoaderEnv<'_>,
    timing: &mut LoadTiming,
    frame: &crate::xml::FrameXml,
    widget_type: &str,
    prepared: &PreparedFrameCreation,
    parent_id: u64,
    intrinsic_base: Option<&str>,
) -> Result<u64, LoadError> {
    setup_frame(
        env,
        timing,
        SetupFrame {
            widget_type,
            name: &prepared.name,
            explicit_parent: prepared.explicit_parent.as_deref(),
            frame,
            inherits: &prepared.inherits,
            parent: &prepared.parent,
            name_parent: &prepared.name_parent,
            parent_id,
            intrinsic_base,
        },
    )
}
