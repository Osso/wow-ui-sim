//! `C_Item.IsItemConduit(itemLoc)` (ItemDocumentation.lua:1392 Retail, :1430
//! Forever) reads the supplied conduit classification of the item at a bag or
//! equipment location.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const CONDUIT_LOCATIONS: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 6948, 1)
    A_Admin.AddBagItem(0, 2, 159, 1)
    local hearth, water = { bagID = 0, slotIndex = 1 }, { bagID = 0, slotIndex = 2 }
    A_Admin.SetItemOverlayFlag(159, "conduit", true)
    assert(C_Item.IsItemConduit(water) == true)
    assert(C_Item.IsItemConduit(hearth) == false)
    A_Admin.SetItemOverlayFlag(159, "conduit", false)
    A_Admin.SetItemOverlayFlag(6948, "conduit", true)
    assert(C_Item.IsItemConduit(water) == false)
    assert(C_Item.IsItemConduit(hearth) == true)
    assert(C_Item.IsItemConduit({ bagID = 0, slotIndex = 3 }) == false)
"#;

#[test]
fn item_conduit_follows_the_item_at_the_location() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(CONDUIT_LOCATIONS)
        .expect("conduit classification follows the location");
}

const OWNED_CONTEXT_CONTRACT: &str = r#"
A_Admin.ClearBags()
A_Admin.AddBagItem(0,1,6948,1)
A_Admin.AddBagItem(0,2,6948,1)
local first={bagID=0,slotIndex=1}
local second={bagID=0,slotIndex=2}
A_Admin.SetPendingTargetSpell(12345,true,true,true)
local functions={'CanScrapItem','CanViewItemPowers','IsItemCorrupted','IsItemCorruptionRelated','IsItemCorruptionResistant','DoesItemMatchBonusTreeReplacement','DoesItemMatchTargetEnchantingSpell','DoesItemMatchTrackJump'}
for _,pair in ipairs({{first,second},{second,first}}) do
    local yes,no=unpack(pair)
    A_Admin.SetOwnedItemContext(yes,[[{"canScrap":true,"canViewPowers":true,"corrupted":true,"corruptionRelated":true,"corruptionResistant":true,"targetSpellId":12345,"matchesBonusTree":true,"matchesEnchanting":true,"matchesTrackJump":true,"conversionOutputIcon":134400}]])
    A_Admin.SetOwnedItemContext(no,[[{"conversionOutputIcon":134414}]])
    for _,name in ipairs(functions) do
        assert(C_Item[name](yes)==true,name)
        assert(C_Item[name](no)==false,name)
    end
    assert(C_Item.GetItemConversionOutputIcon(yes)==134400)
    assert(C_Item.GetItemConversionOutputIcon(no)==134414)
end
A_Admin.SetPlayerClass(2)
assert(C_Item.IsItemSpecificToPlayerClass(211993))
assert(not C_Item.IsItemSpecificToPlayerClass(6948))
for _,name in ipairs({'First Scrapper','Second Scrapper'}) do
    A_Admin.SetScrappingMachineName(name)
    assert(C_ScrappingMachineUI.GetScrappingMachineName()==name)
end
"#;

#[test]
fn owned_item_context_distinguishes_instances_and_class() {
    WowLuaEnv::new().unwrap().exec(OWNED_CONTEXT_CONTRACT).unwrap();
}
