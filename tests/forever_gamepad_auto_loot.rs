#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn gamepad_loot_all_claims_distinct_items(env: &WowLuaEnv) {
    env.exec(LOOT_ALL).unwrap();
}
}

const LOOT_ALL: &str = r#"
local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.SetUsingGamepad(true)
A_Admin.AdvanceTime(.6)
A_Admin.ClearLoot()
local beforeSword,beforeBars=C_Item.GetItemCount(1728),C_Item.GetItemCount(2840)
A_Admin.AddLootItem(1728,1)
A_Admin.AddLootItem(2840,8)
A_Admin.FireEvent('LOOT_OPENED',false)
A_Admin.AdvanceTime(.6)
assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
assert(LootFrame:IsVisible() and InputUtil.IsGamepadUIEnabled() and GetNumLootItems()==2)
local prompt=assert(LootFrame.gamepadFooter:GetPromptedBindingToDisplayForKey(GAMEPAD_FACE_LEFT))
assert(prompt:GetFooterBindingLabel()==FRAME_ACTION_LOOT_ALL)
prompt:TriggerBinding(1,true)
prompt:TriggerBinding(1,false)
A_Admin.AdvanceTime(.8)
assert(GetNumLootItems()==0 and not LootFrame:IsVisible(),'loot window remained open')
assert(C_Item.GetItemCount(1728)==beforeSword+1,'sword not received')
assert(C_Item.GetItemCount(2840)==beforeBars+8,'bars not received')
"#;
