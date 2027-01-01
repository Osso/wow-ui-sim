use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionKind {
    Item,
    Spell,
    Category,
}

#[derive(Default, Debug)]
pub struct ActionObservations(pub HashMap<(ActionKind, u32), u8>);
