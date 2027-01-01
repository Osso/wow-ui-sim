use std::collections::HashMap;

/// Empty-by-default host data for selected item-interaction and tooltip state.
/// Native acceptance predicates and tooltip-row calculations are not modeled.
#[derive(Clone, Debug, Default)]
pub struct ItemInteractionTooltipInput {
    /// Selected object kind for the R88n.1 result-shape path.
    pub object_kind: Option<i32>,
    pub selected_item_guid: Option<String>,
    /// Resolved object ID retained when SetPendingItem clears a cursor item.
    pub selected_item_id: Option<u32>,
    /// Location and owned identity for the same selected object.
    pub selected_item_location: Option<crate::lua_api::state::ItemLocationData>,
    pub selected_item_identity: Option<u64>,
    /// Explicit host observations for native predicates that have no row backing.
    pub pending_item_acceptance: std::collections::HashMap<(i32, u32), bool>,
    /// Native bookkeeping identifiers; Reset sets these to -1 and zero.
    pub selection_id: i32,
    pub record_id: u32,
    pub conversion_output_item_id: Option<u32>,
    pub cleansing_rows: Vec<ItemInteractionTooltipLine>,
}

/// Final cleansing row data supplied by the host; no row values or styles are inferred.
#[derive(Clone, Debug, Default)]
pub struct ItemInteractionTooltipLine {
    pub line_type: f64,
    pub left_text: String,
    pub left_color: Option<(f64, f64, f64)>,
    /// Supplied alpha for classification; absent RGB alpha is opaque.
    pub left_color_alpha: Option<f64>,
    pub wrap: bool,
}

/// INFERRED (R88z.z1 simulator mapping): empty-default lookups not represented
/// by selected-keystone state or the item model.
#[derive(Clone, Debug, Default)]
pub struct SlottedKeystoneTooltipInput {
    pub associated_player_guid: Option<String>,
    pub active_player_guid: Option<String>,
    pub display_season_id: Option<u32>,
    pub key_floors: Vec<SlottedKeystoneKeyFloor>,
    pub player_condition_results: HashMap<u32, bool>,
    /// `Some(None)` confirms a missing map record; an absent key is unsupplied.
    pub map_names: HashMap<u32, Option<String>>,
    /// Missing records and unavailable names do not produce affix-name rows.
    pub affix_names: HashMap<u32, Option<String>>,
}

#[derive(Clone, Debug, Default)]
pub struct SlottedKeystoneKeyFloor {
    pub display_season_id: u32,
    pub key_floor: u32,
    pub player_condition_id: u32,
}
