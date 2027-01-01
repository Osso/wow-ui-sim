use super::room_customization::{RoomComponent, RoomCustomizationState};

/// `Enum.HousingRoomComponentType.Wall`.
const WALL: i32 = 1;
/// `Enum.HousingRoomComponentDoorType`: None, Doorway and Threshold.
const DOOR_TYPES: std::ops::RangeInclusive<i32> = 0..=2;

#[derive(Clone, Debug)]
pub enum ComponentChange {
    Theme(i32),
    Wallpaper(i32),
    DoorType { component_id: i32, door_type: i32 },
}

/// A change of components, with the component that a refusal names.
#[derive(Clone, Debug)]
pub struct RoomRequest {
    pub room_guid: String,
    pub component_id: i32,
    pub change: ComponentChange,
}

impl ComponentChange {
    /// True when the component took a new value.
    fn apply(&self, component: &mut RoomComponent) -> bool {
        match *self {
            Self::Theme(theme) => {
                component.available_theme_sets.contains(&theme)
                    && component.current_theme_set.replace(theme) != Some(theme)
            }
            Self::Wallpaper(texture) => {
                component.component_type == WALL
                    && component.current_texture.replace(texture) != Some(texture)
            }
            Self::DoorType {
                component_id,
                door_type,
            } => {
                component.component_id == component_id
                    && DOOR_TYPES.contains(&door_type)
                    && std::mem::replace(&mut component.door_type, door_type) != door_type
            }
        }
    }
}

impl RoomCustomizationState {
    /// The component IDs that changed. The model knows the selected and the hovered component.
    pub fn change_room(&mut self, room_guid: &str, change: &ComponentChange) -> Vec<i32> {
        let mut changed = Vec::new();
        for component in [&mut self.selected, &mut self.hovered]
            .into_iter()
            .flatten()
        {
            if component.room_guid != room_guid || !component.can_be_customized {
                continue;
            }
            if change.apply(component) && !changed.contains(&component.component_id) {
                changed.push(component.component_id);
            }
        }
        changed
    }
}
