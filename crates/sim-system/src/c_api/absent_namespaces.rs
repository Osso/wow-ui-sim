//! `C_*` namespaces that the older clients do not publish (`docs/specs/native-name-gate.md`).
//!
//! The simulator registers one API surface for all clients, and its own Rust code uses some of
//! these tables. An add-on asks `if C_TooltipInfo then` to find the modern path, so the global
//! names go away before the first stock file.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::security::secure_env_table;
use crate::lua_api::methods::{registry_table_or_create, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED for Mists (answer 492), INFERRED for Era, Anniversary and Wrath.
const TOOLTIP_INFO: &str = "C_TooltipInfo";

/// Not in the readable registrations of Mists, not in the name strings of Era (answer 505), not
/// in the wowless lists of Mists, Era and Anniversary, and no stock file needs one of them.
const LATER_NAMESPACES: &[&str] = &[
    "C_AdventureMap",
    "C_AlliedRaces",
    "C_AnimaDiversion",
    "C_ArdenwealdGardening",
    "C_CampaignInfo",
    "C_CinematicList",
    "C_ClassTalents",
    "C_ClickBindings",
    "C_ClientScene",
    "C_Console",
    "C_CovenantSanctumUI",
    "C_Covenants",
    "C_CraftingOrders",
    "C_Discord",
    "C_EventScheduler",
    "C_FogOfWar",
    "C_Guild",
    "C_HousingBlueprint",
    "C_ItemInteraction",
    "C_LevelLink",
    "C_LootJournal",
    "C_Navigation",
    "C_PerksActivities",
    "C_PerksProgram",
    "C_PingSecure",
    "C_PrototypeDialog",
    "C_QuestHub",
    "C_RaidFrames",
    "C_Roleset",
    "C_Social",
    "C_Soulbinds",
    "C_TrophyHall",
    "C_Tutorial",
    "C_WarbandScene",
    "C_WeeklyRewards",
    "C_WoWLabsMatchmaking",
    "C_WowEntitlements",
    "C_WowLabs",
    "C_WowLabsMatchmaking",
    "C_ZoneAbility",
];

/// Not in the readable registrations of Mists. The stock files read it only for an artifact event or an artifact
/// reward. Era and Anniversary keep it: there is no evidence of the same strength for them.
const ARTIFACT_UI: &str = "C_ArtifactUI";

fn absent_names() -> &'static [&'static str] {
    match ACTIVE {
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => LATER_NAMESPACES,
        _ => &[],
    }
}

/// Remove the names from `_G` and the secure environment, and mark them so that a read of one
/// gives nil without a log entry.
pub fn remove(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let marks = registry_table_or_create(state, "__wow_absent_namespaces");
    let secure = Val::Table(secure_env_table(state)?);
    let globals = Val::Table(state.global);
    let artifact = (ACTIVE == ClientProfile::Mists).then_some(&ARTIFACT_UI);
    for name in absent_names().iter().chain([&TOOLTIP_INFO]).chain(artifact) {
        table_set(state, globals, name, Val::Nil);
        table_set(state, secure, name, Val::Nil);
        table_set(state, marks, name, Val::Bool(true));
    }
    Ok(())
}
