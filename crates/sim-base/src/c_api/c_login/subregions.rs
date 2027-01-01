#[derive(Debug, Default)]
pub struct SubRegions {
    pub entries: Vec<SubRegion>,
    pub selected: Option<String>,
}

#[derive(Debug)]
pub struct SubRegion {
    pub id: String,
    pub label: Option<String>,
}
