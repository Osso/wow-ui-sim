//! Simulator-only admin helpers for starting and ending player interactions.
//!
//! These belong under `A_Admin` because they drive test/simulator state. They
//! must not leak as WoW globals.

use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::NpcIdentity;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn open_mailbox(state: &mut LuaState) -> LuaResult<u32> {
    let interaction_type = player_interaction_type("MailInfo");
    borrow_state_mut(state)?.open_interaction(interaction_type);
    let is_wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    if is_wrath || crate::c_api::c_player_interaction_manager::HAS_CLASSIC_MAIL_EVENTS {
        fire_named_event_state(state, "MAIL_SHOW", &[]);
    }
    if !is_wrath {
        fire_named_event_state(
            state,
            "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
            &[Val::Num(interaction_type as f64)],
        );
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn open_guild_rename(state: &mut LuaState) -> LuaResult<u32> {
    show_player_interaction(state, "GuildRename")
}

/// The guild-bank NPC interaction registered by the original
/// `Blizzard_GuildBankUI_Bootstrap.lua:22-31` (`GuildBanker`). The Wrath and
/// Mists `UIParent.lua` open the frame from `GUILDBANKFRAME_OPENED` instead.
pub(super) fn open_guild_bank(state: &mut LuaState) -> LuaResult<u32> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    borrow_state_mut(state)?.guild_bank_frame_open = true;
    if !matches!(ACTIVE, ClientProfile::Wrath | ClientProfile::Mists) {
        return show_player_interaction(state, "GuildBanker");
    }
    let banker = player_interaction_type("GuildBanker");
    borrow_state_mut(state)?.open_interaction(banker);
    fire_named_event_state(state, "GUILDBANKFRAME_OPENED", &[]);
    Ok(0)
}

/// The arena registrar of Wrath (`ArenaRegistrarFrame.lua:10-22`).
pub(super) fn open_petition_vendor(state: &mut LuaState) -> LuaResult<u32> {
    let vendor = player_interaction_type("PetitionVendor");
    borrow_state_mut(state)?.open_interaction(vendor);
    fire_named_event_state(state, "PETITION_VENDOR_SHOW", &[]);
    // INFERRED: the list of charters follows, and the window reads the filled ones at this event.
    fire_named_event_state(state, "PETITION_VENDOR_UPDATE", &[]);
    Ok(0)
}

/// `PlayerInteractionFrameManager.lua:188-193` loads and shows the Mists
/// `Blizzard_ItemUpgradeUI`. The Mists `UIParent.lua` still has a branch for
/// `ITEM_UPGRADE_MASTER_OPENED`, but does not register that event.
pub(super) fn open_item_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    show_player_interaction(state, "ItemUpgrade")
}

/// The map-table interaction registered by the original
/// `Blizzard_UIPanels_Game/Mainline/WorldMapFrame.lua:1-7` (`WorldMap`).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn open_world_map_interaction(state: &mut LuaState) -> LuaResult<u32> {
    show_player_interaction(state, "WorldMap")
}

/// The contribution-collector NPC interaction registered by the original
/// `Blizzard_Contribution/Blizzard_Contribution_Bootstrap.lua:7-14`.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn open_contribution_collector(state: &mut LuaState) -> LuaResult<u32> {
    show_player_interaction(state, "ContributionCollector")
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn open_chromie_time(state: &mut LuaState) -> LuaResult<u32> {
    show_player_interaction(state, "ChromieTime")
}

/// `A_Admin.SetInteractionNPC(type, name, creatureID)`: the NPC that the interactions of
/// an `Enum.PlayerInteractionType` have from now on, as the units `npc` and `questnpc`.
/// Gossip has the NPC of the quest giver.
pub(super) fn set_interaction_npc(state: &mut LuaState) -> LuaResult<u32> {
    let interaction = i32::from_stack(state, 1)?;
    let npc = NpcIdentity {
        name: String::from_stack(state, 2)?,
        creature_id: Option::<u32>::from_stack(state, 3)?.unwrap_or(0),
    };
    borrow_state_mut(state)?
        .interaction_npcs
        .insert(interaction, npc);
    Ok(0)
}

fn show_player_interaction(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    let interaction_type = player_interaction_type(name);
    borrow_state_mut(state)?.open_interaction(interaction_type);
    fire_named_event_state(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
        &[Val::Num(interaction_type as f64)],
    );
    Ok(0)
}

pub(super) fn close_mailbox(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::c_player_interaction_manager::{MAIL_INTERACTION, clear_interaction_type};
    clear_interaction_type(state, MAIL_INTERACTION)?;
    Ok(0)
}

pub(super) fn player_interaction_type(name: &str) -> i32 {
    PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|entry| *entry == name)
        .expect("PlayerInteractionType enum entry must exist") as i32
}

#[cfg(test)]
mod tests {
    #[test]
    fn mail_info_interaction_type_matches_retail_ordinal() {
        use crate::c_api::c_player_interaction_manager::MAIL_INTERACTION;
        assert_eq!(super::player_interaction_type("MailInfo"), MAIL_INTERACTION);
    }
}
