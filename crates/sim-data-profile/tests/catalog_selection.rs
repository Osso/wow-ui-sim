//! Lookup results that distinguish the pinned catalogs, not just the feature names.
use sim_data_profile::atlas_data::get_atlas_info;
use sim_data_profile::atlas_elements::get_atlas_name_by_element_id;
use sim_data_profile::global_strings::get_global_string;

#[test]
fn atlas_elements_and_geometry_select_the_same_client() {
    assert_eq!(get_atlas_name_by_element_id(35032), Some("common-sidetab"));
    let tab = get_atlas_info("common-sidetab").unwrap().info;
    assert_eq!((tab.width, tab.height), (45, 60));

    let name = "ui-character-info-stat-stonebg3";
    let geometry = get_atlas_info(name).map(|row| (row.info.width, row.info.height));
    let stone = (get_atlas_name_by_element_id(37737), geometry);
    if cfg!(feature = "client-wowforever") {
        assert_eq!(stone, (Some(name), Some((233, 60))));
    } else {
        assert_eq!(stone, (None, None));
    }
}

#[test]
fn bank_and_stat_labels_distinguish_the_selected_language_table() {
    let labels = (
        get_global_string("ACCOUNT_BANK_PANEL_TITLE"),
        get_global_string("WOWHACK_STAT_LINE_MANA"),
    );
    #[cfg(feature = "profile-retail")]
    assert_eq!(labels, (Some("Warband Bank"), None));
    #[cfg(feature = "client-ptr")]
    assert_eq!(labels, (Some("Warband Bank"), Some("Focus")));
    #[cfg(feature = "client-wowforever")]
    assert_eq!(labels, (Some("Account Bank"), Some("Mana")));
    #[cfg(feature = "client-mists")]
    assert_eq!(labels, (None, None));
    #[cfg(feature = "client-wrath")]
    assert_eq!(labels, (Some("Warband Bank"), Some("[PH]")));
}

#[cfg(feature = "aura-containers")]
#[test]
fn aura_attributes_keep_both_flags_before_classification() {
    use sim_data_profile::spell_aura_secrecy::aura_flags;

    const ALWAYS: u32 = 0x0200_0000;
    const NEVER: u32 = 0x0400_0000;
    assert_eq!(aura_flags(1317008), ALWAYS | NEVER);
    assert_eq!(aura_flags(1283894), ALWAYS);
    assert_eq!(aura_flags(1313593), NEVER);
    assert_eq!(aura_flags(1317009), 0);
}
