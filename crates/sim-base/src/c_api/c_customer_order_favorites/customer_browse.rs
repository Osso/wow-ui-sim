use crate::lua_api::globals::profession_data;
pub struct OptionRecord {
    pub ability: i32,
    pub spell: i32,
    pub skill_up: i32,
    pub category: i32,
    pub house_id: i32,
}
pub const RECIPES: &[OptionRecord] = &[
    OptionRecord {
        ability: 46625,
        spell: 365729,
        skill_up: 2822,
        category: 1675,
        house_id: 1,
    },
    OptionRecord {
        ability: 46644,
        spell: 365730,
        skill_up: 2822,
        category: 1675,
        house_id: 1,
    },
    OptionRecord {
        ability: 49927,
        spell: 438914,
        skill_up: 2872,
        category: 2012,
        house_id: 1,
    },
    OptionRecord {
        ability: 49928,
        spell: 438915,
        skill_up: 2872,
        category: 2012,
        house_id: 1,
    },
    OptionRecord {
        ability: 52333,
        spell: 1229598,
        skill_up: 2907,
        category: 2227,
        house_id: 1,
    },
    OptionRecord {
        ability: 52334,
        spell: 1229599,
        skill_up: 2907,
        category: 2227,
        house_id: 1,
    },
];

/// The order recipes that the recipe table of the client has.
pub fn client_recipes() -> impl Iterator<Item = &'static OptionRecord> {
    RECIPES
        .iter()
        .filter(|row| profession_data::get_recipe(row.spell).is_some())
}

pub(crate) fn order_recipe_mapping() -> impl Iterator<Item = (i32, i32)> {
    client_recipes().map(|row| (row.ability, row.spell))
}
