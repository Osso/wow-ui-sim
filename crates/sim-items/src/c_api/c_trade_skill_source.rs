//! Where the recipes come from: the `SourceInfo` table, or a text that the host supplies.
//! See `docs/specs/recipe-source-text.md`.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::profession_data;
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::sync::LazyLock;

/// A record of `SourceInfo` for a recipe.
struct Source {
    recipe_id: i32,
    /// `Horde`, `Alliance`, or `None` for both.
    faction: Option<&'static str>,
    /// From 0; `BATTLE_PET_SOURCE_n` has the type n - 1.
    kind: i32,
    text: &'static str,
}

/// Forever has no such table.
static SOURCES: LazyLock<Vec<Source>> = LazyLock::new(|| {
    let table = match ACTIVE {
        ClientProfile::Retail => {
            include_str!("../../../../data/blizzard/recipe_sources/retail.tsv")
        }
        ClientProfile::Ptr => include_str!("../../../../data/blizzard/recipe_sources/ptr.tsv"),
        _ => "",
    };
    let rows = table.lines().filter(|row| !row.starts_with('#'));
    rows.map(parse_source).collect()
});

fn parse_source(row: &'static str) -> Source {
    let fields: Vec<&'static str> = row.split('\t').collect();
    let [recipe_id, faction, kind, text] = fields[..] else {
        panic!("recipe source row: {row}");
    };
    Source {
        recipe_id: recipe_id.parse().expect("recipe ID"),
        faction: match faction {
            "0" => Some("Horde"),
            "1" => Some("Alliance"),
            _ => None,
        },
        kind: kind.parse().expect("source type"),
        text,
    }
}

/// INFERRED: a record of the other faction does not apply.
fn source_of(sim: &SimState, recipe_id: i32) -> Option<&'static Source> {
    let faction = sim.player.faction();
    SOURCES.iter().find(|source| {
        source.recipe_id == recipe_id && source.faction.is_none_or(|needed| needed == faction)
    })
}

/// The source type of a recipe as the one-based index of the source filters.
pub(super) fn source_filter_index(sim: &SimState, recipe_id: i32) -> Option<i32> {
    source_of(sim, recipe_id).map(|source| source.kind + 1)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        let ns = super::ensure_namespace(state, "C_TradeSkillUI")?;
        table_set_rust_fn_static(state, ns, "GetRecipeSourceText", get_recipe_source_text)?;
        table_set_rust_fn_static(
            state,
            ns,
            "IsAnyRecipeFromSource",
            is_any_recipe_from_source,
        )?;
    }
    Ok(())
}

/// VERIFIED on Retail (answer 656, Q4): the recipes of the window before the filters of the player.
fn is_any_recipe_from_source(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_TradeSkillUI.IsAnyRecipeFromSource(sourceType)";
    let wanted = usage_integer(state, usage)?;
    let found = {
        let sim = borrow_state(state)?;
        let mut recipes = profession_data::listed_recipes(&sim.crafting);
        recipes.any(|recipe| source_filter_index(&sim, recipe.recipe_id) == Some(wanted))
    };
    state.push(Val::Bool(found));
    Ok(1)
}

fn get_recipe_source_text(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(id) = value else {
        return Err(rilua::runtime_error("recipeID must be a number"));
    };
    if !id.is_finite() || id.fract() != 0.0 || id < 0.0 || id > u32::MAX as f64 {
        return Err(rilua::runtime_error("recipeID must be an unsigned integer"));
    }
    let text = {
        let sim = borrow_state(state)?;
        let supplied = sim.recipe_source_text.get(&(id as u32)).cloned();
        supplied.or_else(|| source_of(&sim, id as i32).map(|source| source.text.to_owned()))
    };
    match text {
        Some(text) => {
            let text = create_string(state, &text);
            state.push(text);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}
