/// Host-supplied fields; no timezone, date arithmetic or index conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarTime {
    pub month_day: i32,
    pub month: i32,
    pub weekday: i32,
    pub year: i32,
    pub hour: i32,
    pub minute: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MythicPlusMember {
    pub name: Option<String>,
    pub spec_id: i32,
    pub class_id: i32,
}
