pub use sim_base::lua_api::state::support_types::ActionHighlightKind;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::lua_api::state::support_types::CombatAudioUnitToken;
pub use sim_base::lua_api::state::support_types::LossOfControlInfo;
pub use sim_base::lua_api::state::support_types::PetActionSlot;
#[cfg(modern_retail_api)]
pub use sim_base::lua_api::state::support_types::PossessActionSlot;
pub use sim_base::lua_api::state::support_types::SpellFlyoutInfo;
pub use sim_base::lua_api::state::support_types::SpellFlyoutSlot;
pub use sim_base::lua_api::state::support_types::WrathGlyphSocket;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use sim_base::lua_api::state::support_types::WrathTalentPrerequisite;
#[cfg(any(
    any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ),
    any(feature = "client-era", feature = "client-anniversary")
))]
pub use sim_base::lua_api::state::support_types::WrathTalentRow;
/// First slot of the pet action array and of the normal pet bar.
pub const FIRST_PET_ACTION_SLOT: i32 = 1;
