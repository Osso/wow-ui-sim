use super::layout::LayoutState;
use crate::lua_api::state::HousingState;

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LayoutRoom {
    pub room_guid: String,
    /// The number that the floor and base room records use for this room.
    pub record_id: Option<i32>,
    #[serde(default)]
    pub connection_count: u32,
    /// What the room takes of the placement budget.
    #[serde(default)]
    pub placement_cost: u32,
    /// Clockwise, 0 to 3.
    #[serde(default)]
    pub quarter_turns: u8,
}

#[derive(Clone, Debug)]
pub enum RoomChange {
    Remove(String),
    Rotate { room_guid: String, left: bool },
}

impl LayoutState {
    pub fn room(&self, guid: &str) -> Option<&LayoutRoom> {
        self.rooms.iter().find(|room| room.room_guid == guid)
    }

    pub fn selection_is_in(&self, guid: &str) -> bool {
        self.room.as_deref() == Some(guid)
            || self
                .door
                .as_ref()
                .is_some_and(|door| door.room_guid == guid)
    }
}

impl HousingState {
    pub fn is_base_room(&self, guid: &str) -> bool {
        let record = self.layout.room(guid).and_then(|room| room.record_id);
        record.is_some() && record == self.base_room
    }

    pub fn take_out_room(&mut self, guid: &str) {
        let Some(room) = self.layout.room(guid).cloned() else {
            return;
        };
        self.layout.release_budget(room.placement_cost);
        self.layout.rooms.retain(|room| room.room_guid != guid);
        self.layout.connections.retain(|(room, _, _)| room != guid);
        if let Some(record) = room.record_id {
            self.base_room_floors.remove(&record);
        }
    }
}
