#[cfg(classic_client_api)]
pub mod flight;

#[derive(Clone, Debug, PartialEq)]
pub struct TaxiMapNode {
    pub map_id: i32,
    pub node_id: u32,
    pub name: String,
    pub atlas_name: String,
    pub texture_kit: String,
    pub faction: u8,
    pub x: f64,
    pub y: f64,
    pub state: u8,
    pub slot_index: u32,
    pub undiscovered: bool,
    pub use_special_icon: bool,
    pub special_icon_cost_string: Option<String>,
    pub map_layer_transition: bool,
    pub world_map: WorldMapProjection,
    /// Rounded copper cost shared by the fare getter and the deferred departure.
    pub cost: u64,
    /// Hops `(sourceSlot, destinationSlot)` from the current node to this node.
    pub routes: Vec<(u32, u32)>,
    /// Unknown for a node that the host supplies.
    #[cfg(classic_client_api)]
    pub flight: Option<flight::Flight>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldMapProjection {
    pub node_flag: bool,
    pub condition_met: bool,
    pub result_map_id: i32,
    pub status: u32,
    pub x_offset: f64,
    pub y_offset: f64,
}

impl WorldMapProjection {
    pub fn is_accepted(&self) -> bool {
        self.node_flag && self.condition_met && self.result_map_id != 0 && self.status != 1
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxiMapState {
    pub nodes: Vec<TaxiMapNode>,
    pub ui_map_id: i32,
    pub selected_slot: Option<u32>,
    pub pending_fare: Option<i64>,
    #[cfg(classic_client_api)]
    pub landing: Option<flight::Landing>,
}
