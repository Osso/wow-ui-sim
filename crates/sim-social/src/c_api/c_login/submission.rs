//! Login entry points. Evidence: Retail and Forever (R40/R42). INFERRED for PTR, Mists, Era
//! and Anniversary, whose stock login screen calls them with the same arguments.
use super::*;

pub fn get_logon_queue_info(state: &mut LuaState) -> LuaResult<u32> {
    let queue = borrow_state(state)?.glue_login.logon_queue;
    let (queued, position, seconds) = match queue {
        Some(queue) if queue.server_position > 1 => {
            (true, queue.server_position - 1, queue.estimated_seconds)
        }
        _ => (false, 0, 0),
    };
    state.push(Val::Bool(queued));
    state.push(Val::Num(f64::from(position)));
    state.push(Val::Num(f64::from(seconds)));
    Ok(3)
}
