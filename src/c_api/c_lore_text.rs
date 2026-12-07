//! Host-supplied lore rows for campaign overviews.

/// An entry in the campaign lore response.
#[derive(Clone, Debug)]
pub struct LoreTextEntry {
    pub text: String,
    pub is_header: bool,
}
