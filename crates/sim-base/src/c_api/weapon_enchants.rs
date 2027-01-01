/// ItemEnchantType.Temporary in the client API.
pub const TEMPORARY_ENCHANT_TYPE: u32 = 2;

/// Current server-provided enchant data; time remaining is in milliseconds.
#[derive(Clone, Debug)]
pub struct WeaponEnchant {
    pub enchant_type: u32,
    pub time_left: f64,
    pub charges: u32,
    pub enchant_id: u32,
    pub icon_id: u32,
}
