#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug)]
pub struct LanguageProficiency {
    pub required: u32,
    pub player: Option<u32>,
}
