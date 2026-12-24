//! XML facade; profile template selection stays above the parser/registry crate.
pub use sim_xml::*;
mod diagnostics;
mod profile_templates;
mod tooltip_scripts;
mod warning_schema;
pub use diagnostics::{
    XmlDiagnosticContext, XmlIntrinsic, dynamic_intrinsics_by_top_level, top_level_element_tags,
    validate_xml_warnings,
};
pub(crate) use diagnostics::{status_cursor_enabled, warn_missing_layer_template};
pub(crate) use tooltip_scripts::{client_has_tooltip_script, is_tooltip_script_name};
pub(crate) use warning_schema::{has_script_type, runtime, warns_unknown_type};

fn template_policy() -> TemplatePolicy {
    TemplatePolicy {
        retain_wrath_declarations: crate::client_profile::ACTIVE
            == crate::client_profile::ClientProfile::Wrath,
    }
}

pub fn register_template(name: &str, widget_type: &str, frame: FrameXml) {
    sim_xml::register_template(name, widget_type, frame, template_policy());
}

pub fn register_template_with_local_source(
    name: &str,
    widget_type: &str,
    frame: FrameXml,
    local_source: Option<rilua::Val>,
    declaration_taint: Option<String>,
) {
    sim_xml::register_template_with_local_source(
        name,
        widget_type,
        frame,
        local_source,
        declaration_taint,
        template_policy(),
    );
}

pub fn register_intrinsic_templates() {
    sim_xml::register_intrinsic_templates(template_policy());
    profile_templates::register_all();
}

#[cfg(all(test, feature = "profile-retail"))]
mod cached_ui_tests;
#[cfg(test)]
mod template_tests;
