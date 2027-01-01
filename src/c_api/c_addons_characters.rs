//! The add-on states of the characters. `AddonInfo::enabled` is the state of the own character, the
//! only one that decides what this session loads.

use crate::c_api::c_login::character_roster::slots_for_sim;
use crate::lua_api::SimState;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::{Val, vm::state::LuaState};
use std::collections::HashSet;

const BUILT_IN: &str = "__BuiltIn";

/// The add-ons that other characters disabled. INFERRED: an add-on without a choice is enabled.
#[derive(Debug, Default)]
pub(crate) struct OtherCharacterAddons {
    disabled: DisabledAddons,
    saved: DisabledAddons,
}

/// Pairs of a character and an add-on folder.
type DisabledAddons = HashSet<(String, String)>;

impl OtherCharacterAddons {
    pub(super) fn save(&mut self) {
        self.saved = self.disabled.clone();
    }

    pub(super) fn reset(&mut self) {
        self.disabled = self.saved.clone();
    }
}

/// The character argument of the enable functions.
pub(super) enum Characters {
    All,
    Own,
    Other(String),
}

impl Characters {
    /// A GUID or a name. nil is all characters, and so is the empty text of `/enableaddons`.
    pub(super) fn from_argument(state: &LuaState, sim: &SimState, index: i32) -> Self {
        let value = stack_val(state, index);
        let text = match value {
            Val::Str(_) => val_to_string(state, value).unwrap_or_default(),
            _ => String::new(),
        };
        if text.is_empty() {
            Self::All
        } else if text == sim.player.guid || text == sim.player.name {
            Self::Own
        } else {
            let listed = other_characters(sim).find(|(guid, name)| text == *guid || text == *name);
            Self::Other(listed.map_or(text, |(guid, _)| guid))
        }
    }
}

/// GUID and name of the other characters of the account.
fn other_characters(sim: &SimState) -> impl Iterator<Item = (String, String)> + '_ {
    slots_for_sim(sim)
        .into_iter()
        .filter_map(|slot| slot.record)
        .map(|record| {
            (
                record.account.wow_account_guid,
                record.account.character_name,
            )
        })
        .filter(|(guid, _)| *guid != sim.player.guid)
}

/// `Enum.AddOnEnableState`: 0 none, 1 some or 2 all of the characters.
pub(super) fn enable_state(sim: &SimState, addon: usize, characters: &Characters) -> u8 {
    let Some(addon) = sim.addons.get(addon) else {
        return 0;
    };
    let enabled_for = |guid: &str| {
        let key = (guid.to_owned(), addon.folder_name.clone());
        !sim.other_character_addons.disabled.contains(&key)
    };
    let (mut some, mut all) = (false, true);
    let mut count = |enabled: bool| {
        some |= enabled;
        all &= enabled;
    };
    match characters {
        Characters::Own => count(addon.enabled),
        Characters::Other(guid) => count(enabled_for(guid)),
        Characters::All => {
            count(addon.enabled);
            other_characters(sim).for_each(|(guid, _)| count(enabled_for(&guid)));
        }
    }
    u8::from(some) + u8::from(some && all)
}

pub(super) fn set_enabled(
    sim: &mut SimState,
    addons: impl IntoIterator<Item = usize>,
    characters: &Characters,
    enabled: bool,
) {
    let others: Vec<String> = match characters {
        Characters::Own => Vec::new(),
        Characters::Other(guid) => vec![guid.clone()],
        Characters::All => other_characters(sim).map(|(guid, _)| guid).collect(),
    };
    for index in addons {
        let Some(addon) = sim.addons.get_mut(index) else {
            continue;
        };
        if !enabled && addon.folder_name == BUILT_IN {
            continue;
        }
        if !matches!(characters, Characters::Other(_)) {
            addon.enabled = enabled;
        }
        let disabled = &mut sim.other_character_addons.disabled;
        for guid in &others {
            let key = (guid.clone(), addon.folder_name.clone());
            if enabled {
                disabled.remove(&key);
            } else {
                disabled.insert(key);
            }
        }
    }
}
