#[derive(Clone, Copy, Debug)]
pub struct CharacterListFlags {
    pub nav_bar: bool,
    pub token_limited_mode: bool,
}

impl Default for CharacterListFlags {
    /// VERIFIED on Mists: the values before the message.
    fn default() -> Self {
        Self {
            nav_bar: true,
            token_limited_mode: false,
        }
    }
}
