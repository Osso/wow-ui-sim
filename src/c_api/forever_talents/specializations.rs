//! Camelot specialization identity, from ChrSpecialization.csv (70707).

pub use sim_data::specializations::SpecInfo;

pub const SPECS: &[SpecInfo] = &[
    SpecInfo {
        id: 1482,
        class_id: 8,
        order_index: 0,
        name: "Mage",
        description: "",
        icon_file_data_id: 626001,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1484,
        class_id: 11,
        order_index: 0,
        name: "Druid",
        description: "",
        icon_file_data_id: 625999,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1485,
        class_id: 3,
        order_index: 0,
        name: "Hunter",
        description: "",
        icon_file_data_id: 626000,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1486,
        class_id: 2,
        order_index: 0,
        name: "Paladin",
        description: "",
        icon_file_data_id: 626003,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1487,
        class_id: 5,
        order_index: 0,
        name: "Priest",
        description: "",
        icon_file_data_id: 626004,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1488,
        class_id: 4,
        order_index: 0,
        name: "Rogue",
        description: "",
        icon_file_data_id: 626005,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1489,
        class_id: 7,
        order_index: 0,
        name: "Shaman",
        description: "",
        icon_file_data_id: 626006,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1490,
        class_id: 9,
        order_index: 0,
        name: "Warlock",
        description: "",
        icon_file_data_id: 626007,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1491,
        class_id: 1,
        order_index: 0,
        name: "Warrior",
        description: "",
        icon_file_data_id: 626008,
        role: "DAMAGER",
        primary_stat: 0,
        mastery_spell_ids: &[],
    },
    SpecInfo {
        id: 1493,
        class_id: 0,
        order_index: 0,
        name: "Default",
        description: "I'm a pet!",
        icon_file_data_id: 6642732,
        role: "DAMAGER",
        primary_stat: 3,
        mastery_spell_ids: &[],
    },
];

pub fn spec_by_id(id: u32) -> Option<&'static SpecInfo> {
    SPECS.iter().find(|spec| spec.id == id)
}

pub fn specs_for_class(class: u32) -> impl Iterator<Item = &'static SpecInfo> {
    SPECS.iter().filter(move |spec| spec.class_id == class)
}
