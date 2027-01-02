pub use sim_base::lua_api::game_data::AuraFilterFacts;
pub use sim_base::lua_api::game_data::AuraIcon;
pub use sim_base::lua_api::game_data::AuraInfo;
pub use sim_base::lua_api::game_data::CLASS_LABELS;
pub use sim_base::lua_api::game_data::CastItem;
pub use sim_base::lua_api::game_data::CastRequest;
pub use sim_base::lua_api::game_data::CastTargetSnapshot;
pub use sim_base::lua_api::game_data::CastingState;
pub use sim_base::lua_api::game_data::QueuedCast;
pub use sim_base::lua_api::game_data::RACE_DATA;
pub use sim_base::lua_api::game_data::SpellCooldownState;
pub use sim_base::lua_api::game_data::SpellEffectResult;
pub use sim_base::lua_api::game_data::SpellTargetType;
pub use sim_base::lua_api::game_data::WithoutRecipient;
pub use sim_base::lua_api::game_data::apply_spell_to_state;
pub use sim_base::lua_api::game_data::class_info_by_index;
pub use sim_base::lua_api::game_data::class_roles;
#[cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    test
))]
pub(crate) use sim_base::lua_api::game_data::player_aura;
pub use sim_base::lua_api::game_data::race_id;
pub(crate) use sim_base::lua_api::game_data::spell_accepts;
#[cfg(feature = "action-spell-range")]
pub(crate) use sim_base::lua_api::game_data::spell_can_have;
pub(crate) use sim_base::lua_api::game_data::spell_names_unit;
pub(crate) use sim_base::lua_api::game_data::spell_needs_friend;
pub(crate) use sim_base::lua_api::game_data::spell_takes_place;
pub use sim_base::lua_api::game_data::spell_target_type;
pub mod empower;
#[cfg(feature = "player-cast-durations")]
pub use empower::EmpowerTiming;
