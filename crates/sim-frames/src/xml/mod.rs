//! XML facade; profile template selection stays above the parser/registry crate.
pub use sim_xml::*;
pub mod warning_schema;
pub(crate) use warning_schema::runtime;
pub(crate) use warning_schema::warns_unknown_type;
