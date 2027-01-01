#[derive(Clone, Debug)]
pub struct ConfigurationWarning {
    pub warning: u32,
    pub text: String,
    pub seen: bool,
}
