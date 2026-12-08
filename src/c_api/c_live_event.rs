//! Click notifications presented to the simulator's Glue host.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEventClick {
    Banner(i32),
    Popup(i32),
}

use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const NAMESPACE: &str = "C_LiveEvent";
const BANNER: &str = "OnLiveEventBannerClicked";
const POPUP: &str = "OnLiveEventPopupClicked";

pub(super) fn update_screen_registration(state: &mut LuaState) -> LuaResult<()> {
    let is_glue = borrow_state(state)?.screen_kind.is_glue();
    let namespace = super::ensure_namespace(state, NAMESPACE)?;
    if is_glue {
        table_set_rust_fn_static(state, namespace, BANNER, banner_clicked)?;
        table_set_rust_fn_static(state, namespace, POPUP, popup_clicked)?;
    } else {
        table_set(state, Val::Table(namespace), BANNER, Val::Nil);
        table_set(state, Val::Table(namespace), POPUP, Val::Nil);
    }
    Ok(())
}

fn banner_clicked(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_click(state, LiveEventClick::Banner)
}

fn popup_clicked(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_click(state, LiveEventClick::Popup)
}

// R88h206: native dispatches two distinct notifications with the supplied season.
// The simulator's host receives the notification; there is no network operation.
fn dispatch_click(state: &mut LuaState, notification: fn(i32) -> LiveEventClick) -> LuaResult<u32> {
    let season = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .live_event_clicks
        .push(notification(season));
    Ok(0)
}
