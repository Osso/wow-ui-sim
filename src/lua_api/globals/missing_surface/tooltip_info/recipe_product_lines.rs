//! The item that a recipe makes, and its reagents. VERIFIED on Retail and Forever (clean room answer 699).

use super::builders::populate_item_tooltip_lines;
use super::spell::tooltip_line_count;
use crate::items;
use crate::lua_api::methods::{create_string, table_get, table_set};
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::lua_api::methods::table_get_num;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::{
    ItemSource, client_color_or_fallback, push_tooltip_line,
};
use sim_items::recipe_products::{Reagent, product_of};

const LINE_TYPE_NONE: f64 = 0.0;

pub(super) fn append_recipe_product(state: &mut LuaState, tooltip: Val, recipe_item: u32) {
    let Some(product) = product_of(recipe_item) else {
        return;
    };
    let Some(item) = items::get_item(product.item) else {
        return;
    };
    let lines = table_get(state, tooltip, "lines");
    let name_index = tooltip_line_count(state, lines) + 1;
    let source = ItemSource::Catalog;
    populate_item_tooltip_lines(state, tooltip, product.item, item, source, None);
    start_with_empty_line(state, lines, name_index, item.name);
    push_reagent_row(state, lines, &product.reagents);
}

/// The gap above the item is a part of its name row.
fn start_with_empty_line(state: &mut LuaState, lines: Val, index: i64, name: &str) {
    let Val::Table(rows) = lines else {
        return;
    };
    let row = table_get_num(state, rows, index as f64);
    let text = create_string(state, &format!("\n{name}"));
    table_set(state, row, "leftText", text);
}

fn push_reagent_row(state: &mut LuaState, lines: Val, reagents: &[Reagent]) {
    let texts: Vec<_> = reagents
        .iter()
        .filter_map(|reagent| reagent_text(state, reagent))
        .collect();
    let Some(format) = super::global_text(state, "ITEM_REQ_SKILL").filter(|_| !texts.is_empty())
    else {
        return;
    };
    let text = format.replacen("%s", &texts.join(", "), 1);
    let index = tooltip_line_count(state, lines) + 1;
    let color = client_color_or_fallback(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 1.0, 1.0));
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_NONE,
        &text,
        Some(color),
        true,
    );
}

fn reagent_text(state: &mut LuaState, reagent: &Reagent) -> Option<String> {
    let format = if reagent.count == 1 {
        "REAGENT_COST_CONSUME_SINGLE_ITEM"
    } else {
        "REAGENT_COST_CONSUME_ITEMS"
    };
    let name = reagent.name()?;
    let format = super::global_text(state, format)?;
    let text = format.replacen("%d", &reagent.count.to_string(), 1);
    Some(text.replacen("%s", name, 1))
}
