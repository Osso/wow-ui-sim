use rilua::Val;
use rilua::vm::state::LuaState;

pub struct ManualClock {
    pub time: f64,
}

pub(crate) fn manual_time(state: &LuaState, value: Val) -> Option<f64> {
    let Val::Userdata(reference) = value else {
        return None;
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref::<ManualClock>())
        .map(|clock| clock.time)
}
