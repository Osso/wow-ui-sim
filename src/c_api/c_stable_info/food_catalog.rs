//! Retail 12.1.5.70783 enUS DB2 projections: CreatureFamily and ItemPetFood.

const FAMILIES: &[(&str, u16)] = &[
    ("<< QA TEST FAMILY >>", 48),
    ("Aqiri", 17),
    ("Basilisk", 3),
    ("Bat", 49),
    ("Bear", 63),
    ("Beetle", 48),
    ("Bird of Prey", 3),
    ("Blood Beast", 195),
    ("Boar", 63),
    ("Camel", 56),
    ("Carapid", 65),
    ("Carrion Bird", 3),
    ("Cat", 3),
    ("Chimaera", 1),
    ("Clefthoof", 60),
    ("Core Hound", 1),
    ("Courser", 48),
    ("Crab", 58),
    ("Crocolisk", 3),
    ("Devilsaur", 1),
    ("Direhorn", 48),
    ("Dragonhawk", 35),
    ("Feathermane", 255),
    ("Fox", 35),
    ("Gorilla", 56),
    ("Gruffhorn", 255),
    ("Hopper", 243),
    ("Hound", 63),
    ("Hydra", 195),
    ("Hyena", 1),
    ("Lesser Dragonkin", 195),
    ("Lizard", 243),
    ("Mammoth", 60),
    ("Mechanical", 256),
    ("Monkey", 48),
    ("Moth", 60),
    ("Oxen", 60),
    ("Pterrordax", 227),
    ("Raptor", 1),
    ("Ravager", 1),
    ("Ray", 17),
    ("Riverbeast", 56),
    ("Rodent", 16),
    ("Scalehide", 60),
    ("Scorpid", 1),
    ("Serpent", 1),
    ("Shale Beast", 195),
    ("Spider", 1),
    ("Spirit Beast", 3),
    ("Sporebat", 60),
    ("Stag", 60),
    ("Stone Hound", 195),
    ("Tallstrider", 60),
    ("Turtle", 58),
    ("Warp Stalker", 34),
    ("Wasp", 60),
    ("Water Strider", 48),
    ("Waterfowl", 138),
    ("Whiptail", 195),
    ("Wind Serpent", 14),
    ("Wolf", 1),
    ("Worm", 28),
];

const FOODS: &[(u8, &str)] = &[
    (1, "Meat"),
    (2, "Fish"),
    (3, "Cheese"),
    (4, "Bread"),
    (5, "Fungus"),
    (6, "Fruit"),
    (7, "Raw Meat"),
    (8, "Raw Fish"),
    (9, "Mechanical Bits"),
];

/// Food names that pets of `family` eat.
pub(crate) fn family_foods(family: &str) -> impl Iterator<Item = &'static str> {
    let mask = FAMILIES
        .binary_search_by_key(&family, |(name, _)| *name)
        .ok()
        .map_or(0, |index| FAMILIES[index].1);
    // VERIFIED R88h171: the builder tests the mask at food ID minus one.
    FOODS
        .iter()
        .filter_map(move |&(id, name)| (mask & (1 << (id - 1)) != 0).then_some(name))
}
