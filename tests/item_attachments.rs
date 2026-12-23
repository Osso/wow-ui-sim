//! An item keeps its enchant and gems on every way through the containers.
//! See `docs/specs/item-attachments.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

/// Skinning Knife with enchant 1900 (Crusader) and the gems 23094 and 22459.
const KNIFE: u32 = 7005;
const PAYLOAD: &str = "item:7005:1900:23094:22459:";

const HELPERS: &str = r#"
function bagLink()
    for bag = 0, 4 do
        for slot = 1, 16 do
            if C_Container.GetContainerItemID(bag, slot) == 7005 then
                return C_Container.GetContainerItemLink(bag, slot), bag, slot
            end
        end
    end
end
function assertAttached(link, where)
    assert(link and link:find("item:7005:1900:23094:22459:", 1, true), where..": "..tostring(link))
end
function pickupKnife()
    local _, bag, slot = bagLink()
    C_Container.PickupContainerItem(bag, slot)
end
"#;

fn env_with_knife() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        sim.player.inbox.clear();
        sim.player.money = 10_000;
        sim.player.equipped_items.remove(&16);
        let knife = BagItem {
            owned_identity: None,
            item_id: KNIFE,
            stack_count: 1,
            hyperlink: Some(format!("|H{PAYLOAD}:::::::|h[Skinning Knife]|h")),
            durability: Some((12, 20)),
            applied_transmog: None,
        };
        sim.bag_items.insert((0, 1), knife);
    }
    env.exec(HELPERS).unwrap();
    env
}

fn knife_in_bags(env: &WowLuaEnv) -> BagItem {
    let state = env.state();
    let sim = state.borrow();
    let knife = sim.bag_items.values().find(|item| item.item_id == KNIFE);
    knife.expect("the knife is in the bags").clone()
}

#[test]
fn equip_and_unequip_keep_enchant_and_gems() {
    let env = env_with_knife();
    env.exec("pickupKnife(); EquipCursorItem(16)").unwrap();
    {
        let state = env.state();
        let sim = state.borrow();
        let worn = &sim.player.equipped_items[&16];
        assert_eq!((worn.enchant_id, worn.gem_ids), (1900, [23094, 22459, 0]));
    }
    env.exec(
        r#"
        assertAttached(GetInventoryItemLink("player", 16), "worn")
        PickupInventoryItem(16)
        PutItemInBackpack()
        assertAttached(bagLink(), "unequipped")
        "#,
    )
    .unwrap();
    assert_eq!(knife_in_bags(&env).durability, Some((12, 20)));
}

#[test]
fn a_plain_worn_item_keeps_its_catalog_link() {
    let env = env_with_knife();
    env.exec(
        r#"
        A_Admin.EquipItem(16, 7005)
        local _, catalog = C_Item.GetItemInfo(7005)
        assert(GetInventoryItemLink("player", 16) == catalog)
        "#,
    )
    .unwrap();
}

#[test]
fn a_cancelled_trade_returns_enchant_and_gems() {
    let env = env_with_knife();
    env.state().borrow_mut().active_trade = Some(Default::default());
    env.exec(
        r#"
        pickupKnife()
        ClickTradeButton(1)
        assertAttached(GetTradePlayerItemLink(1), "offer")
        CancelTrade()
        assertAttached(bagLink(), "returned")
        "#,
    )
    .unwrap();
}

#[test]
fn mail_carries_enchant_gems_and_durability() {
    let env = env_with_knife();
    env.exec(
        r#"
        pickupKnife()
        ClickSendMailItemButton(1)
        assertAttached(GetSendMailItemLink(1), "draft")
        SendMail("Jaina", "Knife", "")
        assert(bagLink() == nil, "the knife left the bags")
        assertAttached(GetInboxItemLink(1, 1), "inbox")
        TakeInboxItem(1, 1)
        assertAttached(bagLink(), "received")
        "#,
    )
    .unwrap();
    let knife = knife_in_bags(&env);
    assert_eq!(knife.durability, Some((12, 20)));
    assert!(knife.hyperlink.unwrap().contains(PAYLOAD));
}

/// Container -1 is the main bank of the classic clients.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn worn_item_moves_to_the_bank_and_back() {
    let env = env_with_knife();
    env.exec(
        r#"
        pickupKnife()
        EquipCursorItem(16)
        PickupInventoryItem(16)
        C_Container.PickupContainerItem(-1, 1)
        assertAttached(C_Container.GetContainerItemLink(-1, 1), "bank")
        C_Container.PickupContainerItem(-1, 1)
        EquipCursorItem(16)
        assertAttached(GetInventoryItemLink("player", 16), "worn again")
        "#,
    )
    .unwrap();
}
