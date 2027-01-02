//! Garrison work orders (Retail and PTR).
//!
//! `tools/gen_garrison_shipments.py` writes the rows and lists their columns.

use crate::garrison_rows::{Columns, Row, garrison_rows, insert_row, read_rows};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| Catalogue::parse(include_str!("../data/blizzard/garrison_shipments.tsv")));

#[derive(Default)]
pub struct Catalogue {
    pub containers: BTreeMap<u32, Container>,
    pub orders: BTreeMap<u32, Order>,
    pub reagents: Vec<Reagent>,
    pub currencies: Vec<CurrencyCost>,
}

garrison_rows! {
    pub struct Container {
        pub description: String,
        pub pending_text: String,
        pub texture_kit: String,
        pub garrison_type: u32,
        pub building_type: u32,
        pub base_capacity: u32,
        pub medium_threshold: u32,
        pub large_threshold: u32,
        pub faction: i32,
        pub other_faction_id: u32,
    }

    pub struct Order {
        pub container_id: u32,
        pub shown_item_id: u32,
        pub treasure_id: u32,
        pub spell_id: u32,
        pub complete_spell_id: u32,
        pub seconds: u32,
        pub max_orders: u32,
        pub follower_id: u32,
        pub flags: u32,
    }

    /// An item that the spell of an order takes.
    pub struct Reagent {
        pub spell_id: u32,
        pub item_id: u32,
        pub count: u32,
    }

    /// A currency that the spell of an order takes.
    pub struct CurrencyCost {
        pub spell_id: u32,
        pub currency_id: u32,
        pub count: u32,
    }
}

impl Catalogue {
    fn parse(rows: &str) -> Self {
        let mut catalogue = Self::default();
        read_rows(rows, |tag, row| catalogue.add(tag, row));
        catalogue
    }

    fn add(&mut self, tag: &str, row: Columns) {
        match tag {
            "C" => insert_row(&mut self.containers, row),
            "O" => insert_row(&mut self.orders, row),
            "R" => self.reagents.push(Reagent::read(row)),
            "U" => self.currencies.push(CurrencyCost::read(row)),
            _ => panic!("unknown garrison row {tag:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_has_a_container_and_the_reagents_of_its_spell() {
        let order = &CATALOGUE.orders[&1];
        assert!(CATALOGUE.containers.contains_key(&order.container_id));
        let reagents = CATALOGUE.reagents.iter();
        let items: Vec<_> = reagents
            .filter(|reagent| reagent.spell_id == order.spell_id)
            .map(|reagent| (reagent.item_id, reagent.count))
            .collect();
        assert_eq!(items, [(85_583, 1)]);
    }
}
