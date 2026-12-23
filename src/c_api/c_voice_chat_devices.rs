//! Supplied voice audio device catalogs for the settings dropdowns.
//! Retail, PTR and Forever VoiceChatDocumentation.lua declare both queries with one
//! nilable `VoiceAudioDevice` table result. No device enumeration or transport.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::client_events;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// One `VoiceAudioDevice` row; field names follow the generated documentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceAudioDevice {
    pub device_id: String,
    pub display_name: String,
    pub is_active: bool,
    pub is_system_default: bool,
    pub is_comms_default: bool,
}

impl VoiceAudioDevice {
    /// Researched best guess for a normal machine, not native evidence: one
    /// selected system-default device. Audio.lua labels it with the client's
    /// "System Default" string; the identifier follows Vivox's virtual device name.
    pub fn system_default() -> Self {
        Self {
            device_id: "Default System Device".into(),
            display_name: "Default System Device".into(),
            is_active: true,
            is_system_default: true,
            is_comms_default: false,
        }
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(state, namespace, "GetAvailableInputDevices", input_devices)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAvailableOutputDevices",
        output_devices,
    )?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(state, namespace, "SetInputDevice", set_input_device)?;
        table_set_rust_fn_static(state, namespace, "SetOutputDevice", set_output_device)?;
    }
    Ok(())
}

fn input_devices(state: &mut LuaState) -> LuaResult<u32> {
    let devices = borrow_state(state)?.voice_chat.input_devices.clone();
    push_devices(state, devices)
}

fn output_devices(state: &mut LuaState) -> LuaResult<u32> {
    let devices = borrow_state(state)?.voice_chat.output_devices.clone();
    push_devices(state, devices)
}

/// A supplied `None` answers the declared nil; each call returns a fresh array
/// because Audio.lua sorts the result in place.
fn push_devices(state: &mut LuaState, devices: Option<Vec<VoiceAudioDevice>>) -> LuaResult<u32> {
    let Some(devices) = devices else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let list = create_table(state);
    state.push(list);
    let Val::Table(array) = list else {
        unreachable!()
    };
    for (index, device) in devices.iter().enumerate() {
        let row = create_table(state);
        table_set_num(state, array, (index + 1) as f64, row);
        write_device(state, row, device);
    }
    Ok(1)
}

fn write_device(state: &mut LuaState, row: Val, device: &VoiceAudioDevice) {
    for (field, value) in [
        ("deviceID", &device.device_id),
        ("displayName", &device.display_name),
    ] {
        let value = create_string(state, value);
        table_set(state, row, field, value);
    }
    for (field, value) in [
        ("isActive", device.is_active),
        ("isSystemDefault", device.is_system_default),
        ("isCommsDefault", device.is_comms_default),
    ] {
        table_set(state, row, field, Val::Bool(value));
    }
}

fn select_device(devices: &mut Option<Vec<VoiceAudioDevice>>, id: &str) -> bool {
    let Some(devices) = devices else { return false };
    if !devices
        .iter()
        .any(|device| device.device_id == id && !device.is_active)
    {
        return false;
    }
    for device in devices {
        device.is_active = device.device_id == id;
    }
    true
}

fn set_input_device(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let selected = {
        let mut sim = borrow_state_mut(state)?;
        let selected = select_device(&mut sim.voice_chat.input_devices, &id);
        if selected {
            sim.cvars.set("VoiceInputDevice", &id);
        }
        selected
    };
    if selected {
        client_events::signal(state, "VOICE_CHAT_ACTIVE_INPUT_DEVICE_UPDATED", &[])?;
    }
    Ok(0)
}

fn set_output_device(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let selected = {
        let mut sim = borrow_state_mut(state)?;
        let selected = select_device(&mut sim.voice_chat.output_devices, &id);
        if selected {
            sim.cvars.set("VoiceOutputDevice", &id);
        }
        selected
    };
    if selected {
        client_events::signal(state, "VOICE_CHAT_ACTIVE_OUTPUT_DEVICE_UPDATED", &[])?;
    }
    Ok(0)
}
