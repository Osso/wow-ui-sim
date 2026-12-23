//! Container numbers, inventory slot numbers and bank bag prices of the classic
//! clients, one table per client. See `docs/specs/classic-bags-bank.md`.

use crate::client_profile::{ACTIVE, ClientProfile};

pub(crate) const BANK_CONTAINER: i32 = -1;
pub(crate) const KEYRING_CONTAINER: i32 = -2;
pub(crate) const KEYRING_SLOTS: i32 = 32;
/// Slot `k` of this container reads the bag in bank bag slot `k`.
pub(crate) const BANK_BAG_CONTAINER: i32 = -4;
/// The vendor bank buttons open `ToggleBag(k + NUM_BAG_SLOTS)`.
pub(crate) const FIRST_BANK_BAG: i32 = sim_inventory::LAST_CARRIED_BAG_ID + 1;
/// `BankBagSlotPrices` rows past the last slot.
const NO_FURTHER_SLOT_COST: i64 = 999_999_999;

pub(crate) struct ClassicBagLayout {
    pub bank_slots: i32,
    pub bank_bag_slots: i32,
    /// `IsKeyRingEnabled`: container -2 exists either way.
    pub keyring_enabled: bool,
    /// Inventory slot of bank item `n` is `bank_inventory_base + n`.
    pub bank_inventory_base: i32,
    /// `GetFirstBagBankSlotIndex`: bank bag `k` is bank slot `index + k`.
    pub first_bag_slot_index: i32,
    /// Inventory slot of keyring slot `n` is `keyring_inventory_base + n`.
    pub keyring_inventory_base: i32,
    pub bank_bag_prices: &'static [i64],
}

// Inventory numbers INFERRED from the vendor `BANK_CONTAINER_INVENTORY_OFFSET`;
// prices from BankBagSlotPrices 1.15.9.71313.
const VANILLA: ClassicBagLayout = ClassicBagLayout {
    bank_slots: 24,
    bank_bag_slots: 6,
    keyring_enabled: true,
    bank_inventory_base: 39,
    first_bag_slot_index: 28,
    keyring_inventory_base: 86,
    bank_bag_prices: &[1_000, 10_000, 100_000, 250_000, 500_000, 1_000_000],
};

// Inventory numbers INFERRED from the 3.3.5 FrameXML; prices from
// BankBagSlotPrices 3.4.3.54261.
const WRATH: ClassicBagLayout = ClassicBagLayout {
    bank_slots: 28,
    bank_bag_slots: 7,
    keyring_enabled: true,
    bank_inventory_base: 39,
    first_bag_slot_index: 28,
    keyring_inventory_base: 86,
    bank_bag_prices: &[1_000, 10_000, 100_000, 250_000, 250_000, 250_000, 250_000],
};

// Inventory numbers VERIFIED for 5.5.4; prices from BankBagSlotPrices 5.5.4.71317.
const MISTS: ClassicBagLayout = ClassicBagLayout {
    keyring_enabled: false,
    bank_inventory_base: 59,
    keyring_inventory_base: 106,
    ..WRATH
};

/// The layout of the active client; the modern clients have none.
pub(crate) fn layout() -> Option<&'static ClassicBagLayout> {
    match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => Some(&VANILLA),
        ClientProfile::Wrath => Some(&WRATH),
        ClientProfile::Mists => Some(&MISTS),
        _ => None,
    }
}

impl ClassicBagLayout {
    /// Container and slot behind a bank item or keyring inventory slot.
    pub(crate) fn mirrored_location(&self, inventory_slot: i32) -> Option<(i32, i32)> {
        [
            (BANK_CONTAINER, self.bank_inventory_base, self.bank_slots),
            (
                KEYRING_CONTAINER,
                self.keyring_inventory_base,
                KEYRING_SLOTS,
            ),
        ]
        .into_iter()
        .map(|(bag, base, slots)| (bag, inventory_slot - base, slots))
        .find(|&(_, slot, slots)| (1..=slots).contains(&slot))
        .map(|(bag, slot, _)| (bag, slot))
    }

    pub(crate) fn bank_bag_inventory_slot(&self, index: i32) -> i32 {
        self.bank_inventory_base + self.first_bag_slot_index + index
    }

    /// Bank bag index, from 1, of a bank bag container.
    pub(crate) fn bank_bag_index(&self, bag: i32) -> Option<i32> {
        let index = bag - FIRST_BANK_BAG + 1;
        (1..=self.bank_bag_slots).contains(&index).then_some(index)
    }

    pub(crate) fn slot_cost(&self, purchased: i32) -> i64 {
        usize::try_from(purchased)
            .ok()
            .and_then(|index| self.bank_bag_prices.get(index))
            .copied()
            .unwrap_or(NO_FURTHER_SLOT_COST)
    }
}
