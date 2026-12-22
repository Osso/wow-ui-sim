//! Host-side inventory view binding and public compatibility delegates.

use super::SimState;
use sim_inventory::{InventoryMut, InventoryView};

impl SimState {
    pub(crate) fn inventory(&self) -> InventoryView<'_, impl Iterator<Item = (i32, u32)> + Clone> {
        let purchased = self
            .forever_startup
            .purchased_bank_tabs
            .iter()
            .flat_map(|(&bank, tabs)| tabs.iter().map(move |tab| (bank, tab.id)));
        InventoryView::new(
            &self.bag_items,
            &self.bag_info,
            &self.new_bag_items,
            &self.item_tooltip_socket_projections,
            purchased,
            self.forever_startup.should_use_player_bags_in_bank,
        )
    }

    pub(crate) fn inventory_mut(&mut self) -> InventoryMut<'_> {
        InventoryMut::new(&mut self.bag_items, &self.bag_info, &mut self.new_bag_items)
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
