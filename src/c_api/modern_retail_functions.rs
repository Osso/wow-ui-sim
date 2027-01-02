//! Single functions of Retail, PTR and Forever that no stock file calls.
//! See `docs/specs/documented-client-functions.md`.

use super::helpers::checked;
use super::helpers::register_methods;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_system::c_api::modern_retail_functions::GLOBALS;
use sim_system::c_api::modern_retail_functions::Methods;
use sim_system::c_api::modern_retail_functions::add_sdl_mapping;
use sim_system::c_api::modern_retail_functions::close_trait_system;
use sim_system::c_api::modern_retail_functions::encounter_journal_link;
use sim_system::c_api::modern_retail_functions::set_journal_key_level;
use sim_system::c_api::modern_retail_functions::set_journal_preview;

const NAMESPACES: &[(&str, Methods)] = &[
    // No guild run, covenant preview or PvP scaling data: no value (MayReturnNothing).
    ("C_ChallengeMode", &[("GetGuildLeaders", checked::<()>)]),
    (
        "C_CovenantPreview",
        &[("GetCovenantInfoForPlayerChoiceResponseID", checked::<f64>)],
    ),
    (
        "C_PvP",
        &[("GetGlobalPvpScalingInfoForSpecID", checked::<f64>)],
    ),
    // Messages to a service that the simulator does not have.
    ("C_Club", &[("SetCommunityID", checked::<String>)]),
    (
        "C_EncounterJournal",
        &[
            ("GetEncounterJournalLink", encounter_journal_link),
            ("SetPreviewMythicPlusLevel", set_journal_key_level),
            ("SetPreviewPvpTier", set_journal_preview),
        ],
    ),
    ("C_GamePad", &[("AddSDLMapping", add_sdl_mapping)]),
    (
        "C_Item",
        &[
            // No simulator action leaves a refundable item pending.
            ("EndRefund", checked::<f64>),
            (
                "GetItemUpgradeInfo",
                super::item_upgrade_preview::upgrade_info,
            ),
        ],
    ),
    (
        "C_Spell",
        &[(
            "GetAuraStatChanges",
            super::aura_stat_changes::aura_stat_changes,
        )],
    ),
    (
        "C_Traits",
        &[
            ("CloseTraitSystemInteraction", close_trait_system),
            ("TalentTestUnlearnSpells", checked::<()>),
        ],
    ),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (namespace, methods) in NAMESPACES {
        register_methods(state, namespace, methods)?;
    }
    for &(name, function) in GLOBALS {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}
