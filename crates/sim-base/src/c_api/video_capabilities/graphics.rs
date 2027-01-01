//! Graphics settings queries of every client except Wrath, driven by supplied simulator
//! capability data.
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsCapabilityInputs {
    /// Available native-style API names, excluding the trailing Auto choice.
    pub available_apis: Vec<String>,
    pub current_api: Option<String>,
    /// Lowercase CVar names mapped to individually supported option values.
    /// These are demo capability inputs, not host GPU measurements.
    pub supported_options: HashMap<String, Vec<i32>>,
    /// Codes of `IsGraphicsSettingValueSupported` that differ from a normal desktop, keyed by
    /// lowercase setting name and option index.
    pub quality_option_codes: HashMap<(String, i32), u8>,
}

impl Default for GraphicsCapabilityInputs {
    fn default() -> Self {
        Self {
            available_apis: Vec::new(),
            current_api: None,
            supported_options: demo_graphics_options(),
            quality_option_codes: HashMap::new(),
        }
    }
}

// INFERRED scenario: the simulator does not expose optional native hardware
// features, but can present ordinary texture filtering and disabled choices.
// The candidate values come from Graphics.lua:866,1029,1150,1169,1203,1521.
fn demo_graphics_options() -> HashMap<String, Vec<i32>> {
    [
        ("lowlatencymode", vec![0, 1]),
        ("msaaalphatest", vec![0]),
        ("texturefilteringmode", vec![0, 1, 2, 3, 4, 5]),
        ("shadowrt", vec![0]),
        ("vrsvalar", vec![0]),
        ("gxcompatoptionalgpufeatures", vec![0]),
        ("gxcompatasyncshadercompilation", vec![0]),
        ("gxcompatcommandlistmultithreading", vec![0]),
        ("gxcompatworksubmitoptimizations", vec![0]),
    ]
    .into_iter()
    .map(|(name, values)| (name.into(), values))
    .collect()
}
