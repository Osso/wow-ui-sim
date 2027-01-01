//! Host-declared Maw power strings; no native catalog or acquisition.
//! INFERRED nullable atlas, zero-result link misses, public outputs, strict public
//! identifier representations, and conservative secret rejection; not native parity.

use std::collections::HashMap;

#[derive(Default)]
pub struct MawPowers {
    /// Exact host-declared atlas strings keyed by resolved spell ID; empty by default.
    pub border_atlases: HashMap<u32, String>,
    /// Exact host-declared links keyed by resolved spell ID; empty by default.
    pub links: HashMap<u32, String>,
    /// Host-declared rarity IDs keyed by resolved spell ID; paired with `border_atlases`.
    pub rarity_ids: HashMap<u32, u32>,
}
