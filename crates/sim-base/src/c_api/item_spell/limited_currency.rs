#[derive(Debug, Clone)]
pub struct LimitedCurrencyItem {
    pub name: String,
    pub icon: u32,
    pub quantity: u32,
    pub max_quantity: u32,
    pub total_earned: u32,
}
