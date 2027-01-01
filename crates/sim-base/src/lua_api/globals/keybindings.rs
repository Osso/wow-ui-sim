//! Keybinding global registrations.
//! Backs WoW's binding API against `SimState.keybindings` plus a static command registry.

#[path = "keybindings_declarations.rs"]
pub mod declarations;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::sim_substates::Keybindings;

/// The body of an action that no binding file of the client declares.
pub fn builtin_body(action: &str) -> Option<&'static str> {
    Some(match action {
        // Forever loads Blizzard_AchievementUI and `/ach` opens it, but Bindings_Camelot.xml
        // does not declare the action. Kept until the owner decides.
        "TOGGLEACHIEVEMENT" if ACTIVE == ClientProfile::WowForever => "ToggleAchievementFrame()",
        // Simulator actions, in no client file.
        "TOGGLESIMCOMMANDS" => "if SimCommands then SimCommands:Toggle() end",
        "QUIT" => "Quit()",
        _ => return None,
    })
}

/// A simulator default key→action assignment, separate from user bindings.
struct DefaultKey {
    key: &'static str,
    action: &'static str,
}

/// Default keys of the simulator. `Keybindings::bindings` derives which of them are bound.
const DEFAULT_KEYS: &[DefaultKey] = &[
    DefaultKey {
        key: "ENTER",
        action: "OPENCHAT",
    },
    DefaultKey {
        key: "ESCAPE",
        action: "TOGGLEGAMEMENU",
    },
    DefaultKey {
        key: "BACKSPACE",
        action: "TOGGLEBACKPACK",
    },
    DefaultKey {
        key: "F8",
        action: "TOGGLEBAG1",
    },
    DefaultKey {
        key: "F9",
        action: "TOGGLEBAG2",
    },
    DefaultKey {
        key: "F10",
        action: "TOGGLEBAG3",
    },
    DefaultKey {
        key: "F11",
        action: "TOGGLEBAG4",
    },
    DefaultKey {
        key: "B",
        action: "OPENALLBAGS",
    },
    DefaultKey {
        key: "C",
        action: "TOGGLECHARACTER0",
    },
    DefaultKey {
        key: "U",
        action: "TOGGLECHARACTER2",
    },
    DefaultKey {
        key: "S",
        action: "TOGGLESPELLBOOK",
    },
    DefaultKey {
        key: "N",
        action: "TOGGLETALENTS",
    },
    DefaultKey {
        key: "A",
        action: "TOGGLEACHIEVEMENT",
    },
    DefaultKey {
        key: "L",
        action: if cfg!(feature = "client-wrath") {
            "TOGGLELFGPARENT"
        } else {
            "TOGGLEGROUPFINDER"
        },
    },
    DefaultKey {
        key: "O",
        action: "TOGGLESOCIAL",
    },
    DefaultKey {
        key: "J",
        action: "TOGGLEGUILDTAB",
    },
    DefaultKey {
        key: "M",
        action: "TOGGLEWORLDMAP",
    },
    DefaultKey {
        key: "F1",
        action: "TARGETSELF",
    },
    DefaultKey {
        key: "F2",
        action: "TARGETPARTYMEMBER1",
    },
    DefaultKey {
        key: "F3",
        action: "TARGETPARTYMEMBER2",
    },
    DefaultKey {
        key: "F4",
        action: "TARGETPARTYMEMBER3",
    },
    DefaultKey {
        key: "F5",
        action: "TARGETPARTYMEMBER4",
    },
    DefaultKey {
        key: "F6",
        action: "TARGETNEARESTENEMY",
    },
    DefaultKey {
        key: "TAB",
        action: "TARGETNEARESTENEMY",
    },
    DefaultKey {
        key: "1",
        action: "ACTIONBUTTON1",
    },
    DefaultKey {
        key: "2",
        action: "ACTIONBUTTON2",
    },
    DefaultKey {
        key: "3",
        action: "ACTIONBUTTON3",
    },
    DefaultKey {
        key: "4",
        action: "ACTIONBUTTON4",
    },
    DefaultKey {
        key: "5",
        action: "ACTIONBUTTON5",
    },
    DefaultKey {
        key: "6",
        action: "ACTIONBUTTON6",
    },
    DefaultKey {
        key: "7",
        action: "ACTIONBUTTON7",
    },
    DefaultKey {
        key: "8",
        action: "ACTIONBUTTON8",
    },
    DefaultKey {
        key: "9",
        action: "ACTIONBUTTON9",
    },
    DefaultKey {
        key: "0",
        action: "ACTIONBUTTON10",
    },
    DefaultKey {
        key: "-",
        action: "ACTIONBUTTON11",
    },
    DefaultKey {
        key: "=",
        action: "ACTIONBUTTON12",
    },
    DefaultKey {
        key: "PRINTSCREEN",
        action: "SCREENSHOT",
    },
    DefaultKey {
        key: "CTRL-P",
        action: "TOGGLESIMCOMMANDS",
    },
    DefaultKey {
        key: "CTRL-Q",
        action: "QUIT",
    },
];

pub fn init_keybindings(state: &mut crate::lua_api::SimState) {
    reset_working_bindings(&mut state.keybindings);
    state.keybindings.commit_working();
    state.keybindings.overrides.clear();
    state.keybindings.mouselook_overrides.clear();
    state.keybindings.pending_releases.clear();
}

pub fn reset_working_bindings(bindings: &mut Keybindings) {
    bindings.table = Default::default();
}
