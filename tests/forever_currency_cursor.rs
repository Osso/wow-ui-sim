//! Forever 1.60.1 (70707) `C_CurrencyInfo.PickupCurrency` cursor projection.
//! VERIFIED (R88h314): the argument is a required signed currency ID matched
//! against live nodes, not a list index; an unmatched ID is a silent miss.
//! Direct API only — no event claims; Forever cursor events are UNKNOWN.
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::CurrencyInfo;

#[test]
fn forever_currency_cursor_projects_live_id_and_icon() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        // Live Forever nodes (FOREVER_CURRENCY_LIST): 3402 quantity 2,
        // 1792 quantity 0 with icon 0. Seeded metadata carries the same
        // icons; restate them so the projection does not depend on overlay order.
        for (id, icon, quantity) in [(3402, 135_725, 2), (1792, 0, 0)] {
            let info = sim
                .currency_info
                .entry(id)
                .or_insert_with(|| CurrencyInfo {
                    currency_id: id,
                    ..Default::default()
                });
            info.icon_file_id = icon;
            info.quantity = quantity;
        }
        // Metadata-only control: present in currency_info, not a live node.
        sim.currency_info.insert(
            1166,
            CurrencyInfo {
                currency_id: 1166,
                icon_file_id: 210593,
                ..Default::default()
            },
        );
        sim.currency_info.remove(&999_999);
    }
    env.exec(
        r#"
        -- Known live ID projects its metadata icon.
        C_CurrencyInfo.PickupCurrency(3402)
        assert(select('#', GetCursorInfo()) == 3)
        local kind, id, icon = GetCursorInfo()
        assert(kind == 'currency' and id == 3402 and icon == 135725, tostring(icon))
        -- Zero quantity does not gate pickup; zero icon projects nil.
        assert(C_CurrencyInfo.GetCurrencyInfo(1792).quantity == 0)
        C_CurrencyInfo.PickupCurrency(1792)
        kind, id, icon = GetCursorInfo()
        assert(kind == 'currency' and id == 1792 and icon == nil, tostring(icon))
        assert(select('#', GetCursorInfo()) == 3)
        -- R88h314: unmatched IDs preserve the previous cursor.
        C_CurrencyInfo.PickupCurrency(999999)
        kind, id, icon = GetCursorInfo()
        assert(kind == 'currency' and id == 1792 and icon == nil, tostring(icon))
        C_CurrencyInfo.PickupCurrency(1166)
        kind, id, icon = GetCursorInfo()
        assert(kind == 'currency' and id == 1792 and icon == nil, tostring(icon))
        -- Clear empties the projection.
        ClearCursor()
        assert(select('#', GetCursorInfo()) == 0)
    "#,
    )
    .unwrap();
}
