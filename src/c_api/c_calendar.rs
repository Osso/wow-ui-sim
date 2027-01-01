//! Host-supplied Calendar day records and synthetic event-index relations.
pub use sim_base::c_api::c_calendar::CalendarContextPolicy;
pub use sim_base::c_api::c_calendar::CalendarEditableAccess;
pub use sim_base::c_api::c_calendar::CalendarEventIndexInfo;
pub use sim_base::c_api::c_calendar::CalendarInviteRecord;
pub use sim_base::c_api::c_calendar::CalendarSelection;
pub use sim_base::c_api::c_calendar::CalendarTextureRecord;
pub use sim_base::c_api::c_calendar::CivilDateTime;
pub use sim_base::c_api::c_calendar::DisplayedMonth;
pub(crate) use sim_social::c_api::c_calendar::count_pending_calendar_invites;
use sim_social::c_api::c_calendar::register_calendar_day_event_queries;
use sim_social::c_api::c_calendar::register_supplemental_surface;
mod attendance;
pub(crate) mod civil;
mod club;
mod club_event_queries;
pub(crate) mod club_events;
mod context_actions;
mod context_policy;
pub(crate) use context_policy::can_edit_guild_event;
mod context_reads;
mod create_event;
mod day_event_queries;
pub mod day_event_record;
mod editable_date;
mod editable_flags;
mod editable_reads;
mod editable_status;
mod editable_texture;
mod editable_time;
mod editable_title;
mod editable_type;
mod event_submission;
pub(crate) mod event_types;
pub(crate) mod invite_actions;
mod invite_directory;
mod selection;
pub(crate) mod server_answer;
mod submission_policy;
mod supplemental_reads;
mod view_info;
#[cfg(feature = "client-wrath")]
mod wrath_editor;
#[cfg(feature = "client-wrath")]
pub(crate) use wrath_editor::register as register_wrath_editor;

use super::helpers::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Wrath's Calendar uses legacy globals.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_modeled_calendar_surface(state)?;
    }
    register_calendar_day_event_queries(state)
}

fn register_modeled_calendar_surface(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Calendar")?;
    // Forever CalendarDocumentation.lua:572 verifies the event-index shape;
    // behavior is INFERRED from this existing Retail calendar model.
    civil::register(state, namespace)?;
    club::register(state, namespace)?;
    club_event_queries::register(state, namespace)?;
    event_types::register(state, namespace)?;
    selection::register(state, namespace)?;
    context_policy::register(state, namespace)?;
    context_reads::register(state, namespace)?;
    context_actions::register(state, namespace)?;
    event_submission::register(state, namespace)?;
    create_event::register(state, namespace)?;
    register_editable_surface(state, namespace)?;
    view_info::register(state, namespace)?;
    register_supplemental_surface(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetFirstPendingInvite",
        day_event_queries::query_first_pending_invite,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetNumPendingInvites",
        day_event_queries::query_num_pending_invites,
    )
}

fn register_editable_surface(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    editable_reads::register(state, namespace)?;
    editable_status::register(state, namespace)?;
    invite_actions::register(state, namespace)?;
    editable_title::register(state, namespace)?;
    editable_time::register(state, namespace)?;
    editable_date::register(state, namespace)?;
    editable_type::register(state, namespace)?;
    editable_texture::register(state, namespace)?;
    editable_flags::register(state, namespace)
}
