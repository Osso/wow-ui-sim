use super::model::{Ability, Socket, Talent, TalentView, Tree};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn publish_tree(
    state: &mut LuaState,
    id: i64,
    tree: &Tree,
    rows: &[TalentView],
) -> LuaResult<Val> {
    let talents = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let talent = publish_talent(state, row)?;
        set_table_array(state, talents, (index + 1) as i64, talent);
    }
    Ok(TableBuilder::new(state)
        .set("treeID", id)?
        .set("title", tree.title.as_str())?
        .set("textureKit", tree.texture_kit.as_str())?
        .set("talents", talents)?
        .set("isClassAgnostic", tree.is_class_agnostic)?
        .set("isThemed", tree.is_themed)?
        .set("featureType", tree.feature_type)?
        .set("featureSubtype", tree.feature_subtype)?
        .build())
}

pub(super) fn publish_talent(state: &mut LuaState, talent: &TalentView) -> LuaResult<Val> {
    let ability = publish_ability(state, talent.row.ability.as_ref())?;
    let socket = publish_socket(state, talent.row.socket_info.as_ref())?;
    let costs = publish_costs(state, talent)?;
    let table = publish_identity(TableBuilder::new(state), talent.id, &talent.row)?;
    let table = publish_progress(table, talent)?;
    Ok(table
        .set("ability", ability)?
        .set("socketInfo", socket)?
        .set("researchCurrencyCosts", costs)?
        .build())
}

fn publish_identity<'a>(
    table: TableBuilder<'a>,
    id: i64,
    row: &Talent,
) -> LuaResult<TableBuilder<'a>> {
    table
        .set("id", id)?
        .set("treeID", row.tree_id)?
        .set("name", row.name.as_str())?
        .set("description", row.description.as_str())?
        .set("icon", row.icon)?
        .set("tier", row.tier)?
        .set("uiOrder", row.ui_order)?
        .set("type", row.talent_type)?
        .set("ignoreTalent", row.ignore_talent)?
        .set("prerequisiteTalentID", row.prerequisite)
}

fn publish_progress<'a>(table: TableBuilder<'a>, view: &TalentView) -> LuaResult<TableBuilder<'a>> {
    let (duration, start, remaining) = view.research_times();
    let progress = &view.progress;
    let gold = view.next_rank().map_or(0, |rank| rank.gold_cost);
    table
        .set("talentRank", progress.rank)?
        .set("talentMaxRank", view.max_rank())?
        .set("selected", progress.selected)?
        .set("researched", view.researched())?
        .set("isBeingResearched", remaining > 0)?
        .set("researchDuration", duration)?
        .set("startTime", start)?
        .set("timeRemaining", remaining)?
        .set("researchGoldCost", gold)?
        .set("perkSpellID", view.current_perk_spell())?
        .set("talentAvailability", progress.availability)?
        .set(
            "researchDescription",
            progress.research_description.as_deref(),
        )?
        .set(
            "playerConditionReason",
            progress.player_condition_reason.as_deref(),
        )
}

fn publish_costs(state: &mut LuaState, talent: &TalentView) -> LuaResult<Val> {
    let array = create_table(state);
    let Some(rank) = talent.next_rank() else {
        return Ok(array);
    };
    for (index, cost) in rank.costs.iter().enumerate() {
        let entry = TableBuilder::new(state)
            .set("currencyType", cost.currency_type)?
            .set("currencyQuantity", cost.currency_quantity)?
            .build();
        set_table_array(state, array, (index + 1) as i64, entry);
    }
    Ok(array)
}

fn publish_ability(state: &mut LuaState, ability: Option<&Ability>) -> LuaResult<Val> {
    let empty = Ability::default();
    let info = ability.unwrap_or(&empty);
    let counters = publish_counters(state, info)?;
    Ok(TableBuilder::new(state)
        .set("id", info.id)?
        .set("name", info.name.as_str())?
        .set("description", info.description.as_str())?
        .set("icon", info.icon)?
        .set("isTrait", info.is_trait)?
        .set("isSpecialization", info.is_specialization)?
        .set("temporary", info.temporary)?
        .set("category", info.category.as_deref())?
        .set("counters", counters)?
        .set("isEmptySlot", info.is_empty_slot)?
        .build())
}

fn publish_counters(state: &mut LuaState, ability: &Ability) -> LuaResult<Val> {
    let array = create_table(state);
    for (index, counter) in ability.counters.iter().enumerate() {
        let row = TableBuilder::new(state)
            .set("name", counter.name.as_str())?
            .set("description", counter.description.as_str())?
            .set("icon", counter.icon)?
            .set("factor", counter.factor)?
            .build();
        set_table_array(state, array, (index + 1) as i64, row);
    }
    Ok(array)
}

fn publish_socket(state: &mut LuaState, info: Option<&Socket>) -> LuaResult<Val> {
    let empty = Socket::default();
    let socket = info.unwrap_or(&empty);
    Ok(TableBuilder::new(state)
        .set("socketType", socket.socket_type)?
        .set("socketSubtype", socket.socket_subtype)?
        .set("misc0", socket.misc0)?
        .set("misc1", socket.misc1)?
        .build())
}
