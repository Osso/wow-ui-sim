pub mod helpers;
pub mod helpers_shared;
pub mod template_chain;
pub mod template_use;
pub(crate) use helpers_shared::expand_parent_name;
pub(crate) use helpers_shared::replace_parent_prefix;
pub(crate) use template_use::TemplateUse;

pub(crate) use template_chain::apply_child_object_template;
pub(crate) use template_chain::validate_optional_child_template;
