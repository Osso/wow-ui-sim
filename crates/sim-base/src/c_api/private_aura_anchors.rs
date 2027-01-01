pub mod warning;
use std::collections::BTreeMap;

/// Parsed binding data retained for future AnchorPrivateAura application, not rendered here.
#[derive(Clone)]
pub struct AnchorBinding {
    pub point: crate::widget::AnchorPoint,
    pub relative_to: u64,
    pub relative_point: crate::widget::AnchorPoint,
    pub offset_x: f64,
    pub offset_y: f64,
}

#[derive(Clone)]
pub struct IconInfo {
    pub anchor: AnchorBinding,
    pub width: f64,
    pub height: f64,
    pub border_scale: Option<f64>,
}

/// Only Rust-owned metadata and canonical frame IDs; no unrooted Lua values.
#[derive(Clone)]
pub struct AnchorRecord {
    pub unit_token: String,
    pub aura_index: f64,
    pub parent: u64,
    pub show_cooldown_frame: bool,
    pub show_cooldown_edge: bool,
    pub show_countdown_numbers: bool,
    pub show_dispel_icon: bool,
    pub is_container: bool,
    pub icon: Option<IconInfo>,
    pub duration_anchor: Option<AnchorBinding>,
}

pub struct PrivateAuraAnchors {
    pub next_id: u64,
    pub records: BTreeMap<u64, AnchorRecord>,
    pub warning: warning::WarningPlacement,
}

impl Default for PrivateAuraAnchors {
    fn default() -> Self {
        Self {
            next_id: 1,
            records: BTreeMap::new(),
            warning: warning::WarningPlacement::default(),
        }
    }
}
