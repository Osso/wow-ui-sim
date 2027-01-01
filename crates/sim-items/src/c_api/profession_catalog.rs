pub use sim_base::c_api::profession_catalog::Item;
#[cfg(any(
    any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ),
    any(feature = "client-era", feature = "client-anniversary")
))]
pub use sim_base::c_api::profession_catalog::Recipe;
use sim_base::c_api::profession_catalog::catalog;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use sim_base::c_api::profession_catalog::item;
pub use sim_base::c_api::profession_catalog::profession_name;
pub use sim_base::c_api::profession_catalog::recipes;
pub fn item_ids() -> impl Iterator<Item = u32> {
    catalog().items.keys().copied()
}
