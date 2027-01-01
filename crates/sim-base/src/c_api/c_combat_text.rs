/// Owned values avoid retaining unrooted Lua strings during synchronous dispatch.
#[derive(Debug, Clone)]
pub enum PayloadValue {
    Number(f64),
    Text(String),
    Nil,
    Boolean(bool),
}
