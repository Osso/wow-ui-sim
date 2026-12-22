//! Host-side inventory view binding and public compatibility delegates.

use super::SimState;
use crate::c_api::forever_startup::{BankTabData, StartupInputs};
use sim_inventory::{BankTabs, InventoryMut, InventoryView};

fn bank_tab_id(tab: &BankTabData) -> u32 {
    tab.id
}

fn bank_tabs(startup: &StartupInputs) -> BankTabs<'_, BankTabData> {
    BankTabs::new(
        &startup.purchased_bank_tabs,
        startup.should_use_player_bags_in_bank,
        bank_tab_id,
    )
}

impl SimState {
    pub(crate) fn inventory(&self) -> InventoryView<'_, BankTabData> {
        InventoryView::new(
            &self.bag_items,
            &self.bag_info,
            &self.new_bag_items,
            &self.item_tooltip_socket_projections,
            bank_tabs(&self.forever_startup),
        )
    }

    pub(crate) fn inventory_mut(&mut self) -> InventoryMut<'_, BankTabData> {
        let bag_items = &mut self.bag_items;
        let bag_info = &self.bag_info;
        let new_bag_items = &mut self.new_bag_items;
        let bank = bank_tabs(&self.forever_startup);
        InventoryMut::new(bag_items, bag_info, new_bag_items, bank)
    }

    /// Look up bag item at (bag, slot). Returns (item_id, stack_count).
    pub fn get_bag_item(&self, bag: i32, slot: i32) -> Option<(u32, i32)> {
        self.inventory().get_bag_item(bag, slot)
    }

    /// Count occupied slots in a bag.
    pub fn bag_occupied_slots(&self, bag: i32) -> i32 {
        self.inventory().bag_occupied_slots(bag)
    }

    /// Modern character bank capacities follow ownership; ordinary bags use their metadata.
    pub fn bag_num_slots(&self, bag: i32) -> i32 {
        self.inventory().bag_num_slots(bag)
    }

    pub fn bag_free_slots(&self, bag: i32) -> i32 {
        self.inventory().bag_free_slots(bag)
    }
}
