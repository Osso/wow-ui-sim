/// `LFGRoles` (Forever `LFGConstantsDocumentation.lua:156-163`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LfgRoles {
    pub tank: bool,
    pub healer: bool,
    pub dps: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LfgListRoles {
    pub current: LfgRoles,
    pub saved: LfgRoles,
}
