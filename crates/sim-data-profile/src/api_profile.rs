//! No product API allowlist is supplied for other client profiles.

pub static API_NAMES: &[&str] = &[];
pub static API_NAMESPACES: &[&str] = &[];

pub fn contains(name: &str) -> bool {
    API_NAMES.binary_search(&name).is_ok()
}
