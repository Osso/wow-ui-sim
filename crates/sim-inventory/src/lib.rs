//! Bag, item, appearance and socket inventory state, independent of the runtime.

use std::collections::{HashMap, HashSet};

pub const CHARACTER_BANK_TYPE: i32 = 0;
pub const ACCOUNT_BANK_TYPE: i32 = 2;
/// Second fishing accessory of the modern clients.
pub const LAST_PROFESSION_SLOT_ID: i32 = 30;

const BANK_TAB_CAPACITY: i32 = 98;
/// PTR and Forever have nine tabs in each bank; Retail has six and five.
const NINE_BANK_TABS: bool = cfg!(any(feature = "client-ptr", feature = "client-wowforever"));
/// `CharacterBankTab_*` of the client's `Enum.BagIndex`.
const CHARACTER_BANK_TABS: std::ops::RangeInclusive<i32> =
    if NINE_BANK_TABS { 6..=14 } else { 6..=11 };
/// `AccountBankTab_*` of the client's `Enum.BagIndex`.
const ACCOUNT_BANK_TABS: std::ops::RangeInclusive<i32> =
    if NINE_BANK_TABS { 15..=23 } else { 12..=16 };
/// The last bank tab container of the modern clients.
pub const LAST_BANK_TAB_ID: i32 = *ACCOUNT_BANK_TABS.end();
/// `CONTAINER_BAG_OFFSET` of each client's vendor constants: bag `n` is inventory
/// slot offset + n. All bag slot numbers come from here.
const CONTAINER_BAG_OFFSET: i32 = if cfg!(feature = "client-wrath") {
    19
} else {
    30
};
const FIRST_CARRIED_BAG_ID: i32 = 1;
const LAST_GENERAL_BAG_ID: i32 = 4;
/// Bag 5 is the reagent bag of the modern clients; on the others it is the first
/// bank bag.
pub const LAST_CARRIED_BAG_ID: i32 = if uses_distinct_profession_slots() {
    LAST_GENERAL_BAG_ID + 1
} else {
    LAST_GENERAL_BAG_ID
};
/// The backpack and the equipped bags that the character carries.
pub const CARRIED_BAG_IDS: std::ops::RangeInclusive<i32> = 0..=LAST_CARRIED_BAG_ID;

pub const fn is_reagent_bag_id(bag: i32) -> bool {
    bag > LAST_GENERAL_BAG_ID && bag <= LAST_CARRIED_BAG_ID
}

pub const fn uses_distinct_profession_slots() -> bool {
    cfg!(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))
}

/// Inventory slot of `Bag<index>Slot`; index 4 is the reagent bag slot.
pub const fn named_bag_slot(index: i32) -> i32 {
    CONTAINER_BAG_OFFSET + FIRST_CARRIED_BAG_ID + index
}

pub const fn carried_bag_inventory_slot(bag: i32) -> Option<i32> {
    if bag >= FIRST_CARRIED_BAG_ID && bag <= LAST_CARRIED_BAG_ID {
        Some(named_bag_slot(bag - FIRST_CARRIED_BAG_ID))
    } else {
        None
    }
}

/// Bank of a tab container of the modern clients, bought or not.
pub fn modern_bank_type(bag: i32) -> Option<i32> {
    if CHARACTER_BANK_TABS.contains(&bag) {
        return Some(CHARACTER_BANK_TYPE);
    }
    ACCOUNT_BANK_TABS
        .contains(&bag)
        .then_some(ACCOUNT_BANK_TYPE)
}

/// Bank of a tab container of this client; the Classic clients have none.
fn tab_bank_type(bag: i32) -> Option<i32> {
    let has_tabs = cfg!(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    modern_bank_type(bag).filter(|_| has_tabs)
}

pub fn is_named_bag_slot(slot: i32) -> bool {
    let last = if uses_distinct_profession_slots() {
        named_bag_slot(4)
    } else {
        named_bag_slot(5)
    };
    (named_bag_slot(0)..=last).contains(&slot)
}

/// Supplied appearance modifiers on an individual item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AppliedTransmog {
    pub appearance_id: i32,
    pub secondary_appearance_id: i32,
    pub illusion_id: i32,
}

/// An item in a bag slot.
#[derive(Debug, Clone)]
pub struct BagItem {
    /// Simulator-owned identity, assigned when an operation needs one.
    pub owned_identity: Option<u64>,
    pub item_id: u32,
    pub stack_count: i32,
    pub hyperlink: Option<String>,
    pub durability: Option<(u32, u32)>,
    pub applied_transmog: Option<AppliedTransmog>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagInfo {
    pub num_slots: i32,
    pub family: i32,
    pub name: Option<String>,
    pub inventory_slot: Option<i32>,
    pub item_id: Option<u32>,
    pub hyperlink: Option<String>,
    /// Identity of an equipped bag when no equipment item represents it.
    pub owned_identity: Option<u64>,
}

impl BagInfo {
    pub fn default_bags() -> HashMap<i32, Self> {
        let mut bags = HashMap::new();
        for (bag, num_slots) in [
            (-4, 7),
            (-1, 28),
            (0, 16),
            (1, 16),
            (2, 16),
            (3, 16),
            (4, 16),
            (5, 0),
        ] {
            bags.insert(
                bag,
                Self {
                    num_slots,
                    family: 0,
                    name: (bag == 0).then(|| "Backpack".to_string()),
                    inventory_slot: carried_bag_inventory_slot(bag),
                    item_id: None,
                    hyperlink: None,
                    owned_identity: None,
                },
            );
        }
        bags
    }
}

/// One host-supplied instance socket row. Native row selection remains UNKNOWN.
#[derive(Clone, Debug, Default)]
pub struct ItemSocketProjectionRow {
    pub socket_type: Option<String>,
    pub gem_icon: Option<String>,
    pub gem_item_id: Option<u32>,
}

// Carried bags always use metadata, never purchased bank tabs. The reagent bag has
// family 0 too, but takes reagents only.
fn free_general_bag_slots<'a>(
    bag_items: &'a HashMap<(i32, i32), BagItem>,
    bag_info: &'a HashMap<i32, BagInfo>,
) -> impl Iterator<Item = (i32, i32)> + 'a {
    (0..=LAST_GENERAL_BAG_ID)
        .filter_map(move |bag| {
            let info = bag_info.get(&bag)?;
            (info.family == 0).then_some((bag, info.num_slots))
        })
        .flat_map(|(bag, slots)| (1..=slots).map(move |slot| (bag, slot)))
        .filter(move |slot| !bag_items.contains_key(slot))
}

/// Borrowed read-only inventory view over the host's authoritative maps.
pub struct InventoryView<'a, I> {
    bag_items: &'a HashMap<(i32, i32), BagItem>,
    bag_info: &'a HashMap<i32, BagInfo>,
    new_bag_items: &'a HashSet<(i32, i32)>,
    socket_projections: &'a HashMap<u64, Vec<ItemSocketProjectionRow>>,
    purchased_tabs: I,
    player_bags_in_bank: bool,
}

impl<'a, I: Iterator<Item = (i32, u32)> + Clone> InventoryView<'a, I> {
    pub fn new(
        bag_items: &'a HashMap<(i32, i32), BagItem>,
        bag_info: &'a HashMap<i32, BagInfo>,
        new_bag_items: &'a HashSet<(i32, i32)>,
        socket_projections: &'a HashMap<u64, Vec<ItemSocketProjectionRow>>,
        purchased_tabs: I,
        player_bags_in_bank: bool,
    ) -> Self {
        Self {
            bag_items,
            bag_info,
            new_bag_items,
            socket_projections,
            purchased_tabs,
            player_bags_in_bank,
        }
    }

    pub fn bag_num_slots(&self, bag: i32) -> i32 {
        let bank = tab_bank_type(bag);
        if bank.is_some_and(|bank| !self.is_purchased(bank, bag)) {
            return 0;
        }
        if self.fixed_bank_type(bag).is_some() {
            return BANK_TAB_CAPACITY;
        }
        self.bag_info.get(&bag).map_or(0, |info| info.num_slots)
    }

    fn is_purchased(&self, bank: i32, bag: i32) -> bool {
        let mut purchased = self.purchased_tabs.clone();
        purchased.any(|tab| tab == (bank, bag as u32))
    }

    /// Bank of a tab with the fixed capacity. A character bank with player bags has none.
    pub fn fixed_bank_type(&self, bag: i32) -> Option<i32> {
        tab_bank_type(bag).filter(|bank| *bank != CHARACTER_BANK_TYPE || !self.player_bags_in_bank)
    }

    pub fn bag_free_slots(&self, bag: i32) -> i32 {
        (1..=self.bag_num_slots(bag))
            .filter(|slot| !self.bag_items.contains_key(&(bag, *slot)))
            .count() as i32
    }

    pub fn free_general_bag_slots(self) -> impl Iterator<Item = (i32, i32)> + 'a {
        free_general_bag_slots(self.bag_items, self.bag_info)
    }

    pub fn get_bag_item(&self, bag: i32, slot: i32) -> Option<(u32, i32)> {
        self.bag_items
            .get(&(bag, slot))
            .map(|item| (item.item_id, item.stack_count))
    }

    pub fn bag_occupied_slots(&self, bag: i32) -> i32 {
        self.bag_items.keys().filter(|(b, _)| *b == bag).count() as i32
    }

    pub fn owned_socket_rows(&self, identity: Option<u64>) -> &'a [ItemSocketProjectionRow] {
        identity
            .and_then(|id| self.socket_projections.get(&id))
            .map_or(&[], Vec::as_slice)
    }

    pub fn is_new_item(&self, slot: (i32, i32)) -> bool {
        self.new_bag_items.contains(&slot) && self.bag_items.contains_key(&slot)
    }
}

/// Borrowed mutable inventory view over the host's authoritative maps.
pub struct InventoryMut<'a> {
    bag_items: &'a mut HashMap<(i32, i32), BagItem>,
    bag_info: &'a HashMap<i32, BagInfo>,
    new_bag_items: &'a mut HashSet<(i32, i32)>,
}

impl<'a> InventoryMut<'a> {
    pub fn new(
        bag_items: &'a mut HashMap<(i32, i32), BagItem>,
        bag_info: &'a HashMap<i32, BagInfo>,
        new_bag_items: &'a mut HashSet<(i32, i32)>,
    ) -> Self {
        Self {
            bag_items,
            bag_info,
            new_bag_items,
        }
    }

    pub fn receive_bag_item(&mut self, item: BagItem) -> Option<i32> {
        let destination = free_general_bag_slots(self.bag_items, self.bag_info).next()?;
        self.insert_new_bag_item(destination, item);
        Some(destination.0)
    }

    pub fn insert_new_bag_item(&mut self, slot: (i32, i32), item: BagItem) -> Option<BagItem> {
        self.new_bag_items.insert(slot);
        self.bag_items.insert(slot, item)
    }

    pub fn remove_bag_item(&mut self, slot: (i32, i32)) -> Option<BagItem> {
        self.new_bag_items.remove(&slot);
        self.bag_items.remove(&slot)
    }

    pub fn remove_new_item(&mut self, slot: (i32, i32)) {
        self.new_bag_items.remove(&slot);
    }

    pub fn clear_new_items(&mut self) {
        self.new_bag_items.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        bag_items: HashMap<(i32, i32), BagItem>,
        bag_info: HashMap<i32, BagInfo>,
        new_bag_items: HashSet<(i32, i32)>,
        socket_projections: HashMap<u64, Vec<ItemSocketProjectionRow>>,
        tabs: HashMap<i32, Vec<u32>>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                bag_items: HashMap::new(),
                bag_info: HashMap::new(),
                new_bag_items: HashSet::new(),
                socket_projections: HashMap::new(),
                tabs: HashMap::new(),
            }
        }

        fn view(
            &self,
            player_bags: bool,
        ) -> InventoryView<'_, impl Iterator<Item = (i32, u32)> + Clone> {
            InventoryView::new(
                &self.bag_items,
                &self.bag_info,
                &self.new_bag_items,
                &self.socket_projections,
                self.tabs
                    .iter()
                    .flat_map(|(&bank, tabs)| tabs.iter().map(move |&id| (bank, id))),
                player_bags,
            )
        }

        fn mut_view(&mut self) -> InventoryMut<'_> {
            InventoryMut::new(&mut self.bag_items, &self.bag_info, &mut self.new_bag_items)
        }
    }

    fn bag_info(num_slots: i32, family: i32) -> BagInfo {
        BagInfo {
            num_slots,
            family,
            name: None,
            inventory_slot: None,
            item_id: None,
            hyperlink: None,
            owned_identity: None,
        }
    }

    fn bag_item(item_id: u32) -> BagItem {
        BagItem {
            owned_identity: None,
            item_id,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        }
    }

    #[test]
    fn ordinary_slots_and_counts_follow_bag_metadata() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(3, 0));
        fixture.bag_items.insert((0, 1), bag_item(11));
        fixture.bag_items.insert((0, 3), bag_item(13));
        let view = fixture.view(false);
        assert_eq!(view.bag_num_slots(0), 3);
        assert_eq!(view.bag_num_slots(9), 0);
        assert_eq!(view.bag_free_slots(0), 1);
        assert_eq!(view.bag_occupied_slots(0), 2);
        assert_eq!(view.get_bag_item(0, 1), Some((11, 1)));
        assert_eq!(view.get_bag_item(0, 2), None);
    }

    #[test]
    fn general_bag_slots_skip_occupied_and_non_general_bags() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(2, 0));
        fixture.bag_info.insert(1, bag_info(1, 1));
        fixture.bag_info.insert(2, bag_info(1, 0));
        fixture.bag_items.insert((0, 1), bag_item(11));
        let slots: Vec<_> = fixture.view(false).free_general_bag_slots().collect();
        assert_eq!(slots, vec![(0, 2), (2, 1)]);
    }

    #[cfg(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn a_received_item_does_not_go_into_the_reagent_bag() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(5, bag_info(32, 0));
        assert_eq!(fixture.mut_view().receive_bag_item(bag_item(42)), None);
        fixture.bag_info.insert(4, bag_info(1, 0));
        assert_eq!(fixture.mut_view().receive_bag_item(bag_item(42)), Some(4));
    }

    #[test]
    fn receive_uses_first_free_general_bag_and_marks_new() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(1, 0));
        fixture.bag_info.insert(1, bag_info(2, 0));
        let first = fixture.mut_view().receive_bag_item(bag_item(42));
        assert_eq!(first, Some(0));
        let second = fixture.mut_view().receive_bag_item(bag_item(43));
        assert_eq!(second, Some(1));
        let view = fixture.view(false);
        assert!(view.is_new_item((0, 1)));
        assert!(view.is_new_item((1, 1)));
        assert_eq!(view.get_bag_item(1, 1), Some((43, 1)));
    }

    #[test]
    fn receive_returns_none_when_general_bags_are_full() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(1, 0));
        fixture.bag_info.insert(1, bag_info(1, 1));
        fixture.bag_items.insert((0, 1), bag_item(11));
        assert_eq!(fixture.mut_view().receive_bag_item(bag_item(42)), None);
        assert!(!fixture.new_bag_items.contains(&(0, 1)));
        assert!(!fixture.new_bag_items.contains(&(1, 1)));
    }

    #[test]
    fn replacement_and_removal_update_newness() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(1, 0));
        let old = fixture.mut_view().insert_new_bag_item((0, 1), bag_item(10));
        assert!(old.is_none());
        let replaced = fixture.mut_view().insert_new_bag_item((0, 1), bag_item(20));
        assert_eq!(replaced.map(|item| item.item_id), Some(10));
        assert!(fixture.view(false).is_new_item((0, 1)));
        let removed = fixture.mut_view().remove_bag_item((0, 1));
        assert_eq!(removed.map(|item| item.item_id), Some(20));
        assert!(!fixture.new_bag_items.contains(&(0, 1)));
        assert!(fixture.bag_items.is_empty());
    }

    #[test]
    fn acknowledgement_keeps_item_and_clear_removes_markers() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(0, bag_info(2, 0));
        fixture.mut_view().insert_new_bag_item((0, 1), bag_item(10));
        fixture.mut_view().insert_new_bag_item((0, 2), bag_item(20));
        fixture.mut_view().remove_new_item((0, 1));
        {
            let view = fixture.view(false);
            assert!(!view.is_new_item((0, 1)));
            assert_eq!(view.get_bag_item(0, 1), Some((10, 1)));
            assert!(view.is_new_item((0, 2)));
        }
        fixture.mut_view().clear_new_items();
        assert!(!fixture.view(false).is_new_item((0, 2)));
        assert_eq!(fixture.bag_items.len(), 2);
    }

    #[test]
    fn socket_projection_uses_owned_identity_with_empty_fallback() {
        let mut fixture = Fixture::new();
        let row = ItemSocketProjectionRow {
            socket_type: Some("Red".into()),
            gem_icon: Some("icon".into()),
            gem_item_id: Some(7),
        };
        fixture.socket_projections.insert(5, vec![row]);
        let view = fixture.view(false);
        let rows = view.owned_socket_rows(Some(5));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].socket_type.as_deref(), Some("Red"));
        assert_eq!(rows[0].gem_icon.as_deref(), Some("icon"));
        assert_eq!(rows[0].gem_item_id, Some(7));
        assert!(view.owned_socket_rows(Some(6)).is_empty());
        assert!(view.owned_socket_rows(None).is_empty());
    }

    #[cfg(not(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    #[test]
    fn legacy_profile_uses_legacy_slots() {
        assert!(!uses_distinct_profession_slots());
        let first = if cfg!(feature = "client-wrath") {
            20
        } else {
            31
        };
        assert_eq!(named_bag_slot(0), first);
        assert_eq!(named_bag_slot(4), first + 4);
        // Bag 1 is `GetInventorySlotInfo("Bag0Slot")`, the first named bag slot.
        assert_eq!(carried_bag_inventory_slot(0), None);
        assert_eq!(carried_bag_inventory_slot(1), Some(first));
        assert_eq!(carried_bag_inventory_slot(4), Some(first + 3));
        assert_eq!(carried_bag_inventory_slot(5), None);
        assert!(is_named_bag_slot(first));
        assert!(is_named_bag_slot(first + 5));
        assert!(!is_named_bag_slot(first - 1));
        assert!(!is_named_bag_slot(first + 6));
        let bags = BagInfo::default_bags();
        assert_eq!(bags[&0].name.as_deref(), Some("Backpack"));
        assert_eq!(bags[&-4].inventory_slot, None);
        assert_eq!(bags[&1].inventory_slot, Some(first));
        assert_eq!(bags[&5].num_slots, 0);
    }

    #[cfg(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn modern_profiles_use_distinct_profession_slots() {
        assert!(uses_distinct_profession_slots());
        assert_eq!(LAST_PROFESSION_SLOT_ID, 30);
        assert_eq!(named_bag_slot(0), 31);
        assert_eq!(named_bag_slot(4), 35);
        assert_eq!(carried_bag_inventory_slot(0), None);
        assert_eq!(carried_bag_inventory_slot(1), Some(31));
        assert_eq!(carried_bag_inventory_slot(5), Some(35));
        assert_eq!(carried_bag_inventory_slot(6), None);
        assert!(is_named_bag_slot(31));
        assert!(is_named_bag_slot(35));
        assert!(!is_named_bag_slot(30));
        assert!(!is_named_bag_slot(36));
        let bags = BagInfo::default_bags();
        assert_eq!(bags[&0].name.as_deref(), Some("Backpack"));
        assert_eq!(bags[&0].inventory_slot, None);
        assert_eq!(bags[&1].inventory_slot, Some(31));
        assert_eq!(bags[&5].inventory_slot, Some(35));
    }

    #[cfg(all(
        feature = "profile-retail",
        not(feature = "client-ptr"),
        not(feature = "client-wowforever")
    ))]
    #[test]
    fn retail_bank_capacities_follow_purchased_tab_ids() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(6, bag_info(12, 0));
        fixture.bag_info.insert(0, bag_info(16, 0));
        fixture.tabs.insert(CHARACTER_BANK_TYPE, vec![6]);
        fixture.tabs.insert(ACCOUNT_BANK_TYPE, vec![12]);
        let view = fixture.view(false);
        assert_eq!(view.bag_num_slots(6), 98);
        assert_eq!(view.bag_num_slots(7), 0);
        assert_eq!(view.bag_num_slots(12), 98);
        assert_eq!(view.bag_num_slots(13), 0);
        assert_eq!(view.bag_num_slots(0), 16);
        assert_eq!(view.fixed_bank_type(6), Some(CHARACTER_BANK_TYPE));
    }

    #[cfg(all(
        feature = "profile-retail",
        not(feature = "client-ptr"),
        not(feature = "client-wowforever")
    ))]
    #[test]
    fn retail_ordinary_bag_ignores_unrelated_bank_tabs() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(1, bag_info(16, 0));
        fixture.tabs.insert(CHARACTER_BANK_TYPE, vec![1]);
        let view = fixture.view(false);
        assert_eq!(view.bag_num_slots(1), 16);
        assert_eq!(view.bag_free_slots(1), 16);
    }

    #[cfg(all(
        feature = "client-ptr",
        not(feature = "profile-retail"),
        not(feature = "client-wowforever")
    ))]
    #[test]
    fn ptr_purchased_tabs_have_the_fixed_capacity() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(6, bag_info(12, 0));
        fixture.tabs.insert(CHARACTER_BANK_TYPE, vec![6]);
        assert_eq!(fixture.view(false).bag_num_slots(6), 98);
        assert_eq!(fixture.view(false).bag_num_slots(7), 0);
    }

    #[cfg(all(
        feature = "client-wowforever",
        not(feature = "profile-retail"),
        not(feature = "client-ptr")
    ))]
    #[test]
    fn forever_bank_tabs_follow_player_bags_mode_and_purchase() {
        let mut fixture = Fixture::new();
        fixture.bag_info.insert(6, bag_info(12, 0));
        fixture.bag_info.insert(15, bag_info(12, 0));
        fixture.tabs.insert(CHARACTER_BANK_TYPE, vec![6]);
        fixture.tabs.insert(ACCOUNT_BANK_TYPE, vec![15]);
        let fixed = fixture.view(false);
        assert_eq!(fixed.bag_num_slots(6), 98);
        assert_eq!(fixed.bag_num_slots(7), 0);
        assert_eq!(fixed.bag_num_slots(15), 98);
        assert_eq!(fixed.bag_num_slots(16), 0);
        assert_eq!(fixed.fixed_bank_type(6), Some(CHARACTER_BANK_TYPE));
        assert_eq!(fixed.fixed_bank_type(15), Some(ACCOUNT_BANK_TYPE));
        assert_eq!(fixed.fixed_bank_type(5), None);
        let player_bags = fixture.view(true);
        assert_eq!(player_bags.bag_num_slots(6), 12);
        assert_eq!(player_bags.bag_num_slots(15), 98);
        assert_eq!(player_bags.fixed_bank_type(6), None);
        assert_eq!(player_bags.fixed_bank_type(15), Some(ACCOUNT_BANK_TYPE));
    }
}
