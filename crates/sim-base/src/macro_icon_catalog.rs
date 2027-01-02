//! The icons of the macro window: icon file IDs from the tables of each client
//! (`tools/gen_macro_icons.py`). The two source tables are VERIFIED on Retail, Mists and
//! Forever (clean room answer 160), INFERRED on PTR, Era and Anniversary. See `docs/specs/macro-getters.md`.

pub(crate) struct Catalog {
    pub(crate) spells: &'static [i32],
    pub(crate) items: &'static [i32],
}

#[cfg(feature = "client-retail")]
pub(crate) static ICONS: Catalog = include!("../../../data/blizzard/macro_icons/retail.rs");
#[cfg(feature = "client-ptr")]
pub(crate) static ICONS: Catalog = include!("../../../data/blizzard/macro_icons/ptr.rs");
#[cfg(feature = "client-wowforever")]
pub(crate) static ICONS: Catalog = include!("../../../data/blizzard/macro_icons/wowforever.rs");
#[cfg(feature = "client-mists")]
pub(crate) static ICONS: Catalog = include!("../../../data/blizzard/macro_icons/mists.rs");
/// Anniversary is the 1.15.9 client.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) static ICONS: Catalog = include!("../../../data/blizzard/macro_icons/era.rs");
/// The source of the 3.3.5a list is UNKNOWN. [`item_icons`] gives the item icons.
#[cfg(feature = "client-wrath")]
pub(crate) static ICONS: Catalog = Catalog {
    spells: &[],
    items: &[],
};

/// The item icons of Wrath: the question mark, then each icon of the item table that has a
/// path, in path order. INFERRED: the client has another list. Built at the first use.
#[cfg(feature = "client-wrath")]
pub(crate) fn item_icons() -> &'static [i32] {
    use crate::lua_api::globals::real::texture_result::file_path;
    use std::collections::BTreeMap;
    use std::sync::OnceLock;

    const QUESTION_MARK: u32 = 134_400;
    static ITEM_ICONS: OnceLock<Vec<i32>> = OnceLock::new();
    ITEM_ICONS.get_or_init(|| {
        let table = sim_data_profile::item_table::client_table();
        let ids: std::collections::BTreeSet<u32> = table.icons().collect();
        let by_path: BTreeMap<String, u32> = ids
            .into_iter()
            .filter(|&id| id != QUESTION_MARK)
            .filter_map(|id| Some((file_path(id)?.to_lowercase(), id)))
            .collect();
        std::iter::once(QUESTION_MARK)
            .chain(by_path.into_values())
            .map(|id| id as i32)
            .collect()
    })
}
