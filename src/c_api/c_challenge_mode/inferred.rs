//! Simulator projection of the opaque Keystone GUID category.

/// INFERRED: interpret the simulator's textual GUID prefix, where `0-…` means category zero.
/// Native GUID category behavior does not establish this string representation.
pub(super) fn inferred_guid_category_is_nonzero(guid: &str) -> bool {
    guid.split_once('-')
        .is_some_and(|(category, _)| !category.is_empty() && category != "0")
}
