//! An item keeps its enchant and gems on every way through the containers.
//! See `docs/specs/item-attachments.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, EquipmentSet, EquippedItem};

/// Skinning Knife.
const KNIFE: u32 = 7005;
/// Enchant 1900 (Crusader) and the gems 23094 and 22459. INFERRED: a Wrath link
/// holds the gem enchantments 2690 and 2948.
#[cfg(not(feature = "client-wrath"))]
const PAYLOAD: &str = "item:7005:1900:23094:22459:";
#[cfg(feature = "client-wrath")]
const PAYLOAD: &str = "item:7005:1900:2690:2948:";

const COPPER_AXE: u32 = 2845;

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
    assert(link and link:find(PAYLOAD, 1, true), where..": "..tostring(link))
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
    env.exec(&format!("PAYLOAD = \"{PAYLOAD}\"")).unwrap();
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
        assert_eq!(
            (worn.enchant_id(), worn.gem_ids()),
            (1900, [23094, 22459, 0, 0])
        );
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

/// Suffix -14 with unique ID 77, two bonus IDs and one modifier.
#[test]
fn a_worn_item_keeps_suffix_bonus_ids_and_modifiers() {
    let env = env_with_knife();
    let link = format!("|H{PAYLOAD}::-14:77:80:70::3:2:6652:1472:1:28:2164|h[Skinning Knife]|h");
    let carried = env.state().borrow_mut().bag_items.remove(&(0, 1)).unwrap();
    let knife = BagItem {
        hyperlink: Some(link.clone()),
        ..carried
    };
    env.state().borrow_mut().bag_items.insert((0, 1), knife);
    env.exec("pickupKnife(); EquipCursorItem(16)").unwrap();
    let worn: String = env
        .eval("return GetInventoryItemLink('player', 16)")
        .unwrap();
    assert_eq!(worn, link);
    env.exec("PickupInventoryItem(16); PutItemInBackpack()")
        .unwrap();
    assert_eq!(knife_in_bags(&env).hyperlink, Some(link));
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

/// The set puts the knife on; the worn axe with enchant 803 goes to the bags.
#[test]
fn an_equipment_set_keeps_the_attachments_of_both_items() {
    let env = env_with_knife();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.player.equipped_items.clear();
        let axe = EquippedItem {
            owned_identity: Some(7002),
            hyperlink: Some("|Hitem:2845:803:::::::|h[Copper Axe]|h".into()),
            ..EquippedItem::new(COPPER_AXE)
        };
        sim.player.equipped_items.insert(16, axe);
        let knife = sim.bag_items.get_mut(&(0, 1)).unwrap();
        knife.owned_identity = Some(7001);
        sim.equipment_manager.sets = vec![EquipmentSet {
            id: 71,
            name: "Knife".into(),
            icon: String::new(),
            spec_index: None,
            ignored_slots: Default::default(),
            item_locations: Default::default(),
            item_ids: [(16, KNIFE)].into(),
            item_identities: [(16, 7001)].into(),
        }];
    }
    env.exec(
        r#"
        assert(C_EquipmentSet.UseEquipmentSet(71))
        assertAttached(GetInventoryItemLink("player", 16), "worn by set")
        local axe = C_Container.GetContainerItemLink(0, 1)
        assert(axe and axe:find("item:2845:803:", 1, true), tostring(axe))
        "#,
    )
    .unwrap();
}

/// The cursor puts the knife on; the displaced axe goes to the bag slot of the knife.
#[test]
fn a_cursor_swap_keeps_the_attachments_of_both_items() {
    let env = env_with_knife();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        let axe = EquippedItem {
            hyperlink: Some("|Hitem:2845:803:::::::|h[Copper Axe]|h".into()),
            ..EquippedItem::new(COPPER_AXE)
        };
        sim.player.equipped_items.insert(16, axe);
        sim.equipped_item_durability.insert(16, (7, 30));
    }
    env.exec(
        r#"
        pickupKnife()
        PickupInventoryItem(16)
        assert(not CursorHasItem(), "the displaced axe is not on the cursor")
        assertAttached(GetInventoryItemLink("player", 16), "worn by swap")
        local axe = C_Container.GetContainerItemLink(0, 1)
        assert(axe and axe:find("item:2845:803:", 1, true), tostring(axe))
        "#,
    )
    .unwrap();
    let state = env.state();
    let sim = state.borrow();
    assert_eq!(sim.equipped_item_durability[&16], (12, 20));
    assert_eq!(sim.bag_items[&(0, 1)].durability, Some((7, 30)));
}

/// The classic auction house mails a withdrawn item back.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn a_cancelled_auction_mails_the_same_item() {
    let env = env_with_knife();
    env.exec(
        r#"
        A_Admin.ClearOwnedAuctions()
        pickupKnife()
        ClickAuctionSellItemButton()
        local post = PostAuction or StartAuction
        post(100, 200, 1, 1, 1)
        assert(GetNumAuctionItems("owner") == 1 and bagLink() == nil)
        CancelAuction(1)
        assertAttached(GetInboxItemLink(1, 1), "auction mail")
        TakeInboxItem(1, 1)
        assertAttached(bagLink(), "returned")
        "#,
    )
    .unwrap();
    assert_eq!(knife_in_bags(&env).durability, Some((12, 20)));
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-mists",
    feature = "client-wrath"
))]
#[test]
fn the_guild_bank_keeps_enchant_and_gems() {
    let env = env_with_knife();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.guild_bank_items.clear();
        sim.guild_bank_tabs.clear();
        sim.guild_bank_frame_open = true;
    }
    env.exec(
        r#"
        A_Admin.AddGuildBankTab("Weapons", "Interface\\Icons\\INV_Misc_Bag_10", true, true, -1, -1, false)
        pickupKnife()
        PickupGuildBankItem(1, 1)
        assertAttached(GetGuildBankItemLink(1, 1), "guild bank")
        AutoStoreGuildBankItem(1, 1)
        assertAttached(bagLink(), "withdrawn")
        "#,
    )
    .unwrap();
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
#[test]
fn a_bought_back_item_keeps_enchant_and_gems() {
    let env = env_with_knife();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.merchant_frame_open = true;
        sim.merchant_buyback_items.clear();
    }
    env.exec(
        r#"
        local _, bag, slot = bagLink()
        C_Container.UseContainerItem(bag, slot)
        assert(bagLink() == nil, "the knife is sold")
        assertAttached(GetBuybackItemLink(1), "buyback")
        BuybackItem(1)
        assertAttached(bagLink(), "bought back")
        "#,
    )
    .unwrap();
}

/// The Wrath item table has no sockets, so the test supplies a ring with one prismatic socket.
/// The gem is Bold Blood Garnet.
#[cfg(feature = "client-wrath")]
#[test]
fn a_gem_set_into_a_bag_item_stays_when_the_item_is_worn() {
    let env = env_with_knife();
    let ring = wow_ui_sim::items::ItemInfo {
        socket_types: [7, 0, 0],
        ..wow_ui_sim::items::get_item(2933).unwrap().clone()
    };
    env.state().borrow_mut().item_overrides.insert(2933, ring);
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 2933)
        A_Admin.AddBagItem(0, 2, 23095)
        SocketContainerItem(0, 1)
        assert(GetNumSockets() == 1 and GetExistingSocketInfo(1) == nil)
        C_Container.PickupContainerItem(0, 2)
        ClickSocketButton(1)
        AcceptSockets()
        assert(GetExistingSocketInfo(1) == "Bold Blood Garnet")
        assert(C_Container.GetContainerItemID(0, 2) == nil, "the gem is used")
        local link = C_Container.GetContainerItemLink(0, 1)
        assert(link:find("item:2933::2691:", 1, true), link)
        C_Container.PickupContainerItem(0, 1)
        EquipCursorItem(11)
        "#,
    )
    .unwrap();
    let state = env.state();
    let sim = state.borrow();
    assert_eq!(sim.player.equipped_items[&11].gem_ids(), [23095, 0, 0, 0]);
}

/// `GetItemGem` gives the gem item of the enchantment in the link.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_links_name_gems_by_enchantment() {
    let env = env_with_knife();
    env.exec(
        r#"
        local name, gem = GetItemGem("item:7005:1900:2691:0:0", 1)
        assert(name == "Bold Blood Garnet", tostring(name))
        assert(gem:find("item:23095:", 1, true), gem)
        assert(GetItemGem("item:7005:1900:2691:0:0", 2) == nil)
        "#,
    )
    .unwrap();
}
