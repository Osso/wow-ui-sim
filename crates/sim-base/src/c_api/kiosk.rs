#[derive(Clone, Debug, Default, PartialEq)]
pub struct KioskSession {
    pub enabled: bool,
    pub competitive: bool,
    pub login_info: Option<KioskLoginInfo>,
    pub mode: u8,
    pub elapsed_time: f32,
    pub duration: f32,
    /// INFERRED clock mapping for W11 `max(end - now, 0)`.
    pub end_time: f64,
    pub threshold1: f32,
    pub threshold1_active: bool,
    pub threshold2: f32,
    pub threshold2_active: bool,
    #[cfg(modern_retail_api)]
    pub housing_reset_pending: bool,
    #[cfg(ptr_forever_api)]
    pub blizzcon: blizzcon::Session,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KioskLoginInfo {
    pub account_name: String,
    pub password: String,
    pub realm_address: String,
}

#[cfg(ptr_forever_api)]
pub mod blizzcon;
