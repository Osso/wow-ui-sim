pub mod rows;
pub(crate) use rows::ChatDisplayHeader;

/// The answer of the server to one `SetChannelPassword`.
#[derive(Debug)]
pub struct ChannelPasswordReply {
    pub local_id: usize,
    pub name: String,
    pub reason: &'static str,
}
