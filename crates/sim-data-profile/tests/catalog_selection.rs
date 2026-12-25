//! Lookup results that distinguish the pinned catalogs, not just the feature names.
use sim_data_profile::atlas_data::get_atlas_info;
use sim_data_profile::atlas_elements::get_atlas_name_by_element_id;
use sim_data_profile::global_strings::get_global_string;

/// The clients with atlas tables from their own Classic exports.
const CLASSIC_ATLAS: bool = cfg!(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
));

#[test]
fn atlas_elements_and_geometry_select_the_same_client() {
    let size = |name| get_atlas_info(name).map(|row| (row.info.width, row.info.height));
    let tab = (get_atlas_name_by_element_id(35032), size("common-sidetab"));
    let width = if cfg!(feature = "client-wowforever") {
        55
    } else {
        45
    };
    let retail_family_tab = (Some("common-sidetab"), Some((width, 60)));
    let expected = if CLASSIC_ATLAS {
        (None, None)
    } else {
        retail_family_tab
    };
    assert_eq!(tab, expected);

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
fn ptr_atlas_rows_come_from_the_ptr_export() {
    let eye = get_atlas_info("friends-icon-eye").map(|row| row.info.left_tex_coord);
    let mask = get_atlas_name_by_element_id(36408);
    if cfg!(feature = "client-ptr") {
        assert_eq!(eye, Some(0.442383));
        assert_eq!(mask, Some("common-sidetab-mask"));
        let geometry = get_atlas_info("common-sidetab-mask").unwrap().info;
        assert_eq!((geometry.width, geometry.height), (45, 60));
    } else {
        assert_eq!(eye, (!CLASSIC_ATLAS).then_some(0.969727));
        assert_eq!(mask, None);
    }
}

#[test]
fn forever_atlas_rows_without_a_community_path_use_the_file_id() {
    let file = |name| get_atlas_info(name).map(|row| row.info.file);
    if cfg!(feature = "client-wowforever") {
        assert_eq!(
            file("character-create-icon-mask"),
            Some(r"filedataid\8203433")
        );
        // The empty member of FDID 8532526 does not take this name.
        assert_eq!(
            file("bags-item-slot-blank"),
            Some(r"Interface\gamepad\gamepadbagcomponents")
        );
    } else {
        assert_eq!(file("character-create-icon-mask"), None);
    }
}

#[test]
fn only_retail_family_atlases_have_the_kiosk_button() {
    let geometry = get_atlas_info("kiosk-button").map(|row| (row.info.width, row.info.height));
    assert_eq!(geometry, (!CLASSIC_ATLAS).then_some((468, 128)));
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_atlas_rows_come_from_the_client_export() {
    let row = |id| {
        let name = get_atlas_name_by_element_id(id)?;
        let row = get_atlas_info(name)?.info;
        let rect = [
            row.left_tex_coord,
            row.right_tex_coord,
            row.top_tex_coord,
            row.bottom_tex_coord,
        ];
        Some((name, (row.width, row.height), rect))
    };
    let tooltip_corner = (
        "tooltip-nineslice-cornertopleft",
        (7, 7),
        [0.0625, 0.5, 0.515625, 0.625],
    );
    assert_eq!(row(17435), Some(tooltip_corner));

    // The two exports number the diamond metal header corner differently.
    let (id, size) = if cfg!(feature = "client-mists") {
        (17140, (32, 39))
    } else {
        (11476, (64, 78))
    };
    assert_eq!(
        row(id).map(|(name, size, _)| (name, size)),
        Some(("ui-frame-diamondmetal-header-cornerleft", size))
    );
}

#[test]
fn map_and_stat_labels_distinguish_the_selected_language_table() {
    let labels = (
        get_global_string("WORLD_MAP"),
        get_global_string("WOWHACK_STAT_LINE_MANA"),
    );
    #[cfg(feature = "profile-retail")]
    assert_eq!(labels, (Some("Map"), None));
    #[cfg(feature = "client-ptr")]
    assert_eq!(labels, (Some("Map"), Some("Focus")));
    #[cfg(feature = "client-wowforever")]
    assert_eq!(labels, (Some("Map"), Some("Mana")));
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    assert_eq!(labels, (Some("World Map"), None));
    #[cfg(feature = "client-wrath")]
    assert_eq!(labels, (Some("Map"), Some("[PH]")));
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
