//! The walk of a dotted frame key: `childKey`, `targetKey` and anchor `relativeKey`
//! (clean-room 204 A).

use super::WidgetRegistry;

/// The result of one segment of a walk.
pub(crate) enum KeyStep {
    To(u64),
    /// A missing field: the walk stops at the last object.
    Missing,
    /// No parent, or a barred object: the whole walk has no result.
    Nil,
}

/// `$parent`, compared without case on the first seven characters.
pub(crate) fn starts_with_parent_key(segment: &str) -> bool {
    let head = segment.as_bytes().get(..7);
    head.is_some_and(|head| head.eq_ignore_ascii_case(b"$parent"))
}

/// Walk `key` from `start`. `step` reads one segment; no field name means `$parent`.
/// Returns the last object and whether the walk read the whole key.
pub(crate) fn walk_key_path<E>(
    start: u64,
    key: &str,
    mut step: impl FnMut(u64, Option<&str>) -> Result<KeyStep, E>,
) -> Result<Option<(u64, bool)>, E> {
    let mut current = start;
    for segment in key.split('.') {
        let field = (!starts_with_parent_key(segment)).then_some(segment);
        match step(current, field)? {
            KeyStep::To(next) => current = next,
            KeyStep::Missing => return Ok(Some((current, false))),
            KeyStep::Nil => return Ok(None),
        }
    }
    Ok(Some((current, true)))
}

impl WidgetRegistry {
    /// The step of a walk from `start` that read `next`. A normal object cannot reach a
    /// forbidden object with the full lockdown state.
    pub(crate) fn key_step(&self, start: u64, field: Option<&str>, next: Option<u64>) -> KeyStep {
        let Some(next) = next else {
            return match field {
                Some(_) => KeyStep::Missing,
                None => KeyStep::Nil,
            };
        };
        let barred = self
            .get(next)
            .is_some_and(|object| object.forbidden && object.is_fully_locked_down());
        if barred && !self.get(start).is_some_and(|object| object.forbidden) {
            return KeyStep::Nil;
        }
        KeyStep::To(next)
    }

    /// Walk the Rust copy of the keyed children. An anchor key uses this copy.
    pub(crate) fn walk_key_copy(&self, start: u64, key: &str) -> Option<(u64, bool)> {
        let walked = walk_key_path(start, key, |current, field| {
            let object = self.get(current);
            let next = match field {
                Some(name) => object.and_then(|object| object.children_keys.get(name).copied()),
                None => object.and_then(|object| object.parent_id),
            };
            Ok::<_, std::convert::Infallible>(self.key_step(start, field, next))
        });
        walked.unwrap_or_else(|never| match never {})
    }
}
