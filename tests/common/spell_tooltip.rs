//! The rows of a spell tooltip and the text of a mana cost.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

/// The place of the wrapped description in the rows.
pub const DESCRIPTION: &str = "description";

pub fn set_spell(spell_id: u32) -> String {
    format!("GameTooltip:SetSpellByID({spell_id})")
}

/// The rows after the name, as `left|right`.
pub fn rows_after_name(env: &WowLuaEnv, script: &str) -> Vec<String> {
    env.exec("GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')")
        .unwrap();
    env.exec(script).unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let details = state.tooltips[&id].lines.iter().skip(1);
    details
        .map(|line| {
            if line.wrap {
                return DESCRIPTION.to_owned();
            }
            let right = line.right_text.clone().unwrap_or_default();
            format!("{}|{right}", line.left_text)
        })
        .collect()
}

/// `3,500 Mana`: the first price of `C_Spell.GetSpellPowerCost`. The number itself is not in a test: a
/// percentage is of the base mana, which the class and the level select.
pub fn mana_cost_text(env: &WowLuaEnv, spell_id: u32) -> String {
    let points: i32 = env
        .eval(&format!(
            r#"
            for _, cost in ipairs(C_Spell.GetSpellPowerCost({spell_id})) do
                if cost.name == "MANA" and cost.cost > 0 then return cost.cost end
            end
            "#
        ))
        .unwrap();
    format!("{} Mana", digit_groups(points))
}

/// Wrath has no digit groups.
fn digit_groups(amount: i32) -> String {
    if amount < 1000 || ACTIVE == ClientProfile::Wrath {
        amount.to_string()
    } else {
        format!("{},{:03}", amount / 1000, amount % 1000)
    }
}
