pub mod model;

#[derive(Debug)]
pub enum ItemIdentity {
    Guid { bag: i32, slot: i32, item_id: u32 },
    Owned(u64),
    Hyperlink(String),
}
