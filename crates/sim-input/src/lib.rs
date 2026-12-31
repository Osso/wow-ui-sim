//! Input device style and target selection, independent of the runtime.

mod nearest;
mod target;

pub use nearest::{
    DirectionQuery, NearestCategory, NearestTargetList, SpatialSelection, nearest_in_direction,
};
pub use target::{NearestTargetUnit, NearestTargetWorld, TargetInfo, UnitInteraction};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputInterfaceStyle {
    #[default]
    Mkb = 0,
    Gamepad = 1,
}

impl InputInterfaceStyle {
    /// Store `style` and return the old style, or `None` when it was already selected.
    pub fn transition_to(&mut self, style: Self) -> Option<Self> {
        let old = std::mem::replace(self, style);
        (old != style).then_some(old)
    }
}

#[cfg(test)]
mod tests {
    use super::InputInterfaceStyle::{Gamepad, Mkb};

    #[test]
    fn style_change_returns_old_style_only_on_transition() {
        let mut style = Mkb;
        let changes = [Mkb, Gamepad, Gamepad, Mkb].map(|next| style.transition_to(next));
        assert_eq!(changes, [None, Some(Mkb), None, Some(Gamepad)]);
        assert_eq!(style, Mkb);
    }
}
