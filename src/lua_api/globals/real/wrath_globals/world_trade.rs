//! Merchant, loot, mail, trade, world map, taxi and stable.

mod merchant;

use super::{Aliases, Functions};
use crate::c_api::merchant_repair::{quote_repair_all, repair_all};
use crate::lua_api::globals::real::cursor_presentation::{
    hide_repair_cursor, in_repair_mode, show_buyback_sell_cursor, show_repair_cursor,
};

pub(super) const FUNCTIONS: Functions = &[
    ("CanMerchantRepair", merchant::can_merchant_repair),
    (
        "GetMerchantItemCostInfo",
        merchant::get_merchant_item_cost_info,
    ),
    (
        "GetMerchantItemCostItem",
        merchant::get_merchant_item_cost_item,
    ),
    ("GetMerchantItemInfo", merchant::get_merchant_item_info),
    ("GetRepairAllCost", quote_repair_all),
    ("HideRepairCursor", hide_repair_cursor),
    ("InRepairMode", in_repair_mode),
    ("PickupMerchantItem", merchant::pickup_merchant_item),
    ("RepairAllItems", repair_all),
    ("ShowBuybackSellCursor", show_buyback_sell_cursor),
    (
        "ShowContainerSellCursor",
        merchant::show_container_sell_cursor,
    ),
    (
        "ShowMerchantSellCursor",
        merchant::show_merchant_sell_cursor,
    ),
    ("ShowRepairCursor", show_repair_cursor),
];

pub(super) const ALIASES: Aliases = &[];
