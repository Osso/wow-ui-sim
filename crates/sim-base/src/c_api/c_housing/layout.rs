use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LayoutState {
    pub room: Option<String>,
    pub door: Option<DoorSelection>,
    pub floorplan: Option<i32>,
    pub accessible_drag: Option<bool>,
    pub budget: Option<RoomBudget>,
    pub connections: BTreeSet<(String, i32, i32)>,
    #[cfg(modern_retail_api)]
    pub rooms: Vec<super::layout_rooms::LayoutRoom>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DoorSelection {
    pub component_id: i32,
    pub room_guid: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomBudget {
    pub maximum: Option<u32>,
    pub spent: Option<u32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrecisionState {
    pub active: Option<i32>,
    pub restrictions: BTreeMap<i32, i32>,
}

// HousingExpertModeUIDocumentation.lua:259–270,293–304 (both profiles).
pub const NO_RESTRICTION: i32 = 0;

#[cfg(modern_retail_api)]
impl LayoutState {
    pub fn is_dragging(&self) -> bool {
        self.accessible_drag.is_some()
    }

    pub(super) fn release_budget(&mut self, cost: u32) {
        let spent = self
            .budget
            .as_mut()
            .and_then(|budget| budget.spent.as_mut());
        if let Some(spent) = spent {
            *spent = spent.saturating_sub(cost);
        }
    }

    pub fn selected_room(&self) -> Option<String> {
        self.room.clone()
    }

    /// The room, the door and the floorplan of a pending stair operation.
    pub fn stair_target(&self) -> Option<(String, i32, i32)> {
        let door = self.door.as_ref()?;
        Some((door.room_guid.clone(), door.component_id, self.floorplan?))
    }
}

impl PrecisionState {
    #[cfg(modern_retail_api)]
    pub fn active(&self) -> Option<i32> {
        self.active
    }

    pub fn restriction(&self, submode: i32) -> i32 {
        self.restrictions
            .get(&submode)
            .copied()
            .unwrap_or(NO_RESTRICTION)
    }
}
