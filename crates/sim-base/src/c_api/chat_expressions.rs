use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct ChatExpressionInputs {
    /// Lowercase brace contents (without braces) to exact replacement bytes.
    pub icons: BTreeMap<Vec<u8>, Vec<u8>>,
    pub groups: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl Default for ChatExpressionInputs {
    fn default() -> Self {
        let mut icons = BTreeMap::new();
        for (index, name) in [
            "star", "circle", "diamond", "triangle", "moon", "square", "cross", "skull",
        ]
        .iter()
        .enumerate()
        {
            let number = index + 1;
            let output = format!("|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_{number}:0|t")
                .into_bytes();
            icons.insert(name.as_bytes().to_vec(), output.clone());
            icons.insert(format!("rt{number}").into_bytes(), output);
        }
        Self {
            icons,
            groups: BTreeMap::new(),
        }
    }
}
