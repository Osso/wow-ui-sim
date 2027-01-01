pub mod world_map;
pub(crate) use world_map::shown_ui_map;

use super::Aliases;

pub const ALIASES: Aliases = &[
    ("AddTradeMoney", "C_TradeInfo", "AddTradeMoney"),
    ("GetCoinIcon", "C_CurrencyInfo", "GetCoinIcon"),
    ("GetCoinText", "C_CurrencyInfo", "GetCoinText"),
    (
        "GetCoinTextureString",
        "C_CurrencyInfo",
        "GetCoinTextureString",
    ),
    ("GetItemCount", "C_Item", "GetItemCount"),
];
