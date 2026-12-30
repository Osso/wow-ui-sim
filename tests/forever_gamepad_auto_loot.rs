#![cfg(feature = "client-wowforever")]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn gamepad_loot_all_claims_distinct_items() {
    shared::startup_with(crate::common::start_in_gamepad_style)
        .exec(LOOT_ALL)
        .unwrap();
}

const LOOT_ALL: &str = r#"
A_Admin.AdvanceTime(.6)
A_Admin.ClearLoot()
local beforeSword,beforeBars=C_Item.GetItemCount(19168),C_Item.GetItemCount(2840)
A_Admin.AddLootItem(19168,1)
A_Admin.AddLootItem(2840,8)
A_Admin.FireEvent('LOOT_OPENED',false)
A_Admin.AdvanceTime(.6)
assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
assert(LootFrame:IsVisible() and InputUtil.IsGamepadUIEnabled() and GetNumLootItems()==2)
local prompt=assert(LootFrame.gamepadFooter:GetPromptedBindingToDisplayForKey(GAMEPAD_FACE_LEFT))
assert(prompt:GetFooterBindingLabel()==FRAME_ACTION_LOOT_ALL)
local action=GetBindingAction(GAMEPAD_FACE_LEFT,true)
local button=assert(_G[assert(action:match('^CLICK ([^:]+):LeftButton$'),action)])
button:Click('LeftButton',true)
button:Click('LeftButton',false)
A_Admin.AdvanceTime(.8)
assert(GetNumLootItems()==0 and not LootFrame:IsVisible(),'loot window remained open')
assert(C_Item.GetItemCount(19168)==beforeSword+1,'sword not received')
assert(C_Item.GetItemCount(2840)==beforeBars+8,'bars not received')
"#;
