//! Generated 70707 Camelot DB2 trait catalog. See camelot-traits-provenance.json.

use phf::{Map, phf_map};
pub use sim_base::c_api::forever_talents::catalog::TRAIT_COND_DB;
pub use sim_base::c_api::forever_talents::catalog::TRAIT_DEFINITION_DB;
pub use sim_base::c_api::forever_talents::catalog::TRAIT_ENTRY_DB;
pub use sim_base::c_api::forever_talents::catalog::TRAIT_NODE_DB;
pub use sim_base::c_api::forever_talents::catalog::TRAIT_TREE_DB;
pub use sim_data::traits::TraitCondInfo;
pub use sim_data::traits::TraitCurrencyInfo;
pub use sim_data::traits::TraitDefInfo;
pub use sim_data::traits::TraitEdgeInfo;
pub use sim_data::traits::TraitNodeInfo;
pub use sim_data::traits::TraitSubTreeInfo;
pub use sim_data::traits::TraitTreeInfo;

pub static TRAIT_CURRENCY_DB: Map<u32, TraitCurrencyInfo> = phf_map! {
    3820u32 => TraitCurrencyInfo { id: 3820, currency_type: 2, flags: 4 },
    4225u32 => TraitCurrencyInfo { id: 4225, currency_type: 2, flags: 0 },
};

pub static TRAIT_SUBTREE_DB: Map<u32, TraitSubTreeInfo> = phf_map! {};
