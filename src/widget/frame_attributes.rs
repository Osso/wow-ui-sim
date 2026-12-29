//! The named attributes of a frame.

use super::AttributeValue;
use std::borrow::Cow;
use std::collections::HashMap;

/// The client compares attribute names without regard to ASCII case (clean-room 426).
/// Each stored name and each lookup uses this spelling.
pub(crate) fn attribute_key(name: &str) -> Cow<'_, str> {
    if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
        Cow::Owned(name.to_ascii_lowercase())
    } else {
        Cow::Borrowed(name)
    }
}

#[derive(Debug, Default)]
pub struct FrameAttributes(HashMap<String, AttributeValue>);

impl FrameAttributes {
    pub fn get(&self, name: &str) -> Option<&AttributeValue> {
        self.0.get(attribute_key(name).as_ref())
    }

    pub fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub fn insert(&mut self, mut name: String, value: AttributeValue) -> Option<AttributeValue> {
        name.make_ascii_lowercase();
        self.0.insert(name, value)
    }

    pub fn remove(&mut self, name: &str) -> Option<AttributeValue> {
        self.0.remove(attribute_key(name).as_ref())
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn map(&self) -> &HashMap<String, AttributeValue> {
        &self.0
    }
}
