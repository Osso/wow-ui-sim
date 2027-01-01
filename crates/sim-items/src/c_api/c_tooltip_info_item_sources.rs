use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const QUEST_ITEM_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetQuestItem(type, itemIndex [, allowCollectionText])";
pub const QUEST_LOG_ITEM_USAGE: &str = "Usage: local data = C_TooltipInfo.GetQuestLogItem(type, itemIndex [, questID, allowCollectionText])";

pub const GUILD_BANK_USAGE: &str = "Usage: local data = C_TooltipInfo.GetGuildBankItem(tab, slot)";

// INFERRED: the supplied progress row already carries an item name.
pub fn required_item_id(state: &LuaState, index: usize) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    let item_id = crate::c_api::quest_objectives::progress_requirements_for_active_dialog(&sim)
        .and_then(|requirements| requirements.items.get(index))
        .and_then(|item| {
            item.item_id
                .or_else(|| missing_required_item_id(&item.name))
        });
    Ok(item_id)
}

/// Replaces the item ID of a quest progress row that the input gave without `itemID`. Remove this
/// when the input requires `itemID`. The player often does not have the item, so the name search of `GetItemInfo`
/// cannot find it.
fn missing_required_item_id(name: &str) -> Option<u32> {
    crate::items::catalog_ids()
        .filter(|&id| {
            crate::items::get_item(id).is_some_and(|item| item.name.eq_ignore_ascii_case(name))
        })
        .min()
}
