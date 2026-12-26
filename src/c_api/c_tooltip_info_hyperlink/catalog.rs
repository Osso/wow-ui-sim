//! R82/R82b prefix composition. Catalog bindings are INFERRED from
//! the existing 70391 export; this module is isolated so that binding is droppable.
use crate::c_api::tooltip_power_catalog_data::{
    ARTIFACT_POWER_RANKS, ARTIFACT_POWERS, CONDUIT_RANK_PROPERTIES, CONDUIT_RANKS, CONDUIT_TYPES,
};
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_line, compose_tooltip, format_global_numeric, format_global_pair, global_text,
    item_quality_color, named_color, spell_description_text,
};
use crate::lua_api::methods::{borrow_state, table_set};
use rilua::{LuaResult, Val, vm::state::LuaState};

// VERIFIED R88h220: Retail and Forever declare Achievement type 12.
// PTR declares the same GetHyperlink/GetAchievementByID surface
// (TooltipInfoDocumentation.lua:11,337; TooltipDataHandler.lua:573).
// Native criteria and unknown-ID publication remain UNKNOWN.
pub(crate) fn tooltip_for_achievement_id(
    state: &mut LuaState,
    achievement_id: i32,
) -> LuaResult<Option<Val>> {
    // INFERRED (tooltip-320): the by-ID getter publishes the local
    // player's own record, so completion/date come from modeled state
    // rather than a linked character GUID. The type-12 rows are gated
    // to this by-ID path: the hyperlink route keeps its base profile
    // gate, so Forever hyperlinks stay title-only and never publish
    // the Retail status writer's fabricated completion.
    let link = local_player_achievement_link(state, achievement_id)?;
    achievement_by_id(state, &link)
}

fn achievement_by_id(
    state: &mut LuaState,
    link: &super::parse::AchievementLink,
) -> LuaResult<Option<Val>> {
    let record = achievement_record(state, link.id)?;
    let Some(record) = record else {
        return Ok(None);
    };
    let title_color = row_color(state, "HIGHLIGHT_FONT_COLOR");
    let tooltip = compose_tooltip(state, 12.0, Some(f64::from(link.id)));
    append_line(state, tooltip, 0.0, &record.name, title_color);
    append_retail_rows_to(state, tooltip, link, &record.description)?;
    Ok(Some(tooltip))
}

fn achievement_record(
    state: &mut LuaState,
    id: u32,
) -> LuaResult<Option<crate::lua_api::state::AchievementInfo>> {
    let Ok(id) = i32::try_from(id) else {
        return Ok(None);
    };
    Ok(borrow_state(state)?.achievements.get(&id).cloned())
}

fn append_retail_rows_to(
    state: &mut LuaState,
    tooltip: Val,
    link: &super::parse::AchievementLink,
    description: &str,
) -> LuaResult<()> {
    let saved_top = state.top;
    state.push(tooltip);
    let result = append_retail_achievement_rows(state, tooltip, link, description);
    state.top = saved_top;
    result
}

/// Mists 5.5.4 (clean room answer 195) names the row colors. The other clients keep the
/// default color.
fn row_color(state: &mut LuaState, key: &str) -> Option<(f64, f64, f64)> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Mists {
        return None;
    }
    crate::lua_api::globals::missing_surface::tooltip_info::named_color(state, key)
}

fn local_player_achievement_link(
    state: &LuaState,
    achievement_id: i32,
) -> LuaResult<super::parse::AchievementLink> {
    let (guid, completed, date) = {
        let sim = borrow_state(state)?;
        let earned = sim.world.earned_achievements.contains(&achievement_id);
        let date = sim
            .world
            .achievement_completion_dates
            .get(&achievement_id)
            .and_then(|when| {
                u32::try_from(when.year)
                    .ok()
                    .map(|year| [u32::from(when.month), u32::from(when.day), year])
            });
        // Match the hyperlink payload: an unearned achievement carries
        // completed=Some(false), which publishes the in-progress row;
        // a bare None omits the status row on Retail.
        let completed = Some(earned);
        (
            crate::lua_api::state::SEEDED_LOCAL_CHARACTER_GUID.to_string(),
            completed,
            date,
        )
    };
    Ok(super::parse::AchievementLink {
        id: achievement_id as u32,
        character_guid: Some(guid),
        completed,
        date,
    })
}

pub(super) fn achievement(
    state: &mut LuaState,
    link: &super::parse::AchievementLink,
) -> LuaResult<Option<Val>> {
    // Hyperlink route (base behavior): title only on Forever; the
    // Retail/PTR status+description rows stay on this route only.
    let Some(record) = achievement_record(state, link.id)? else {
        return Ok(None);
    };
    let tooltip = compose_tooltip(state, 12.0, Some(f64::from(link.id)));
    append_line(state, tooltip, 0.0, &record.name, None);
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        append_retail_rows_to(state, tooltip, link, &record.description)?;
    }
    Ok(Some(tooltip))
}

fn append_retail_achievement_rows(
    state: &mut LuaState,
    tooltip: Val,
    link: &super::parse::AchievementLink,
    description: &str,
) -> LuaResult<()> {
    let space_color = row_color(state, "NORMAL_FONT_COLOR");
    append_line(state, tooltip, 1.0, " ", space_color);
    // INFERRED (R88h272 pending, audit retail-visible-ui-63 rank 4): a
    // foreign/unknown GUID has no modeled character cache entry, so omit
    // the status row instead of publishing a permanent loading line.
    if let Some(status) = achievement_status(state, link)? {
        let status_color = row_color(state, "FRIENDLY_STATUS_COLOR");
        append_line(state, tooltip, 0.0, &status, status_color);
    }
    append_line(state, tooltip, 1.0, " ", space_color);
    let description_color = row_color(state, "HIGHLIGHT_FONT_COLOR");
    let line = append_line(state, tooltip, 0.0, description, description_color);
    table_set(state, line, "wrapText", Val::Bool(true));
    Ok(())
}

fn achievement_status(
    state: &mut LuaState,
    link: &super::parse::AchievementLink,
) -> LuaResult<Option<String>> {
    let name = linked_character_name(state, link.character_guid.as_deref())?;
    match (name, link.completed, link.date) {
        (Some(name), Some(false), _) => Ok(Some(
            crate::lua_api::globals::missing_surface::tooltip_info::format_global_text(
                state,
                "ACHIEVEMENT_TOOLTIP_IN_PROGRESS",
                &name,
            )?,
        )),
        (Some(name), Some(true), Some([month, day, year])) => {
            Ok(Some(format_earned_status(state, &name, month, day, year)?))
        }
        _ => Ok(None),
    }
}

fn linked_character_name(state: &LuaState, guid: Option<&str>) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    if guid == Some(crate::lua_api::state::SEEDED_LOCAL_CHARACTER_GUID) {
        return Ok(Some(sim.player.name.clone()));
    }
    Ok(sim
        .social_friends
        .iter()
        .find(|friend| guid == Some(friend.guid.as_str()))
        .map(|friend| friend.name.clone()))
}

fn format_earned_status(
    state: &mut LuaState,
    name: &str,
    month: u32,
    day: u32,
    year: u32,
) -> LuaResult<String> {
    use crate::lua_api::methods::{call_function_state, create_string, val_to_string};
    let format = crate::c_api::global_val(state, "format");
    let template = crate::c_api::global_val(state, "ACHIEVEMENT_TOOLTIP_COMPLETE");
    let name = create_string(state, name);
    // INFERRED: the simulator's generated links carry a four-digit year.
    let args = [
        template,
        name,
        Val::Num(f64::from(month)),
        Val::Num(f64::from(day)),
        Val::Num(f64::from(year % 100)),
    ];
    let result = call_function_state(state, format, &args)?;
    val_to_string(state, result)
        .ok_or_else(|| rilua::runtime_error("Invalid achievement completion text"))
}

pub(super) fn artifact(
    state: &mut LuaState,
    id: u32,
    base: u8,
    total: u8,
) -> LuaResult<Option<Val>> {
    let Some(&(_, _, _, flags, _)) = ARTIFACT_POWERS.iter().find(|row| row.0 == id) else {
        return Ok(None);
    };
    let Some(display) = borrow_state(state)?
        .hyperlink_tooltip
        .artifact_display
        .get(&id)
        .cloned()
    else {
        return Ok(None);
    };
    let ranks = super::parse::artifact_ranks(flags, base, total, &display);
    let Some(&(_, _, spell_id)) = ARTIFACT_POWER_RANKS
        .iter()
        .find(|row| row.0 == id && row.1 == ranks.lookup_rank - 1)
    else {
        return Ok(None);
    };
    let saved_top = state.top;
    let tooltip = compose_tooltip(state, 0.0, None);
    state.push(tooltip);
    // R82 does not prove an artifact-link identity type. Do not copy the
    // standalone getter's EMULATED Spell identity into this route.
    table_set(state, tooltip, "type", Val::Nil);
    let highlight = named_color(state, "HIGHLIGHT_FONT_COLOR");
    if let Some(spell) = crate::spells::get_spell(spell_id) {
        append_line(state, tooltip, 0.0, spell.name, highlight);
    }
    if flags & (64 | 4) == 0 {
        let text = format_global_pair(
            state,
            "TOOLTIP_TALENT_RANK",
            f64::from(ranks.displayed_total),
            f64::from(ranks.displayed_maximum),
        )?;
        let colour = if ranks.adjusted_bonus != 0 {
            named_color(state, "INCREASE_STAT_COLOR")
        } else {
            highlight
        };
        append_line(state, tooltip, 0.0, &text, colour);
        append_line(state, tooltip, 1.0, " ", None);
    }
    append_description(state, tooltip, spell_id);
    state.top = saved_top;
    Ok(Some(tooltip))
}

pub(super) fn conduit(state: &mut LuaState, id: u32, rank: i32) -> LuaResult<Option<Val>> {
    let Some(&(_, conduit_type)) = CONDUIT_TYPES.iter().find(|row| row.0 == id) else {
        return Ok(None);
    };
    let Ok(rank_index) = u8::try_from(rank - 1) else {
        return Ok(None);
    };
    let Some(&(_, _, spell_id)) = CONDUIT_RANKS
        .iter()
        .find(|row| row.0 == id && row.1 == rank_index)
    else {
        return Ok(None);
    };
    let saved_top = state.top;
    let tooltip = compose_tooltip(state, 13.0, None);
    state.push(tooltip);
    // R82 normal conduit path calls no identity setter.
    table_set(state, tooltip, "type", Val::Nil);
    if let Some(spell) = crate::spells::get_spell(spell_id) {
        let Some(&(_, level, quality)) = CONDUIT_RANK_PROPERTIES
            .iter()
            .find(|row| i32::from(row.0) == rank)
        else {
            return Ok(None);
        };
        append_line(
            state,
            tooltip,
            0.0,
            spell.name,
            Some(item_quality_color(quality)),
        );
        let key = match conduit_type {
            0 => "CONDUIT_TYPE_FINESSE",
            1 => "CONDUIT_TYPE_POTENCY",
            2 => "CONDUIT_TYPE_ENDURANCE",
            _ => return Ok(None),
        };
        if let Some(label) = global_text(state, key) {
            append_line(state, tooltip, 0.0, &label, None);
        }
        let text = format_global_numeric(state, "ITEM_LEVEL", f64::from(level))?;
        let line = append_line(state, tooltip, 31.0, &text, None);
        table_set(state, line, "itemLevel", Val::Num(f64::from(level)));
    }
    append_description(state, tooltip, spell_id);
    state.top = saved_top;
    Ok(Some(tooltip))
}

fn append_description(state: &mut LuaState, tooltip: Val, spell_id: u32) {
    // Shared producer is changing in R81. Keep the existing bounded composition,
    // not guessed cost/learn/footer rows. Full common spell rows await integration.
    let description = spell_description_text(state, spell_id);
    if !description.is_empty() {
        let colour = named_color(state, "GREEN_FONT_COLOR");
        append_line(state, tooltip, 34.0, &description, colour);
    }
}
