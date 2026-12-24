//! The abandon popup of Wrath and Classic names the quest items in the bags.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn abandon_names_and_destroys_the_held_quest_items() {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.SetQuestLogEntry(990001, 'Supplied Errand', false)
        A_Admin.SetQuestAbandonItems(990001, '[6948, 117]')
        SelectQuestLogEntry(GetQuestLogIndexByID(990001))
        SetAbandonQuest()
        assert(GetAbandonQuestItems() == nil, 'the bags hold none')

        A_Admin.AddBagItem(0, 1, 6948, 1)
        assert(GetAbandonQuestItems() == 'Hearthstone', GetAbandonQuestItems())
        A_Admin.AddBagItem(0, 2, 117, 1)
        assert(GetAbandonQuestItems() == 'Hearthstone, Tough Jerky', GetAbandonQuestItems())

        AbandonQuest()
        assert(C_Item.GetItemCount(6948) == 0 and C_Item.GetItemCount(117) == 0, 'destroyed')
    "#,
    )
    .expect("names, then removal");
}
