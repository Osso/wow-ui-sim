//! XML facade; profile template selection stays above the parser/registry crate.
pub use sim_system::xml::register_intrinsic_templates;
pub use sim_system::xml::register_template;
pub use sim_system::xml::register_template_with_local_source;
pub use sim_xml::*;
mod diagnostics;
mod warning_schema;
pub use diagnostics::{
    XmlDiagnosticContext, XmlIntrinsic, dynamic_intrinsics_by_top_level, top_level_element_tags,
    validate_xml_warnings,
};
pub(crate) use diagnostics::{status_cursor_enabled, warn_missing_layer_template};
pub(crate) use warning_schema::has_script_type;
pub(crate) use warning_schema::runtime;

#[cfg(all(test, feature = "profile-retail"))]
mod cached_ui_tests;
