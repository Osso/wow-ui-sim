//! Supplied SuperTrack targets. Priority order is inferred pending R88dw evidence.

/// INFERRED, R88ff (native evidence pending): supplied engine navigation data.
#[derive(Debug, Clone, Copy)]
pub struct NavigationTarget {
    /// INFERRED, R88ff (native evidence pending): value reported by the target.
    pub state: i32,
    /// INFERRED, R88ff (native evidence pending): scenario distance in yards.
    pub distance: f64,
    /// VERIFIED (Retail 12.1.5.70688; R88ff): the query publishes this stored Boolean.
    pub clamped: bool,
    /// INFERRED, R88ff (native evidence pending): supplied screen coordinates.
    pub screen_x: f64,
    pub screen_y: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SuperTrackState {
    /// INFERRED (simulator mapping): absent item text means no return values.
    pub item_name: Option<(String, String)>,
    /// Optional public projection of the saved quest ID; its tracking flag is separate.
    pub quest_id: Option<i32>,
    pub quest_tracking: bool,
    /// Selection presence is separate from saved type/ID values and the tracking flag.
    pub content: Option<(i32, i32)>,
    /// Saved values remain unchanged when the content selection clears.
    pub content_saved: (i32, i32),
    pub content_tracking: bool,
    /// Selection presence is separate from saved type/ID values and the tracking flag.
    pub map_pin: Option<(i32, i32)>,
    /// Saved values remain unchanged when the map-pin selection clears.
    pub map_pin_saved: (i32, i32),
    pub map_pin_tracking: bool,
    pub vignette: Option<String>,
    /// Retail vignette tracking is independent from the stored GUID.
    pub vignette_tracking: bool,
    /// User-waypoint tracking flag; the two native getterless flags stay unmodeled.
    pub user_waypoint: bool,
    /// INFERRED simulator default false; VERIFIED preserved when waypoint tracking starts.
    pub corpse: bool,
    /// Supplied navigation data is usable only while some target is super-tracked.
    pub navigation_target: Option<NavigationTarget>,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub map_waypoints:
        std::collections::HashMap<i32, super::c_navigation::map_waypoint::MapWaypoint>,
}
