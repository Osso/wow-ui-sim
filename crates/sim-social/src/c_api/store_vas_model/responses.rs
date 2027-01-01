use super::StoreVasGuildMasterInfoInput;

pub fn replace_guild_master_record(
    records: &mut Vec<StoreVasGuildMasterInfoInput>,
    record: StoreVasGuildMasterInfoInput,
) {
    let existing = records
        .iter()
        .position(|row| same_guid(&row.guid, &record.guid));
    match existing {
        Some(index) => records[index] = record,
        None => records.push(record),
    }
}

pub fn same_guid(left: &str, right: &str) -> bool {
    let left = crate::c_api::store_guid::parse(left.as_bytes());
    let right = crate::c_api::store_guid::parse(right.as_bytes());
    matches!((left, right), (crate::c_api::store_guid::Outcome::Known(a), crate::c_api::store_guid::Outcome::Known(b)) if a == b)
}

pub fn quote_lua_string(value: &str) -> String {
    let mut quoted = String::from("\"");
    for character in value.chars() {
        append_lua_character(&mut quoted, character);
    }
    quoted.push('"');
    quoted
}

fn append_lua_character(quoted: &mut String, character: char) {
    match character {
        '"' => quoted.push_str("\\\""),
        '\\' => quoted.push_str("\\\\"),
        '\n' => quoted.push_str("\\n"),
        '\r' => quoted.push_str("\\r"),
        '\t' => quoted.push_str("\\t"),
        character if character.is_control() => {
            for byte in character.to_string().bytes() {
                append_lua_byte_escape(quoted, byte);
            }
        }
        character => quoted.push(character),
    }
}

fn append_lua_byte_escape(quoted: &mut String, byte: u8) {
    quoted.push('\\');
    quoted.push(char::from(b'0' + byte / 100));
    quoted.push(char::from(b'0' + byte / 10 % 10));
    quoted.push(char::from(b'0' + byte % 10));
}
