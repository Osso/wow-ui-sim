//! Minimal animation state used by the current rilua-side create methods.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationType {
    Alpha,
    Translation,
    Scale,
    Rotation,
    LineTranslation,
    LineScale,
    Path,
    FlipBook,
    VertexColor,
    TextureCoordTranslation,
    RadialProgress,
    Animation,
}

impl AnimationType {
    /// The type of that name, or the plain `Animation` for a name that is not an animation type.
    pub fn from_str(s: &str) -> Self {
        Self::of_name(s).unwrap_or(Self::Animation)
    }

    /// The type for a name that Lua gives to `CreateAnimation`. The XML name
    /// `TextureCoordTranslation`, which `GetObjectType` returns, makes a plain `Animation`
    /// here (INFERRED: wowless `uiobjects.lua`).
    pub fn from_lua_name(s: &str) -> Self {
        if s.eq_ignore_ascii_case("TextureCoord") {
            return Self::TextureCoordTranslation;
        }
        match Self::from_str(s) {
            Self::TextureCoordTranslation => Self::Animation,
            other => other,
        }
    }

    /// `None` for a name that is not an animation type of the client.
    pub fn of_name(s: &str) -> Option<Self> {
        Some(match s.to_ascii_uppercase().as_str() {
            "ALPHA" => Self::Alpha,
            "TRANSLATION" => Self::Translation,
            "SCALE" => Self::Scale,
            "ROTATION" => Self::Rotation,
            "LINETRANSLATION" => Self::LineTranslation,
            "LINESCALE" => Self::LineScale,
            "PATH" => Self::Path,
            "FLIPBOOK" => Self::FlipBook,
            "VERTEXCOLOR" => Self::VertexColor,
            "TEXTURECOORDTRANSLATION" => Self::TextureCoordTranslation,
            // The Classic clients do not have this type.
            "RADIALPROGRESS" if crate::client_profile::ACTIVE.shares_retail_12_api() => {
                Self::RadialProgress
            }
            "ANIMATION" => Self::Animation,
            _ => return None,
        })
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Alpha => "Alpha",
            Self::Translation => "Translation",
            Self::Scale => "Scale",
            Self::Rotation => "Rotation",
            Self::LineTranslation => "LineTranslation",
            Self::LineScale => "LineScale",
            Self::Path => "Path",
            Self::FlipBook => "FlipBook",
            Self::VertexColor => "VertexColor",
            Self::RadialProgress => "RadialProgress",
            Self::TextureCoordTranslation => "TextureCoordTranslation",
            Self::Animation => "Animation",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopType {
    None,
    Repeat,
    Bounce,
}

impl LoopType {
    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "REPEAT" => Self::Repeat,
            "BOUNCE" => Self::Bounce,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ControlPointState {
    pub frame_id: u64,
    pub order: u32,
    pub offset: [f64; 2],
}

#[derive(Debug, Clone)]
pub enum AnimationTarget {
    Owner,
    /// `childKey`: a key path that starts at the group owner.
    ChildKey(String),
    /// `targetKey`: a key path that starts at the animation, so
    /// `$parent.$parent` is the group owner.
    TargetKey {
        animation_id: u64,
        key: String,
    },
    Object(u64),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FlipbookGrid {
    pub rows: u32,
    pub columns: u32,
    pub frames: u32,
    pub frame_width: f64,
    pub frame_height: f64,
}

/// The state of one animation since the last start of its group or loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimPhase {
    /// Not reached yet, or stopped by a script.
    Stopped,
    Started,
    Paused,
    Finished,
}

#[derive(Debug, Clone)]
pub struct AnimState {
    /// The widget that Lua holds for this animation.
    pub object_id: u64,
    pub anim_type: AnimationType,
    pub name: Option<String>,
    pub target: AnimationTarget,
    /// The region of the last resolve at `Play`, `Restart` or a new order;
    /// playback of a key path uses it.
    pub path_target: Option<Option<u64>>,
    pub order: u32,
    pub duration: f64,
    pub start_delay: f64,
    pub end_delay: f64,
    pub phase: AnimPhase,
    /// The time of this animation in its order, with the delays. It runs down in
    /// reverse play and keeps what the last step had too much, so it can be
    /// negative or above the total time (VERIFIED, clean-room 265).
    pub clock: f64,
    /// Whether playback is in the delay before the active interval. Alpha and
    /// FlipBook write nothing in it.
    pub in_delay: bool,
    /// The values of `GetProgress` and `GetSmoothProgress`, stored by a step.
    pub progress: f64,
    pub smooth_progress: f64,
    pub from_alpha: f64,
    pub to_alpha: f64,
    /// Wrath `SetChange`: this is added to the alpha that the target had at `Play`.
    pub alpha_change: Option<f64>,
    /// RadialProgress sweep endpoints; INFERRED defaults cover the full circle.
    pub from_percent: f64,
    pub to_percent: f64,
    /// INFERRED opaque-white defaults; endpoint aliasing/default parity is unknown.
    pub start_color: [f64; 4],
    pub end_color: [f64; 4],
    /// Supplied transform state; neutral defaults are simulator policy.
    pub translation_offset: [f64; 2],
    /// The pairs of `Scale` and `LineScale`. In plain mode (`SetScale`)
    /// `scale_from` is the identity and `scale_to` is the supplied factor.
    pub scale_from: [f64; 2],
    pub scale_to: [f64; 2],
    /// Set by `SetScaleFrom` and `SetScaleTo`, cleared by `SetScale`.
    pub scale_endpoints: bool,
    pub rotation_degrees: f64,
    pub origin_point: String,
    pub origin_offset: [f64; 2],
    pub smoothing: String,
    pub curve: String,
    pub control_points: Vec<ControlPointState>,
    pub flipbook: FlipbookGrid,
    /// Whether these scripts are set; a group that draws nothing wakes for them.
    pub has_on_play: bool,
    pub has_on_finished: bool,
}

impl AnimState {
    pub fn new(object_id: u64, anim_type: AnimationType) -> Self {
        Self {
            object_id,
            anim_type,
            name: None,
            target: AnimationTarget::Owner,
            path_target: None,
            // VERIFIED (clean-room 268).
            order: 0,
            duration: 0.0,
            start_delay: 0.0,
            end_delay: 0.0,
            phase: AnimPhase::Stopped,
            clock: 0.0,
            in_delay: false,
            progress: 0.0,
            smooth_progress: 0.0,
            from_alpha: 0.0,
            alpha_change: None,
            to_alpha: 0.0,
            from_percent: 0.0,
            to_percent: 0.0,
            start_color: [1.0; 4],
            end_color: [1.0; 4],
            translation_offset: [0.0; 2],
            scale_from: [1.0; 2],
            scale_to: [1.0; 2],
            scale_endpoints: false,
            rotation_degrees: 0.0,
            origin_point: "CENTER".to_string(),
            origin_offset: [0.0; 2],
            smoothing: "NONE".to_string(),
            curve: "NONE".to_string(),
            control_points: Vec::new(),
            flipbook: FlipbookGrid::default(),
            has_on_play: false,
            has_on_finished: false,
        }
    }

    pub fn ordered_control_points(&self) -> Vec<&ControlPointState> {
        let mut points: Vec<_> = self.control_points.iter().collect();
        points.sort_by_key(|point| point.order);
        points
    }

    /// The state before the animation plays.
    pub fn reset_time(&mut self) {
        self.phase = AnimPhase::Stopped;
        self.clock = 0.0;
        self.in_delay = false;
        self.progress = 0.0;
        self.smooth_progress = 0.0;
    }

    pub fn total_time(&self) -> f64 {
        self.start_delay + self.duration + self.end_delay
    }

    /// VERIFIED (clean-room 265): only the time and the settings count, not the
    /// state and not the direction.
    pub fn is_delaying(&self) -> bool {
        const SHORTEST_TOTAL_TIME: f64 = 0.000_000_24;
        let is_active = self.start_delay..=self.start_delay + self.duration;
        self.total_time().abs() >= SHORTEST_TOTAL_TIME && !is_active.contains(&self.clock)
    }

    /// Animation time until the end, with the delays.
    pub fn time_left(&self, reverse: bool) -> f64 {
        let left = match reverse {
            true => self.clock,
            false => self.total_time() - self.clock,
        };
        left.max(0.0)
    }

    /// Move the clock. An animation that reaches its end is finished.
    pub fn advance(&mut self, time: f64, reverse: bool) {
        if time >= self.time_left(reverse) {
            self.phase = AnimPhase::Finished;
        }
        self.clock += if reverse { -time } else { time };
    }
}

#[derive(Debug, Clone)]
pub struct AnimGroupState {
    pub owner_frame_id: u64,
    pub frame_id: Option<u64>,
    pub name: Option<String>,
    pub playing: bool,
    pub paused: bool,
    pub done: bool,
    /// The order that plays now, as an index into the orders that have an
    /// animation, lowest first.
    ///
    /// VERIFIED (clean-room 267): an order that appears or disappears does not
    /// correct the index, so the index can then point to another order.
    pub running_order: Option<usize>,
    /// Whether `Play` calls its `OnPlay` scripts now.
    pub starting: bool,
    /// Whether one of those scripts called `Stop`.
    pub stop_requested: bool,
    pub pending_finish: bool,
    pub reverse: bool,
    pub elapsed: f64,
    pub looping: LoopType,
    pub speed_multiplier: f64,
    pub set_to_final_alpha: bool,
    pub animations: Vec<AnimState>,
    pub scripts: HashMap<String, ()>,
    pub saved_alphas: HashMap<u64, f32>,
}

impl AnimGroupState {
    pub fn has_type(&self, anim_type: AnimationType) -> bool {
        let mut animations = self.animations.iter();
        animations.any(|animation| animation.anim_type == anim_type)
    }

    pub fn changes_alpha(&self) -> bool {
        let mut animations = self.animations.iter();
        animations.any(|animation| animation.alpha_change.is_some())
    }

    pub fn new(owner_frame_id: u64) -> Self {
        Self {
            owner_frame_id,
            frame_id: None,
            name: None,
            playing: false,
            paused: false,
            done: false,
            running_order: None,
            starting: false,
            stop_requested: false,
            pending_finish: false,
            reverse: false,
            elapsed: 0.0,
            looping: LoopType::None,
            speed_multiplier: 1.0,
            set_to_final_alpha: false,
            animations: Vec::new(),
            scripts: HashMap::new(),
            saved_alphas: HashMap::new(),
        }
    }

    /// A group for animations that are in no group: the script object of an
    /// animation keeps its values (VERIFIED, clean-room 267). No frame has the
    /// ID 0, so it has no owner.
    pub fn detached(animations: Vec<AnimState>) -> Self {
        Self {
            animations,
            ..Self::new(0)
        }
    }

    pub fn is_detached(&self) -> bool {
        self.owner_frame_id == 0
    }

    pub fn has_visual_effects(&self) -> bool {
        !self.animations.is_empty()
    }

    /// True when every animation is a plain `Animation`, which changes
    /// nothing on screen; addons use such groups as OnLoop/OnFinished timers.
    pub fn is_timer_only(&self) -> bool {
        self.animations
            .iter()
            .all(|animation| animation.anim_type == AnimationType::Animation)
    }

    /// Length of one pass: animations sharing an order run in parallel,
    /// orders run in sequence.
    pub fn total_duration(&self) -> f64 {
        let mut duration_by_order = std::collections::BTreeMap::<u32, f64>::new();
        for animation in &self.animations {
            let total_time = animation.total_time();
            duration_by_order
                .entry(animation.order)
                .and_modify(|current| *current = current.max(total_time))
                .or_insert(total_time);
        }
        duration_by_order.into_values().sum()
    }

    /// Whether the group plays or is paused.
    pub fn is_active(&self) -> bool {
        self.playing || self.paused
    }

    /// The orders that have an animation, lowest first.
    fn orders(&self) -> Vec<u32> {
        let mut orders: Vec<u32> = self.animations.iter().map(|a| a.order).collect();
        orders.sort_unstable();
        orders.dedup();
        orders
    }

    pub fn in_running_order(&self) -> impl Iterator<Item = &AnimState> {
        let running = self
            .running_order
            .and_then(|index| self.orders().get(index).copied());
        self.animations
            .iter()
            .filter(move |animation| Some(animation.order) == running)
    }

    /// The index of the order that playback reaches next.
    pub fn next_order(&self) -> Option<usize> {
        let count = self.orders().len();
        let next = match (self.running_order, self.reverse) {
            (None, false) => Some(0),
            (None, true) => count.checked_sub(1),
            (Some(index), false) => Some(index + 1),
            (Some(index), true) => index.checked_sub(1),
        };
        next.filter(|&index| index < count)
    }

    /// Whether the running order is past the last one: the last animation of an
    /// order left the group.
    pub fn is_past_last_order(&self) -> bool {
        self.running_order
            .is_some_and(|index| index >= self.orders().len())
    }

    /// Whether an animation of the running order moves. A pause inside a start
    /// script leaves them moving (VERIFIED, clean-room 263).
    pub fn advances(&self) -> bool {
        self.in_running_order()
            .any(|animation| animation.phase == AnimPhase::Started)
    }

    /// The orders after the running one, as playback reaches them.
    fn later_orders(&self) -> Vec<u32> {
        let mut orders = self.orders();
        match (self.running_order, self.reverse) {
            (Some(index), true) => orders.truncate(index),
            (Some(index), false) => {
                orders.drain(..orders.len().min(index + 1));
            }
            (None, _) => {}
        }
        if self.reverse {
            orders.reverse();
        }
        orders
    }

    /// Real time until playback calls the next `OnPlay` or `OnFinished` of an
    /// animation, loops or finishes. `None` when playback is frozen.
    pub fn time_to_next_script(&self) -> Option<std::time::Duration> {
        if self.speed_multiplier <= 0.0 {
            return None;
        }
        let real_seconds = self.animation_time_to_next_script() / self.speed_multiplier;
        Some(std::time::Duration::from_secs_f64(real_seconds))
    }

    fn animation_time_to_next_script(&self) -> f64 {
        let (mut next, mut order_begins) = self.running_order_script_and_end();
        for order in self.later_orders() {
            let mut length = 0.0_f64;
            for animation in self.animations.iter().filter(|a| a.order == order) {
                let left = animation.time_left(self.reverse);
                length = length.max(left);
                if animation.has_on_play {
                    next = next.min(order_begins);
                }
                if animation.has_on_finished {
                    next = next.min(order_begins + left);
                }
            }
            order_begins += length;
        }
        next.min(order_begins)
    }

    /// Animation time until the first `OnFinished` of the running order, and
    /// until its end.
    fn running_order_script_and_end(&self) -> (f64, f64) {
        let (mut next, mut end) = (f64::INFINITY, 0.0_f64);
        let started = |animation: &&AnimState| animation.phase == AnimPhase::Started;
        for animation in self.in_running_order().filter(started) {
            let left = animation.time_left(self.reverse);
            end = end.max(left);
            if animation.has_on_finished {
                next = next.min(left);
            }
        }
        (next, end)
    }
}
