// C_ClubFinder.GetPlayerSettingsFocusFlagsSelectedCount: ClubFinderDocumentation.lua:157.
// C_DelvesUI.GetDelvesFactionForSeason: DelvesUIDocumentation.lua:165.
// C_LFGInfo.CanPlayerUsePVP: LFGInfoDocumentation.lua:56.
use super::numbers;
use super::project;
use super::{borrow_state, create_string};
use super::{borrow_state_mut, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ContentAvailability {
    club_finder_shown: bool,
    reservoir_accessible: bool,
    anima_deposit_allowed: bool,
    sanctum_type: Option<u32>,
    invasions_in_player_area: bool,
    immersive_interaction_active: bool,
    raid_lock_extension_enabled: bool,
    #[cfg(modern_retail_api)]
    raid_lock_extension_supported: bool,
    available_campaign_ids: Vec<u32>,
    default_order_skill_line_id: Option<u32>,
    delve_season_affix_spell_ids: Vec<u32>,
    delve_season_faction_id: u32,
    club_finder_focus_flags: std::collections::BTreeSet<u32>,
    pvp_allowed: bool,
    pvp_failure_reason: String,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .content_availability = observation;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_clubfinder(state)?;
    register_covenantsanctumui(state)?;
    register_invasioninfo(state)?;
    register_immersiveinteraction(state)?;
    register_raidlocks(state)?;
    register_campaigninfo(state)?;
    register_craftingorders(state)?;
    register_delvesui(state)?;
    register_methods(state, "C_LFGInfo", &[("CanPlayerUsePVP", can_use_pvp)])?;
    super::covenant_renown::register(state)
}

fn register_clubfinder(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ClubFinder",
        &[
            // ClubFinderDocumentation.lua:620
            ("ShouldShowClubFinder", club_finder_shown),
            ("GetPlayerSettingsFocusFlagsSelectedCount", focus_count),
        ],
    )
}

fn register_covenantsanctumui(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_methods(
            state,
            "C_CovenantSanctumUI",
            &[("DepositAnima", request_anima_deposit)],
        )?;
    }
    register_methods(
        state,
        "C_CovenantSanctumUI",
        &[
            // CovenantSanctumDocumentation.lua:11
            ("CanAccessReservoir", reservoir_accessible),
            // Retail CovenantSanctumDocumentation.lua:20.
            ("CanDepositAnima", anima_deposit_allowed),
            // CovenantSanctumDocumentation.lua:33
            ("EndInteraction", end_sanctum_interaction),
            // CovenantSanctumDocumentation.lua:105
            ("GetSanctumType", sanctum_type),
        ],
    )
}

fn register_invasioninfo(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_InvasionInfo",
        &[
            // InvasionInfoDocumentation.lua:11
            ("AreInvasionsAvailable", invasions_in_player_area),
        ],
    )
}

fn register_immersiveinteraction(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ImmersiveInteraction",
        &[
            // ImmersiveInteractionManagerDocumentation.lua:11
            ("HasImmersiveInteraction", immersive_interaction_active),
        ],
    )
}

fn register_raidlocks(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_RaidLocks",
        &[(
            "IsRaidLockExtendFeatureEnabled",
            raid_lock_extension_enabled,
        )],
    )?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_methods(
            state,
            "C_RaidLocks",
            &[(
                "IsRaidLockExtendFeatureSupported",
                raid_lock_extension_supported,
            )],
        )?;
    }
    Ok(())
}

fn register_campaigninfo(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CampaignInfo",
        &[
            // WarCampaignDocumentation.lua:11
            ("GetAvailableCampaigns", available_campaign_ids),
        ],
    )
}

fn register_craftingorders(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CraftingOrders",
        &[
            // CraftingOrderUIDocumentation.lua:163
            ("GetDefaultOrdersSkillLine", default_order_skill_line_id),
        ],
    )
}

fn register_delvesui(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_DelvesUI",
        &[
            // DelvesUIDocumentation.lua:156
            (
                "GetDelvesAffixSpellsForSeason",
                delve_season_affix_spell_ids,
            ),
            ("GetDelvesFactionForSeason", delve_season_faction_id),
        ],
    )
}

fn club_finder_shown(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.club_finder_shown)
    })
}

fn reservoir_accessible(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.reservoir_accessible)
    })
}

fn anima_deposit_allowed(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.anima_deposit_allowed)
    })
}

// VERIFIED R88h195 (Retail 70688): action 336767 is requested, not settled.
// Retail and Forever CovenantSanctumDocumentation.lua:29 declares the call.
const DEPOSIT_ANIMA_ACTION: u32 = 336767;

fn request_anima_deposit(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::protected_globals::protected_call_refused;
    if protected_call_refused(state, "C_CovenantSanctumUI.DepositAnima", false)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if sim
        .scenario_observations
        .content_availability
        .anima_deposit_allowed
    {
        sim.anima_deposit_actions.push(DEPOSIT_ANIMA_ACTION);
    }
    Ok(0)
}

// INFERRED: the interaction-specific subtype is no longer available after closure.
fn end_sanctum_interaction(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .content_availability
        .sanctum_type = None;
    Ok(0)
}

fn sanctum_type(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        o.content_availability
            .sanctum_type
            .map_or(Val::Nil, |v| Val::Num(f64::from(v)))
    })
}

fn invasions_in_player_area(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.invasions_in_player_area)
    })
}

fn immersive_interaction_active(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.immersive_interaction_active)
    })
}

fn raid_lock_extension_enabled(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.raid_lock_extension_enabled)
    })
}

fn raid_lock_extension_supported(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.content_availability.raid_lock_extension_supported)
    })
}

fn available_campaign_ids(state: &mut LuaState) -> LuaResult<u32> {
    let values = borrow_state(state)?
        .scenario_observations
        .content_availability
        .available_campaign_ids
        .clone();
    numbers(state, values)
}

fn default_order_skill_line_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        o.content_availability
            .default_order_skill_line_id
            .map_or(Val::Nil, |v| Val::Num(f64::from(v)))
    })
}

fn delve_season_affix_spell_ids(state: &mut LuaState) -> LuaResult<u32> {
    let values = borrow_state(state)?
        .scenario_observations
        .content_availability
        .delve_season_affix_spell_ids
        .clone();
    numbers(state, values)
}

fn focus_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.content_availability.club_finder_focus_flags.len() as f64)
    })
}

fn delve_season_faction_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(o.content_availability.delve_season_faction_id))
    })
}

fn can_use_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let (allowed, reason) = {
        let sim = borrow_state(state)?;
        let availability = &sim.scenario_observations.content_availability;
        (
            availability.pvp_allowed,
            availability.pvp_failure_reason.clone(),
        )
    };
    state.push(Val::Bool(allowed));
    let reason = create_string(state, &reason);
    state.push(reason);
    Ok(2)
}
