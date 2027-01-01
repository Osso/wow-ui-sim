use super::*;
use crate::lua_api::globals::real::cursor_presentation::CUSTOM;

#[test]
fn the_modes_have_the_native_numbers() {
    assert_eq!(picture_name(0), None);
    assert_eq!(picture_name(1).as_deref(), Some("Point"));
    assert_eq!(picture_name(23).as_deref(), Some("CampaignQuest"));
    assert_eq!(picture_name(46).as_deref(), Some("UI-Cursor-Size"));
    let first_error = match ACTIVE {
        ClientProfile::Ptr | ClientProfile::WowForever => {
            assert_eq!(picture_name(47).as_deref(), Some("GamepadInteract"));
            48
        }
        _ => 47,
    };
    assert_eq!(picture_name(first_error).as_deref(), Some("UnablePoint"));
    let last_error = first_error + 43;
    assert_eq!(
        picture_name(last_error).as_deref(),
        Some("UnableGrabbingHand")
    );
    assert_eq!(last_error + 1, CUSTOM);
    assert_eq!(picture_name(CUSTOM), None);
}

#[cfg(modern_retail_api)]
#[test]
fn the_atlas_has_a_picture_of_each_size() {
    for (index, size) in SIZES.into_iter().enumerate() {
        let (path, shown) = named_picture("UnablePing", index);
        assert!(path.contains("@crop:"), "{path}");
        assert_eq!(shown, size);
    }
}

#[test]
fn a_picture_without_an_atlas_member_is_the_small_file() {
    let expected = (r"Interface\Cursor\QuestRepeatable".to_owned(), 32);
    assert_eq!(named_picture("QuestRepeatable", 4), expected);
}
