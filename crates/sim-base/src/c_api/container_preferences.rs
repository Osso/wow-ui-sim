#[derive(Debug, Default, Clone, Copy)]
pub struct ContainerPreferences {
    pub sort_bags_right_to_left: bool,
    pub insert_items_left_to_right: bool,
    pub bank_autosort_disabled: bool,
}
