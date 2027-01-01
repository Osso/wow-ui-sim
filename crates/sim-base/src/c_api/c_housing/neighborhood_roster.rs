#[derive(Clone, Debug)]
pub enum RosterChange {
    Evict(i32),
    SetType(String, i32),
    TransferOwnership(String),
}
