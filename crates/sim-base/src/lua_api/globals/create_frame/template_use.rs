use crate::xml::TemplateEntry;
use crate::xml::get_open_templates;
use std::rc::Rc;
use std::sync::Arc;

/// The template of `chain` whose content is being applied to a frame. `inherits` is the list that
/// gave the chain.
pub struct TemplateUse {
    pub inherits: Rc<str>,
    pub chain: Arc<Vec<Arc<TemplateEntry>>>,
    pub index: usize,
}

impl TemplateUse {
    /// A quick test. The templates that inherit another one come after it in the chain.
    pub fn can_have_open(&self, name: &str) -> bool {
        self.chain[self.index..]
            .iter()
            .any(|entry| entry.name == name)
    }

    pub fn open_templates(&self) -> Vec<String> {
        get_open_templates(&self.inherits, &self.chain[self.index].name)
    }
}
