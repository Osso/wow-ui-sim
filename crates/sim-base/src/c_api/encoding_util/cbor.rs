pub fn write_argument(output: &mut Vec<u8>, major: u8, value: u64) {
    let prefix = major << 5;
    match value {
        0..=23 => output.push(prefix | value as u8),
        24..=255 => output.extend_from_slice(&[prefix | 24, value as u8]),
        256..=65535 => {
            output.push(prefix | 25);
            output.extend_from_slice(&(value as u16).to_be_bytes());
        }
        65536..=4294967295 => {
            output.push(prefix | 26);
            output.extend_from_slice(&(value as u32).to_be_bytes());
        }
        _ => {
            output.push(prefix | 27);
            output.extend_from_slice(&value.to_be_bytes());
        }
    }
}

pub(super) fn encode_id_flag_maps(maps: &[(u32, Vec<u32>)]) -> Vec<u8> {
    let mut output = Vec::new();
    write_argument(&mut output, 5, maps.len() as u64);
    for (id, flags) in maps {
        write_argument(&mut output, 0, u64::from(*id));
        write_argument(&mut output, 5, flags.len() as u64);
        for flag in flags {
            write_argument(&mut output, 0, u64::from(*flag));
            write_argument(&mut output, 0, 1);
        }
    }
    output
}
