//! XML facade; profile template selection stays above the parser/registry crate.
pub use sim_xml::*;
pub mod diagnostics;
pub mod values;
pub mod warning_schema;
pub use diagnostics::XmlIntrinsic;
pub(crate) use warning_schema::runtime;
