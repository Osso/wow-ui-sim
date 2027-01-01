use super::*;

#[test]
fn the_cut_counts_bytes() {
    for (length, api, tooltip) in [
        (0, 0, 0),
        (1023, 1023, 1023),
        (1024, 1023, 1024),
        (2047, 1023, 2047),
        (2048, 1023, 2047),
    ] {
        let text = "a".repeat(length);
        assert_eq!(cut(&text, API_BYTES).len(), api, "{length}");
        assert_eq!(cut(&text, TOOLTIP_BYTES).len(), tooltip, "{length}");
    }
}

#[test]
fn the_cut_can_break_a_character_and_a_colour_code() {
    assert_eq!(cut("aé", 2), b"a\xC3");
    assert_eq!(cut_characters("aé", 2), ("a", &b"\xC3"[..]));
    assert_eq!(cut_characters("aé", 3), ("aé", &b""[..]));
    assert_eq!(cut_characters("aé", usize::MAX), ("aé", &b""[..]));
    assert_eq!(cut("a|cffff0000b|r", 5), b"a|cff");
}
