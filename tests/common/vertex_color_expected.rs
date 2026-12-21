use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

pub fn decoded(byte: u8) -> f64 {
    let value = match ACTIVE {
        ClientProfile::WowForever => f32::from(byte) / 255.0,
        _ => f32::from(byte) * f32::from_bits(0x3b80_8081),
    };
    f64::from(value)
}

pub fn decode_table_lua() -> String {
    let entries: Vec<_> = (0..=255)
        .map(|byte| format!("[{byte}]={:?}", decoded(byte)))
        .collect();
    format!("DECODE = {{{}}}", entries.join(","))
}
