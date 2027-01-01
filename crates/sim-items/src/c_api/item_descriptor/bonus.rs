pub(super) use sim_base::c_api::item_descriptor::bonus::Accumulator;
use sim_base::c_api::item_descriptor::bonus::apply_list;
/// WM104: one fresh accumulator per relic contribution call; the three effect
/// slots apply their lists in order and repeated lists apply again.
pub(super) fn contribution_accumulator() -> Accumulator {
    Accumulator::empty()
}

/// WM104: the returned number is the absolute-level slot written by Type 42.
pub(super) fn contribution_selected_level(accumulator: &Accumulator) -> u16 {
    accumulator.base_level().unwrap_or(0)
}

pub(super) fn apply_contribution_list(
    list_id: u32,
    accumulator: &mut Accumulator,
) -> Result<(), String> {
    apply_list(list_id, accumulator, 0).map(drop)
}
