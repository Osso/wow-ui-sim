pub use sim_base::xml::diagnostics::XmlIntrinsic;
pub use sim_system::xml::diagnostics::XmlDiagnosticContext;
pub use sim_system::xml::diagnostics::dynamic_intrinsics_by_top_level;
pub(crate) use sim_system::xml::diagnostics::status_cursor_enabled;
pub use sim_system::xml::diagnostics::top_level_element_tags;
pub use sim_system::xml::diagnostics::validate_xml_warnings;
mod layer_templates;
pub(crate) use layer_templates::warn_missing_layer_template;
