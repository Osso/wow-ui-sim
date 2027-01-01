#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::sim_substates::ChatWindow;
#[cfg(any(
    any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ),
    feature = "client-wrath",
    not(modern_retail_api),
    vanilla_client_api
))]
pub use sim_base::lua_api::sim_substates::FactionEntry;
pub use sim_base::lua_api::sim_substates::GossipOption;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::sim_substates::GossipPoiInfo;
pub use sim_base::lua_api::sim_substates::GossipQuestRow;
pub use sim_base::lua_api::sim_substates::GossipState;
pub use sim_base::lua_api::sim_substates::TradeState;
pub mod quest_log;
pub use quest_log::QuestLogEntry;
pub use quest_log::QuestLogState;
pub use quest_log::QuestRewardCurrency;
pub use quest_log::QuestRewardItem;
pub use quest_log::QuestRewardSkill;
#[cfg(feature = "client-wrath")]
pub use quest_log::QuestRewardSpell;
pub use quest_log::QuestRewardValues;
#[cfg(feature = "client-wrath")]
pub(crate) use quest_log::WrathRow;
