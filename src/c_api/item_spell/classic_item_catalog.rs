//! Item class and subclass rows of the classic clients, projected from their
//! ItemClass/ItemSubClass DB2 exports by `tools/gen_classic_item_catalog.py`.
//! See `docs/specs/classic-item-catalog.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use serde::Deserialize;
use std::sync::LazyLock;

const HIDDEN_SUBCLASS: u32 = 0x2;

#[derive(Deserialize)]
pub(crate) struct Catalog {
    classes: Vec<ItemClass>,
    /// Sorted by class and auction house order; ties keep the DB2 record order.
    subclasses: Vec<ItemSubclass>,
}

#[derive(Deserialize)]
struct ItemClass {
    class_id: i32,
    name: String,
}

#[derive(Deserialize)]
struct ItemSubclass {
    class_id: i32,
    subclass_id: i32,
    name: String,
    display_flags: u32,
}

static CATALOG: LazyLock<Option<Catalog>> = LazyLock::new(|| {
    let json = match ACTIVE {
        // Anniversary runs the vanilla content, like Era.
        ClientProfile::Era | ClientProfile::Anniversary => include_str!(concat!(
            env!("WOW_UI_SIM_SOURCE_ROOT"),
            "/data/classic-item-catalog-era.json"
        )),
        ClientProfile::Mists => include_str!(concat!(
            env!("WOW_UI_SIM_SOURCE_ROOT"),
            "/data/classic-item-catalog-mists.json"
        )),
        _ => return None,
    };
    Some(serde_json::from_str(json).expect("committed classic item catalog must decode"))
});

/// The catalog of the active client, if it is one of the classic clients above.
pub(crate) fn catalog() -> Option<&'static Catalog> {
    CATALOG.as_ref()
}

impl Catalog {
    pub(crate) fn class_name(&self, class_id: i32) -> Option<&str> {
        self.classes
            .iter()
            .find(|row| row.class_id == class_id)
            .map(|row| row.name.as_str())
    }

    pub(crate) fn subclass_name(&self, class_id: i32, subclass_id: i32) -> Option<&str> {
        self.subclasses
            .iter()
            .find(|row| row.class_id == class_id && row.subclass_id == subclass_id)
            .map(|row| row.name.as_str())
    }

    /// Subclass IDs that the auction house lists for a class, in list order.
    pub(crate) fn auction_subclasses(&self, class_id: i32) -> impl Iterator<Item = i32> + '_ {
        self.subclasses
            .iter()
            .filter(move |row| row.class_id == class_id)
            .filter(|row| row.display_flags & HIDDEN_SUBCLASS == 0)
            .map(|row| row.subclass_id)
    }
}
