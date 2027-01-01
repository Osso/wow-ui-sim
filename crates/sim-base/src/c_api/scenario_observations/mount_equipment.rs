#[derive(Debug, Default)]
pub struct MountEquipment {
    pub applied: Option<u32>,
    pub pending: Option<PendingApply>,
}

#[derive(Copy, Clone, Debug)]
pub struct PendingApply {
    pub identity: u64,
    pub item: u32,
    pub origin: (i32, i32),
}
