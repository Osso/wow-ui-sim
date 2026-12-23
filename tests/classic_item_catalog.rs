//! Item class names and auction subclass lists of the classic clients.
//! Expectations are rows of `data/db2/<build>/{ItemClass,ItemSubClass}.csv`.
#![cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn auction_subclasses_skip_hidden_rows_and_follow_auction_order() {
    let env = env();
    env.exec(
        r#"
        local function names(class)
            local result = {}
            for i, id in ipairs({ GetAuctionItemSubClasses(class) }) do
                result[i] = C_Item.GetItemSubClassInfo(class, id)
            end
            return table.concat(result, "|")
        end
        -- Quiver: rows 0 and 1 are obsolete and hidden.
        assert(names(11) == "Quiver|Ammo Pouch", names(11))
        -- Projectile: only arrows and bullets are listed.
        assert(names(6) == "Arrow|Bullet", names(6))
        assert(GetItemClassInfo(7) == "Trade Goods")
        assert(C_Item.GetItemSubClassInfo(2, 7) == "One-Handed Swords")
        assert(C_Item.GetItemSubClassInfo(99, 0) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn armor_slot_filter_names_are_the_inventory_type_strings() {
    let env = env();
    env.exec(
        r#"
        assert(INVTYPE_CHEST and C_Item.GetItemInventorySlotInfo(5) == INVTYPE_CHEST)
        assert(C_Item.GetItemInventorySlotInfo(20) == INVTYPE_ROBE)
        assert(C_Item.GetItemInventorySlotInfo(23) == INVTYPE_HOLDABLE)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_lists_consumables_in_auction_order() {
    let env = env();
    env.exec(
        r#"
        local result = {}
        for i, id in ipairs({ GetAuctionItemSubClasses(0) }) do
            result[i] = C_Item.GetItemSubClassInfo(0, id)
        end
        local listed = table.concat(result, "|")
        assert(listed == "Food & Drink|Potion|Elixir|Flask|Bandage|Item Enhancement|Scroll|Other", listed)
        assert(C_Item.GetItemSubClassInfo(17, 2) == "Flying")
        "#,
    )
    .unwrap();
}

/// Trade goods by `AuctionHouseSortOrder`; every glyph row has order 0, so
/// glyphs keep the record order (Death Knight and Monk after Druid).
#[cfg(feature = "client-mists")]
#[test]
fn mists_subclasses_sort_stably_by_auction_order() {
    let env = env();
    env.exec(
        r#"
        local function ids(class)
            return table.concat({ GetAuctionItemSubClasses(class) }, ",")
        end
        assert(ids(7) == "10,5,6,7,8,9,12,4,1,3,2,13,11,14", ids(7))
        assert(ids(16) == "1,2,3,4,5,7,8,9,11,6,10", ids(16))
        "#,
    )
    .unwrap();
}
