/// One telemetry report from the achievement UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AchievementTelemetryEvent {
    ShowAchievements,
    LinkInClub(i32),
    LinkInWhisper(i32),
}
