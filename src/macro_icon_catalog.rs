//! The icons of the macro window: icon file IDs from the tables of each client
//! (`tools/gen_macro_icons.py`). The two source tables are VERIFIED on Retail, Mists and
//! Forever (clean room answer 160), INFERRED on PTR, Era and Anniversary. See `docs/specs/macro-getters.md`.

pub(crate) struct Catalog {
    pub(crate) spells: &'static [i32],
    pub(crate) items: &'static [i32],
}

#[cfg(feature = "client-retail")]
pub(crate) static ICONS: Catalog = include!("../data/macro_icons/retail.rs");
#[cfg(feature = "client-ptr")]
pub(crate) static ICONS: Catalog = include!("../data/macro_icons/ptr.rs");
#[cfg(feature = "client-wowforever")]
pub(crate) static ICONS: Catalog = include!("../data/macro_icons/wowforever.rs");
#[cfg(feature = "client-mists")]
pub(crate) static ICONS: Catalog = include!("../data/macro_icons/mists.rs");
/// Anniversary is the 1.15.9 client.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) static ICONS: Catalog = include!("../data/macro_icons/era.rs");
/// The source of the 3.3.5a list is UNKNOWN.
#[cfg(feature = "client-wrath")]
pub(crate) static ICONS: Catalog = Catalog {
    spells: &[],
    items: &[],
};
