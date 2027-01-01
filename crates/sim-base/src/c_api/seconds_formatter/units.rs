#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationPart {
    pub value: f64,
    pub unit: i32,
    pub fraction_digits: i32,
}
