#[derive(Default, Debug)]
pub struct GenericWidgetDisplay {
    pub active: Option<u32>,
    pub last_acknowledged: Option<u32>,
    pub last_closed: Option<u32>,
}
