//! Merchant, loot, mail, trade, world map, taxi and stable.

mod loot;
mod mail;
mod master_loot;
mod merchant;
mod stable;
mod world_map;
pub(crate) use world_map::{player_ui_map, shown_ui_map};

use super::{Aliases, Functions};
use crate::c_api::c_pvp::outdoor_wait_state;
use crate::c_api::c_trade_info::pickup_trade_money;
use crate::c_api::container_purchase::refund;
use crate::c_api::item_spell::item_confirmations;
use crate::c_api::item_spell::item_use_confirm::{confirm_on_use, end_bound_tradeable};
use crate::c_api::merchant_repair::{quote_repair_all, repair_all};
use crate::c_api::quest_objectives::{get_item_drop, get_item_drop_count};
use crate::lua_api::globals::real::classic_pet_stable as pet_stable;
use crate::lua_api::globals::real::cursor_presentation::{
    hide_repair_cursor, in_repair_mode, show_buyback_sell_cursor, show_repair_cursor,
};
use crate::lua_api::globals::real::wrath_trade::{accept_trade, set_trade_money};

pub(crate) use world_map::quests::register_blob_methods;

pub(super) const FUNCTIONS: Functions = &[
    ("AcceptTrade", accept_trade),
    ("BindEnchant", item_confirmations::bind_enchant),
    ("BuyStableSlot", pet_stable::buy_stable_slot),
    (
        "CanQueueForWintergrasp",
        outdoor_wait_state::can_queue_for_wintergrasp,
    ),
    ("CanMerchantRepair", merchant::can_merchant_repair),
    ("ClickStablePet", pet_stable::click_stable_pet),
    ("ConfirmBindOnUse", confirm_on_use),
    ("ConfirmLootSlot", loot::confirm_loot_slot),
    ("ContainerRefundItemPurchase", refund::confirm),
    (
        "DungeonUsesTerrainMap",
        world_map::floors::dungeon_uses_terrain_map,
    ),
    ("EndBoundTradeable", end_bound_tradeable),
    (
        "GetContainerItemPurchaseInfo",
        merchant::get_container_item_purchase_info,
    ),
    (
        "GetContainerItemPurchaseItem",
        merchant::get_container_item_purchase_item,
    ),
    ("GetArenaCurrency", merchant::get_arena_currency),
    (
        "GetBattlefieldMapIconScale",
        crate::c_api::c_pvp::battlefield_vehicles::map_icon_scale,
    ),
    ("GetCorpseMapPosition", world_map::get_corpse_map_position),
    (
        "GetDeathReleasePosition",
        world_map::get_death_release_position,
    ),
    ("GetCurrentMapAreaID", world_map::get_current_map_area_id),
    (
        "GetCurrentMapDungeonLevel",
        world_map::floors::get_current_map_dungeon_level,
    ),
    ("GetHonorCurrency", merchant::get_honor_currency),
    ("GetInboxHeaderInfo", mail::get_inbox_header_info),
    ("GetInboxItem", mail::get_inbox_item),
    ("GetInboxText", mail::get_inbox_text),
    ("GetItemGem", crate::c_api::item_spell::get_item_gem),
    ("GetLootSlotInfo", loot::get_loot_slot_info),
    ("GetMapContinents", world_map::get_map_continents),
    ("GetMapInfo", world_map::get_map_info),
    (
        "GetMapOverlayInfo",
        world_map::overlays::get_map_overlay_info,
    ),
    ("GetMapZones", world_map::get_map_zones),
    (
        "GetMerchantItemCostInfo",
        merchant::get_merchant_item_cost_info,
    ),
    (
        "GetMerchantItemCostItem",
        merchant::get_merchant_item_cost_item,
    ),
    (
        "GetMasterLootCandidate",
        master_loot::get_master_loot_candidate,
    ),
    ("GetMerchantItemInfo", merchant::get_merchant_item_info),
    (
        "GetNextStableSlotCost",
        pet_stable::get_next_stable_slot_cost,
    ),
    (
        "GetNumDungeonMapLevels",
        world_map::floors::get_num_dungeon_map_levels,
    ),
    (
        "GetNumMapOverlays",
        world_map::overlays::get_num_map_overlays,
    ),
    ("GetNumQuestItemDrops", get_item_drop_count),
    ("GetNumStablePets", pet_stable::get_num_stable_pets),
    ("GetNumStableSlots", pet_stable::get_num_stable_slots),
    ("GetPetFoodTypes", pet_stable::get_pet_food_types),
    ("GetPetTalentTree", stable::get_pet_talent_tree),
    ("GetPlayerMapPosition", world_map::get_player_map_position),
    ("GetQuestLogItemDrop", get_item_drop),
    ("GetRepairAllCost", quote_repair_all),
    ("GetSelectedStablePet", pet_stable::get_selected_stable_pet),
    (
        "GetStablePetFoodTypes",
        pet_stable::get_stable_pet_food_types,
    ),
    ("GetStablePetInfo", pet_stable::get_stable_pet_info),
    (
        "GetWintergraspWaitTime",
        outdoor_wait_state::get_wintergrasp_wait_time,
    ),
    ("GiveMasterLoot", master_loot::give_master_loot),
    ("HideRepairCursor", hide_repair_cursor),
    ("InRepairMode", in_repair_mode),
    ("IsAtStableMaster", stable::is_at_stable_master),
    ("IsZoomOutAvailable", world_map::is_zoom_out_available),
    ("LootSlot", loot::loot_slot),
    (
        "SetPetStablePaperdoll",
        pet_stable::set_pet_stable_paperdoll,
    ),
    ("LootSlotIsCoin", loot::loot_slot_is_coin),
    ("LootSlotIsItem", loot::loot_slot_is_item),
    ("PickupStablePet", pet_stable::pickup_stable_pet),
    ("PickupTradeMoney", pickup_trade_money),
    ("ProcessMapClick", world_map::process_map_click),
    (
        "QuestMapUpdateAllQuests",
        world_map::quests::quest_map_update_all_quests,
    ),
    (
        "QuestPOIGetIconInfo",
        world_map::quests::quest_poi_get_icon_info,
    ),
    (
        "QuestPOIGetQuestIDByVisibleIndex",
        world_map::quests::quest_poi_get_quest_id_by_visible_index,
    ),
    ("RepairAllItems", repair_all),
    ("ReplaceEnchant", item_confirmations::replace_enchant),
    (
        "ReplaceTradeEnchant",
        item_confirmations::replace_trade_enchant,
    ),
    (
        "SetDungeonMapLevel",
        world_map::floors::set_dungeon_map_level,
    ),
    ("SetMapByID", world_map::set_map_by_id),
    ("SetMapToCurrentZone", world_map::set_map_to_current_zone),
    ("SetMapZoom", world_map::set_map_zoom),
    ("SetTradeMoney", set_trade_money),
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
    ("TakeInboxTextItem", mail::take_inbox_text_item),
    ("UpdateMapHighlight", world_map::update_map_highlight),
    ("ZoomOut", world_map::zoom_out),
];

pub(super) const ALIASES: Aliases = &[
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
