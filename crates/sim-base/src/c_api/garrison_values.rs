use crate::global_strings::get_global_string;

/// A duration as the garrison shows it: at most two units, the smaller one only when it counts.
pub fn duration_text(seconds: i64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    let (name, first, second) = match (days, hours % 24, minutes % 60) {
        (0, 0, 0) => ("GARRISON_DURATION_SECONDS", seconds, 0),
        (0, 0, minutes) => ("GARRISON_DURATION_MINUTES", minutes, 0),
        (0, hours, 0) => ("GARRISON_DURATION_HOURS", hours, 0),
        (0, hours, minutes) => ("GARRISON_DURATION_HOURS_MINUTES", hours, minutes),
        (days, 0, _) => ("GARRISON_DURATION_DAYS", days, 0),
        (days, hours, _) => ("GARRISON_DURATION_DAYS_HOURS", days, hours),
    };
    get_global_string(name)
        .unwrap_or_default()
        .replacen("%d", &first.to_string(), 1)
        .replacen("%d", &second.to_string(), 1)
}
