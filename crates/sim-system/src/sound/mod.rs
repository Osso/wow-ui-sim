//! The sound kits of the simulator. The playback is in `sim_base::sound`.

/// SoundKit IDs the simulator can resolve to an audio file. Headless
/// playback establishes a handle only for these kits; any other kit
/// keeps the base MayReturnNothing result (no values).
pub(crate) const SUPPORTED_SOUND_KITS: &[u32] = &[
    829,    // IG_SPELLBOOK_OPEN
    830,    // IG_SPELLBOOK_CLOSE
    836,    // IG_ABILITY_PAGE_TURN
    839,    // IG_CHARACTER_INFO_TAB
    841,    // IG_CHARACTER_INFO_OPEN
    850,    // IG_MAINMENU_OPEN
    851,    // IG_MAINMENU_CLOSE
    856,    // IG_MAINMENU_OPTION
    857,    // IG_MAINMENU_OPTION_CHECKBOX_ON
    858,    // IG_MAINMENU_OPTION_CHECKBOX_OFF
    207757, // UI_CLASS_TALENT_OPEN_WINDOW
    207758, // UI_CLASS_TALENT_CLOSE_WINDOW
];

#[cfg(all(test, feature = "sound"))]
mod tests {
    use super::SUPPORTED_SOUND_KITS;
    use sim_base::sound::real::build_soundkit_map;

    #[test]
    fn supported_kits_match_playback_map_keys() {
        let mut keys: Vec<u32> = build_soundkit_map().into_keys().collect();
        let mut supported = SUPPORTED_SOUND_KITS.to_vec();
        keys.sort_unstable();
        supported.sort_unstable();
        assert_eq!(keys, supported);
    }
}
