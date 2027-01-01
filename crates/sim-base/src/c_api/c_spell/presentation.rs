use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct SpellPresentation {
    pub appearances: HashMap<u32, Vec<u32>>,
    #[cfg(modern_retail_api)]
    pub toggles: std::collections::HashSet<(String, u32)>,
}
