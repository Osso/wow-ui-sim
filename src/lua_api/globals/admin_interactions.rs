//! Simulator-only admin helpers for starting and ending player interactions.
//!
//! These belong under `A_Admin` because they drive test/simulator state. They
//! must not leak as WoW globals.

use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn open_mailbox(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        super::mail_verbs::publish_canceled_mail_returns(state)?;
    }
    let interaction_type = player_interaction_type("MailInfo");
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(interaction_type);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        fire_named_event_state(state, "MAIL_SHOW", &[]);
    } else {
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
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(banker);
    fire_named_event_state(state, "GUILDBANKFRAME_OPENED", &[]);
    Ok(0)
}

/// The Mists `UIParent.lua` loads and shows `Blizzard_ItemUpgradeUI` from
/// `ITEM_UPGRADE_MASTER_OPENED`.
pub(super) fn open_item_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let upgrader = player_interaction_type("ItemUpgrade");
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(upgrader);
    fire_named_event_state(state, "ITEM_UPGRADE_MASTER_OPENED", &[]);
    Ok(0)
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

fn show_player_interaction(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    let interaction_type = player_interaction_type(name);
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(interaction_type);
    fire_named_event_state(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
        &[Val::Num(interaction_type as f64)],
    );
    Ok(0)
}

pub(super) fn close_mailbox(state: &mut LuaState) -> LuaResult<u32> {
    let interaction_type = player_interaction_type("MailInfo");
    let was_active = borrow_state_mut(state)?
        .active_player_interactions
        .remove(&interaction_type);
    if was_active {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            fire_named_event_state(state, "MAIL_CLOSED", &[]);
        } else {
            fire_named_event_state(
                state,
                "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
                &[Val::Num(interaction_type as f64)],
            );
        }
    }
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
        assert_eq!(super::player_interaction_type("MailInfo"), 17);
    }
}
