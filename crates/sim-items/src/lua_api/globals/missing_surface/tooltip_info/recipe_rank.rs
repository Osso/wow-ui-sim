//! Shared composition for `GetRecipeRankInfo`.

use std::collections::HashSet;

use crate::c_api::recipe_rank_tooltip::{RecipeRankTooltipCache, RecipeRankTooltipRecord};
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// VERIFIED (R88n.4): 17 is the top-level TooltipData type.
pub const TOOLTIP_TYPE_RECIPE_RANK_INFO: f64 = 17.0;
// INFERRED: the shared text-row builder receives line type 0.
const TOOLTIP_LINE_TYPE_TEXT: f64 = 0.0;
// INFERRED: the native evidence does not establish the recipe-label delimiter.
pub const RECIPE_LABEL_SEPARATOR: &str = ": ";

pub struct PreparedRank {
    pub number: i32,
    pub description: Option<String>,
    pub next_rank_source: Option<String>,
}

pub struct PreparedRecipeRankInfo {
    pub title: String,
    pub ranks: Vec<PreparedRank>,
}

pub struct RecipeRankTooltipLine {
    text: String,
    color: Option<(f64, f64, f64)>,
    wrap: bool,
}

struct RankDisplayContext<'a> {
    requested_rank: i32,
    first_next_rank: Option<i32>,
    next_rank_header: Option<&'a str>,
    normal_color: (f64, f64, f64),
    disabled_color: (f64, f64, f64),
}

impl RankDisplayContext<'_> {
    fn description_color(&self, rank_number: i32) -> (f64, f64, f64) {
        // INFERRED: the inclusive comparison and one-based numbering are simulator policy.
        if rank_number <= self.requested_rank {
            self.normal_color
        } else {
            self.disabled_color
        }
    }
}

pub fn description_colors(state: &mut LuaState) -> Option<((f64, f64, f64), (f64, f64, f64))> {
    // INFERRED: color globals and packed RGB are not recipe-specific native proof.
    let normal = super::named_color(state, "NORMAL_FONT_COLOR")?;
    let disabled = super::named_color(state, "DISABLED_FONT_COLOR")?;
    Some((normal, disabled))
}

pub fn publish_tooltip_lines(
    state: &mut LuaState,
    tooltip: Val,
    lines: Vec<RecipeRankTooltipLine>,
) {
    let saved_top = state.top;
    state.push(tooltip);
    let lines_table = table_get(state, tooltip, "lines");
    for (index, tooltip_line) in lines.into_iter().enumerate() {
        super::builders::push_tooltip_line(
            state,
            lines_table,
            index as i64 + 1,
            TOOLTIP_LINE_TYPE_TEXT,
            &tooltip_line.text,
            tooltip_line.color,
            tooltip_line.wrap,
        );
    }
    state.top = saved_top;
}

pub fn find_base_recipe(
    cache: &RecipeRankTooltipCache,
    recipe_id: i32,
) -> Option<(i32, &RecipeRankTooltipRecord)> {
    let mut current_id = recipe_id;
    let mut visited = HashSet::new();
    // INFERRED: cycles return no result; nonpositive parent IDs are this simulator's base sentinel.
    loop {
        if !visited.insert(current_id) {
            return None;
        }
        let record = cache.get(current_id)?;
        if record.parent_recipe_id <= 0 {
            return Some((current_id, record));
        }
        current_id = record.parent_recipe_id;
    }
}

pub fn prepare_tooltip_lines(
    state: &mut LuaState,
    prepared: PreparedRecipeRankInfo,
    rank: i32,
    normal_color: (f64, f64, f64),
    disabled_color: (f64, f64, f64),
) -> LuaResult<Vec<RecipeRankTooltipLine>> {
    // INFERRED: the strict threshold and `TRADESKILL_NEXT_RANK_HEADER` are simulator policy.
    let first_next_rank = prepared
        .ranks
        .iter()
        .find(|entry| entry.number > rank)
        .map(|entry| entry.number);
    let next_rank_header =
        first_next_rank.and_then(|_| super::global_text(state, "TRADESKILL_NEXT_RANK_HEADER"));
    let display = RankDisplayContext {
        requested_rank: rank,
        first_next_rank,
        next_rank_header: next_rank_header.as_deref(),
        normal_color,
        disabled_color,
    };
    let PreparedRecipeRankInfo { title, ranks } = prepared;
    let mut lines = vec![plain_line(title)];
    for entry in &ranks {
        append_rank_lines(state, &mut lines, entry, &display)?;
    }
    Ok(lines)
}

fn append_rank_lines(
    state: &mut LuaState,
    lines: &mut Vec<RecipeRankTooltipLine>,
    entry: &PreparedRank,
    display: &RankDisplayContext<'_>,
) -> LuaResult<()> {
    // INFERRED: blank separators and the rank-header localization key are simulator policy.
    if entry.number > 1 {
        lines.push(plain_line(String::new()));
    }
    append_next_rank_lines(lines, entry, display);
    let header =
        super::format_global_numeric(state, "TRADESKILL_RANK_HEADER", f64::from(entry.number))?;
    lines.push(plain_line(header));
    if let Some(description) = &entry.description {
        lines.push(RecipeRankTooltipLine {
            text: description.clone(),
            color: Some(display.description_color(entry.number)),
            // INFERRED: recipe description rows set wrapText=true in this simulator.
            wrap: true,
        });
    }
    Ok(())
}

fn append_next_rank_lines(
    lines: &mut Vec<RecipeRankTooltipLine>,
    entry: &PreparedRank,
    display: &RankDisplayContext<'_>,
) {
    // INFERRED: the header/source placement and header-dependent source are not native-proved.
    if display.first_next_rank != Some(entry.number) {
        return;
    }
    let Some(header) = display.next_rank_header else {
        return;
    };
    lines.push(plain_line(header.to_owned()));
    append_next_rank_source(lines, entry.next_rank_source.as_deref());
}

fn append_next_rank_source(lines: &mut Vec<RecipeRankTooltipLine>, source: Option<&str>) {
    if let Some(source) = source {
        lines.push(plain_line(source.to_owned()));
    }
}

fn plain_line(text: String) -> RecipeRankTooltipLine {
    // INFERRED: title/header/source rows use wrapText=false.
    RecipeRankTooltipLine {
        text,
        color: None,
        wrap: false,
    }
}
