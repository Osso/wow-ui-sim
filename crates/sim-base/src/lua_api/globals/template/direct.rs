pub fn starts_with_parent_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    bytes.len() >= 7
        && bytes[0] == b'$'
        && bytes[1].eq_ignore_ascii_case(&b'p')
        && bytes[2].eq_ignore_ascii_case(&b'a')
        && bytes[3].eq_ignore_ascii_case(&b'r')
        && bytes[4].eq_ignore_ascii_case(&b'e')
        && bytes[5].eq_ignore_ascii_case(&b'n')
        && bytes[6].eq_ignore_ascii_case(&b't')
}
