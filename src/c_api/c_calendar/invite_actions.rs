use crate::client_profile::ACTIVE;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
#[cfg(feature = "client-wrath")]
pub(super) use sim_combat::c_api::c_calendar::invite_actions::change_status;
pub(super) use sim_combat::c_api::c_calendar::invite_actions::register;
use sim_combat::c_api::c_calendar::invite_actions::supply_invites;
use sim_combat::c_api::c_calendar::invite_actions::supply_pending;

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
        builder
            .set_function("SetCalendarEventInvites", supply_invites)?
            .set_function("SetCalendarActionPending", supply_pending)?
            .set_function("SetCalendarDayEventRows", super::attendance::supply_rows)?
            .set_function(
                "SetCalendarInviteDirectory",
                super::invite_directory::supply_directory,
            )?
            .set_function(
                "SetCalendarEventDetails",
                super::supplemental_reads::supply_details,
            )
    } else {
        Ok(builder)
    }
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn calendar_invite_edits_follow_selected_rows() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(not C_Calendar.EventCanEdit())
        C_Calendar.CreatePlayerEvent()
        assert(C_Calendar.EventCanEdit())
        A_Admin.SetCalendarEventInvites('[{"inviteId":"a","name":"Zora","guid":"Player-1-00000001","inviteStatus":0,"modStatus":""},{"inviteId":"b","name":"Aria","guid":"Player-1-00000002","inviteStatus":0,"modStatus":""}]')
        C_Calendar.EventSelectInvite(1)
        assert(C_Calendar.EventGetSelectedInvite() == 1)
        C_Calendar.EventSortInvites('name', false)
        assert(C_Calendar.EventGetInvite(1).name == 'Aria' and C_Calendar.EventGetSelectedInvite() == 2)
        C_Calendar.EventSortInvites('name', true)
        assert(C_Calendar.EventGetInvite(1).name == 'Zora' and C_Calendar.EventGetSelectedInvite() == 1)
        C_Calendar.EventSetModerator(1)
        C_Calendar.EventSetModerator(2)
        C_Calendar.EventClearModerator(1)
        assert(C_Calendar.EventGetInvite(1).modStatus == '' and C_Calendar.EventGetInvite(2).modStatus == 'MODERATOR')
        C_Calendar.EventSetInviteStatus(1, 3)
        C_Calendar.EventSetInviteStatus(2, 8)
        assert(C_Calendar.EventGetInvite(1).inviteStatus == 3 and C_Calendar.EventGetInvite(2).inviteStatus == 8)
        C_Calendar.EventRemoveInviteByGuid('Player-1-00000002')
        assert(C_Calendar.GetNumInvites() == 1 and C_Calendar.EventGetInvite(1).name == 'Zora')
        C_Calendar.EventRemoveInvite(1)
        assert(C_Calendar.GetNumInvites() == 0)
    "#).unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn calendar_pending_reflects_server_observation() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(not C_Calendar.IsActionPending())
        A_Admin.SetCalendarActionPending(true)
        assert(C_Calendar.IsActionPending())
        A_Admin.SetCalendarActionPending(false)
        assert(not C_Calendar.IsActionPending())
    "#,
    )
    .unwrap();
}
