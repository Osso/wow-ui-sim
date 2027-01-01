use crate::lua_api::methods::borrow_state;
use crate::lua_api::sim_substates::ModifierKeys;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

// The rows that the stock bindings file of every client has. The selected file replaces the rows
// when the addon loads; Wrath reads its `FrameXML/Bindings.xml` for the key bindings only.
const SHARED_MODIFIED_CLICKS: &[(&str, &str)] = &[
    ("SELFCAST", "ALT"),
    ("FOCUSCAST", "NONE"),
    ("AUTOLOOTTOGGLE", "SHIFT"),
    ("MAILAUTOLOOTTOGGLE", "SHIFT"),
    ("STICKYCAMERA", "CTRL"),
    ("CHATLINK", "SHIFT-BUTTON1"),
    ("DRESSUP", "CTRL-BUTTON1"),
    ("SPLITSTACK", "SHIFT"),
    ("PICKUPACTION", "SHIFT"),
    ("COMPAREITEMS", "SHIFT"),
    ("OPENALLBAGS", "SHIFT"),
    ("QUESTWATCHTOGGLE", "SHIFT"),
    ("TOKENWATCHTOGGLE", "SHIFT"),
    ("SHOWITEMFLYOUT", "ALT"),
    ("SHOWMULTICASTFLYOUT", "ALT"),
];

/// The rows that only a part of the clients has.
fn client_modified_clicks() -> &'static [(&'static str, &'static str)] {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &[
            ("MOUSEOVERCAST", "NONE"),
            ("EXPANDITEM", "SHIFT-BUTTON2"),
            ("PICKUPITEM", "SHIFT"),
            ("RECIPEWATCHTOGGLE", "SHIFT"),
            ("HOUSINGINVERTINCLUDECHILDREN", "SHIFT"),
            ("HOUSINGEXTRAINCREMENT", "SHIFT"),
            ("TRANSFORMMANIPULATORSNAP", "SHIFT"),
        ],
        ClientProfile::WowForever => &[
            ("MOUSEOVERCAST", "NONE"),
            ("EXPANDITEM", "SHIFT-BUTTON2"),
            ("PICKUPITEM", "SHIFT"),
            ("RECIPEWATCHTOGGLE", "SHIFT"),
        ],
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => {
            &[("EXPANDITEM", "SHIFT-BUTTON2"), ("PICKUPITEM", "SHIFT")]
        }
        ClientProfile::Wrath => &[("SOCKETITEM", "SHIFT-BUTTON2")],
    }
}

pub(crate) fn stock_modified_clicks() -> std::collections::HashMap<String, String> {
    let has_expand = crate::client_profile::ACTIVE.has_expandable_tooltips();
    let expand = has_expand.then_some(&("EXPANDTOOLTIP", "SHIFT"));
    SHARED_MODIFIED_CLICKS
        .iter()
        .chain(client_modified_clicks())
        .chain(expand)
        .map(|(action, binding)| (action.to_string(), binding.to_string()))
        .collect()
}

/// The key of the modified click `SELFCAST` is held.
#[cfg(feature = "action-spell-range")]
pub fn is_self_cast_key_down(state: &mut LuaState) -> LuaResult<bool> {
    let keys = borrow_state(state)?.modifier_keys;
    matches_modified_click(state, "SELFCAST", keys)
}

/// Whether the modifier with this name in a binding is down. None: not a modifier.
fn modifier_state(keys: ModifierKeys, name: &str) -> Option<bool> {
    match name {
        "SHIFT" => Some(keys.shift),
        "CTRL" => Some(keys.control),
        "ALT" => Some(keys.alt),
        _ => None,
    }
}

/// Whether a modifier of a binding such as `CTRL-SHIFT` is down.
pub fn holds_a_modifier(keys: ModifierKeys, binding: &str) -> bool {
    binding
        .split('-')
        .any(|part| modifier_state(keys, part) == Some(true))
}

pub fn matches_modified_click(
    state: &mut LuaState,
    action: &str,
    keys: ModifierKeys,
) -> LuaResult<bool> {
    let modifier_down = |part: &str| modifier_state(keys, part);
    if action.split('-').all(|part| modifier_down(part).is_some()) {
        return Ok(action
            .split('-')
            .all(|part| modifier_down(part) == Some(true)));
    }
    let button = borrow_state(state)?
        .mouse_buttons
        .script_button
        .filter(|_| uses_click_button_in_bindings());
    let binding = borrow_state(state)?.modified_clicks.get(action).cloned();
    Ok(binding.is_some_and(|binding| {
        if let Some(button) = button {
            return binding
                .split('-')
                .all(|part| binding_part_matches(part, button, &modifier_down));
        }
        holds_a_modifier(keys, &binding)
    }))
}

fn binding_part_matches(
    part: &str,
    button: u8,
    modifier_down: &impl Fn(&str) -> Option<bool>,
) -> bool {
    if let Some(down) = modifier_down(part) {
        return down;
    }
    part.strip_prefix("BUTTON")
        .and_then(|n| n.parse::<u8>().ok())
        == Some(button)
}

fn uses_click_button_in_bindings() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

// INFERRED: a click callback carries a button even on the release edge.
pub fn click_button_number(name: &str) -> Option<u8> {
    match name {
        "LeftButton" => Some(1),
        "RightButton" => Some(2),
        "MiddleButton" => Some(3),
        "Button4" => Some(4),
        "Button5" => Some(5),
        _ => None,
    }
}
