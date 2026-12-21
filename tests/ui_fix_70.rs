#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLOCK: &str = include_str!("fixtures/ui_fix_65/common.lua");
const BACKPACK: &str = include_str!("fixtures/ui_fix_67/backpack.lua");
const OWNED: &str = include_str!("fixtures/ui_fix_70/owned.lua");
const TRADE: &str = include_str!("fixtures/ui_fix_70/trade.lua");
const SOCKET: &str = include_str!("fixtures/ui_fix_70/socket.lua");
const DURABILITY: &str = include_str!("fixtures/ui_fix_70/durability.lua");
const SOCKET_HOVER: &str = r#"
ItemSocketingFrame_LoadUI()
local sockets = debug.getregistry().__wow_C_ItemSocketInfo_state
local button = ItemSocketingFrame.SocketingContainer.SocketFrames[1]
sockets.existingSockets = {{name='Hearthstone', itemID=6948}}
sockets.newSockets = {}
button:OnEnter()
assert(GameTooltip:GetPrimaryTooltipData().id == 6948, 'existing socket hover')
button:OnLeave()
sockets.newSockets = {{name='Refreshing Spring Water', itemID=159}}
button:OnEnter()
assert(GameTooltip:GetPrimaryTooltipData().id == 159, 'proposed socket hover')
assert(ShoppingTooltip1:GetPrimaryTooltipData().id == 6948, 'existing comparison')
button:OnLeave()
"#;
const SOCKET_SCROLL: &str = r#"
ItemSocketingFrame_LoadUI()
local sockets = debug.getregistry().__wow_C_ItemSocketInfo_state
local description = ItemSocketingDescription
description:SetOwner(ItemSocketingScrollChild, 'ANCHOR_PRESERVE')
for _, id in ipairs({1728, 221125}) do
    sockets.itemInfo = {itemID=id}
    ItemSocketingSocketButton_OnScrollRangeChanged()
    assert(description:GetPrimaryTooltipData().id == id, 'scroll refresh socketed item')
end
"#;
const MOUNT_EQUIPMENT: &str = include_str!("fixtures/ui_fix_70/mount_equipment.lua");
const HEIRLOOM: &str = include_str!("fixtures/ui_fix_70/heirloom.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, CLOCK, BACKPACK, setup, script].join("\n"))
        .unwrap();
}

prefork_full_ui_case! {
fn trade_sword_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem, checkLevel = 1728, 'Prismatic', 4, 1, true", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_shoes_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem, checkLevel = 232726, 'Red', 7, 2, true", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_sword_socket(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 1728, 'Prismatic', 4, 1", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_shoes_socket(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 232726, 'Red', 7, 2", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn socket_sword_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 1728, 'Prismatic', 4, 1", OWNED, SOCKET);
}
}

prefork_full_ui_case! {
fn socket_helm_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 221125, 'Red', 6, 3", OWNED, SOCKET);
}
}

prefork_full_ui_case! {
fn socket_hover_selects_pending_item_and_existing_comparison(env: &WowLuaEnv) {
    env.exec(SOCKET_HOVER).unwrap();
}
}

prefork_full_ui_case! {
fn socket_scroll_refresh_selects_current_host_item(env: &WowLuaEnv) {
    env.exec(SOCKET_SCROLL).unwrap();
}
}

prefork_full_ui_case! {
fn swap_weapon_durability(env: &WowLuaEnv) {
    replay(env, "local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability(env: &WowLuaEnv) {
    replay(env, "local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn drop_mount_equipment_168416(env: &WowLuaEnv) {
    replay(env, "local item, other = 168416, 168417", "", MOUNT_EQUIPMENT);
}
}

prefork_full_ui_case! {
fn drop_mount_equipment_168417(env: &WowLuaEnv) {
    replay(env, "local item, other = 168417, 168416", "", MOUNT_EQUIPMENT);
}
}

prefork_full_ui_case! {
fn create_heirloom_helm_in_carried_bag(env: &WowLuaEnv) {
    replay(env, "local item, uncollected = 122245, 122355", "", HEIRLOOM);
}
}

prefork_full_ui_case! {
fn create_heirloom_shoulders_in_carried_bag(env: &WowLuaEnv) {
    replay(env, "local item, uncollected = 122355, 122245", "", HEIRLOOM);
}
}

prefork_full_ui_case! {
fn swap_weapon_durability_displaced(env: &WowLuaEnv) {
    replay(env, "local check = 'displaced'; local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_weapon_durability_warning(env: &WowLuaEnv) {
    replay(env, "local check = 'warning'; local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability_displaced(env: &WowLuaEnv) {
    replay(env, "local check = 'displaced'; local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability_warning(env: &WowLuaEnv) {
    replay(env, "local check = 'warning'; local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}
