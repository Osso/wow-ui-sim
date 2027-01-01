#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IllusionStrings {
    pub name: String,
    pub hyperlink: String,
    pub source_text: Option<String>,
}
