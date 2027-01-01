use super::{place, start_place};
use crate::client_profile::{ACTIVE, ClientProfile};

fn texts(area_id: i32) -> Option<(i32, &'static str, &'static str)> {
    place(area_id).map(|place| (place.zone_id, place.zone_name, place.sub_zone_name))
}

#[test]
fn a_subzone_gives_its_zone() {
    assert_eq!(texts(87), Some((12, "Elwynn Forest", "Goldshire")));
    assert_eq!(texts(12), Some((12, "Elwynn Forest", "")));
    assert_eq!(texts(999_999), None);
}

#[test]
fn the_start_place_is_read_from_the_terrain() {
    let start = start_place();
    let expected = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => (14771, "Dornogal", "The Forgegrounds"),
        ClientProfile::WowForever => (40, "Westfall", "Sentinel Hill"),
        ClientProfile::Wrath => (1519, "Stormwind City", "Trade District"),
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => {
            (12, "Elwynn Forest", "Goldshire")
        }
    };
    assert_eq!(
        (start.zone_id, start.zone_name, start.sub_zone_name),
        expected
    );
}
