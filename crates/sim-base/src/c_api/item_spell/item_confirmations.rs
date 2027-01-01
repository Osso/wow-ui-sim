#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationKind {
    BindAction,
    BindEnchant,
    ReplaceEnchant,
    ReplaceTradeEnchant,
    ReplaceTradeskillEnchant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmationTarget {
    Owned(u64),
    Trade(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConfirmation {
    pub kind: ConfirmationKind,
    pub target: ConfirmationTarget,
    pub spell_id: Option<u32>,
}

#[derive(Debug, Default)]
pub struct ItemConfirmationState {
    pub pending: Option<ItemConfirmation>,
    pub submitted: Vec<ItemConfirmation>,
}
