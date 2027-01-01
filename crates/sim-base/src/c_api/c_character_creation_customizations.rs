pub mod catalog;
pub mod memory;
pub mod rules;

pub use memory::ChoiceMemory;
pub use rules::Selection;

/// Already-published host values. Their native conversions/shapes are UNKNOWN.
#[derive(Clone, Debug)]
pub enum PublishedValue {
    Nil,
    Number(f64),
    Text(Vec<u8>),
    Boolean(bool),
    Object(Vec<(String, PublishedValue)>),
    Array(Vec<PublishedValue>),
}
#[derive(Clone, Debug, Default)]
pub struct Icon {
    pub id: u32,
    pub resolved: Option<Vec<u8>>,
}
#[derive(Clone, Debug)]
pub struct Category {
    /// Host-supplied stored finalizer key, not the published sequential position.
    pub stored_order_key: i64,
    pub fields: Vec<(String, PublishedValue)>,
    pub icon: Icon,
    pub selected_icon: Icon,
    /// R83d: every published category carries an explicit signed32 numeric zoom.
    pub camera_zoom_level: i32,
    pub camera_distance_offset: Option<f64>,
    pub options: Vec<OptionRecord>,
}
impl Category {
    /// INFERRED host convenience (#690/#701), not a native no-data claim.
    /// No collector or default test selects this zero fallback implicitly.
    pub fn with_inferred_zero_zoom() -> Self {
        Self::new(0)
    }

    /// Construct a host record with an explicitly supplied camera zoom.
    pub fn new(camera_zoom_level: i32) -> Self {
        Self {
            stored_order_key: 0,
            fields: Vec::new(),
            icon: Icon::default(),
            selected_icon: Icon::default(),
            camera_zoom_level,
            camera_distance_offset: None,
            options: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct OptionRecord {
    /// Host-supplied stored finalizer key, not the published sequential position.
    pub stored_order_key: i64,
    pub fields: Vec<(String, PublishedValue)>,
    pub choices: Vec<Choice>,
}
#[derive(Clone, Debug, Default)]
pub struct Choice {
    pub fields: Vec<(String, PublishedValue)>,
}

impl Choice {
    pub fn id(&self) -> Option<i32> {
        id_field(&self.fields)
    }

    pub fn is_new(&self) -> bool {
        let is_new = |(key, value): &(String, PublishedValue)| {
            key == "isNew" && matches!(value, PublishedValue::Boolean(true))
        };
        self.fields.iter().any(is_new)
    }
}

pub fn id_field(fields: &[(String, PublishedValue)]) -> Option<i32> {
    fields.iter().find_map(|(key, value)| match value {
        PublishedValue::Number(id) if key == "id" => Some(*id as i32),
        _ => None,
    })
}
