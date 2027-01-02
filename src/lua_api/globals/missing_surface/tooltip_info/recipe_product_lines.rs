//! The item that a recipe makes, and its reagents. VERIFIED on Retail and Forever (clean room answers 310 and 681-6).
//! INFERRED: a row with one space stands before the item, and a count of 1 does not show.

use super::builders::populate_item_tooltip_lines;
use super::builders::push_tooltip_line;
use super::builders::tooltip_detail_color;
use super::spell::tooltip_line_count;
use crate::items;
use crate::lua_api::methods::table_get;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::ItemSource;
use sim_items::recipe_products::product_of;

pub(super) fn append_recipe_product(state: &mut LuaState, tooltip: Val, recipe_item: u32) {
    let Some(product) = product_of(recipe_item) else {
        return;
    };
    let Some(item) = items::get_item(product.item) else {
        return;
    };
    push_row(state, tooltip, " ");
    populate_item_tooltip_lines(
        state,
        tooltip,
        product.item,
        item,
        ItemSource::Catalog,
        None,
    );
    let names: Vec<_> = product.reagents.iter().filter_map(reagent_text).collect();
    let format = super::global_text(state, "ITEM_REQ_SKILL").filter(|_| !names.is_empty());
    if let Some(format) = format {
        push_row(state, tooltip, &format.replacen("%s", &names.join(", "), 1));
    }
}

fn reagent_text(&(item, count): &(u32, u32)) -> Option<String> {
    let name = items::get_item(item)?.name;
    Some(if count > 1 {
        format!("{name} ({count})")
    } else {
        name.to_string()
    })
}

fn push_row(state: &mut LuaState, tooltip: Val, text: &str) {
    let lines = table_get(state, tooltip, "lines");
    let index = tooltip_line_count(state, lines) + 1;
    let color = tooltip_detail_color(state);
    push_tooltip_line(state, lines, index, 0.0, text, Some(color), true);
}
