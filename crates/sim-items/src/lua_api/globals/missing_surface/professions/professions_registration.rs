use super::CRAFTING_ORDERS_NAMESPACE;
use super::c_crafting_orders_get_order_claim_info;
use super::c_trade_skill_ui_get_trade_skill_display_name;
use super::c_trade_skill_ui_get_trade_skill_texture;
use super::ensure_namespace;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub type NamespaceMethod = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

/// The functions of the 1.15.9 `TradeSkillUIDocumentation.lua`; `c_trade_skill_quality`
/// registers `GetItemReagentQualityInfo` and `guild_trade_skills` the fourth.
pub const VANILLA_TRADE_SKILL_METHODS: &[NamespaceMethod] = &[
    (
        "GetTradeSkillDisplayName",
        c_trade_skill_ui_get_trade_skill_display_name,
    ),
    (
        "GetTradeSkillTexture",
        c_trade_skill_ui_get_trade_skill_texture,
    ),
];

const CRAFTING_ORDER_METHODS: &[NamespaceMethod] = &[
    ("AreOrderNotesDisabled", stub_false),
    ("CanOrderSkillAbility", stub_false),
    ("CloseCrafterCraftingOrders", stub_noop),
    #[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
    ("GetClaimedOrder", stub_nil),
    ("GetCrafterBuckets", stub_empty_table),
    #[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
    ("GetCrafterOrders", stub_empty_table),
    ("GetCraftingOrderTime", stub_zero),
    ("GetOrderClaimInfo", c_crafting_orders_get_order_claim_info),
    ("GetPersonalOrdersInfo", stub_empty_table),
    ("OpenCrafterCraftingOrders", stub_noop),
    ("OrderCanBeRecrafted", stub_false),
    (
        "ShouldShowCraftingOrderTab",
        crate::c_api::crafting_order_lines::should_show_tab,
    ),
    (
        "SkillLineHasOrders",
        crate::c_api::crafting_order_lines::skill_line_has_orders,
    ),
    ("UpdateIgnoreList", stub_noop),
];

pub fn register_crafting_order_namespace(state: &mut LuaState) -> LuaResult<()> {
    let orders_ref = ensure_namespace(state, CRAFTING_ORDERS_NAMESPACE)?;
    register_namespace_methods(state, orders_ref, CRAFTING_ORDER_METHODS)?;
    Ok(())
}

pub fn register_namespace_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    methods: &[NamespaceMethod],
) -> LuaResult<()> {
    for &(name, func) in methods {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

fn stub_noop(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn stub_nil(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

pub fn stub_false(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub fn stub_true(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

pub fn stub_zero(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

pub fn stub_empty_table(state: &mut LuaState) -> LuaResult<u32> {
    let table = create_table(state);
    state.push(table);
    Ok(1)
}
