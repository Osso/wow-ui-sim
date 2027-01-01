#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use std::collections::HashMap;

/// Whole host input; empty by default, with no native mapping catalog.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[derive(Default)]
pub struct PingTextureKits {
    pub by_type: HashMap<i32, String>,
}

/// Host-supplied rows used to build the default ping wheel.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PingDefaultOptions {
    pub rows: Vec<PingDefaultOption>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Clone, Debug, PartialEq)]
pub struct PingDefaultOption {
    pub ping_type: i32,
    pub order_index: i32,
    pub ui_texture_kit_id: String,
}
