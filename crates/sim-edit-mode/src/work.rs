//! Test counters for work that must stay linear.

thread_local! {
    static PARSE_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SYSTEM_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SETTING_WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static EQUALITY_COMPARISONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn record_parse_attempt() {
    PARSE_ATTEMPTS.with(|count| count.set(count.get() + 1));
}

pub(crate) fn record_system_read() {
    SYSTEM_READS.with(|count| count.set(count.get() + 1));
}

pub(crate) fn reset_parse_attempts() {
    PARSE_ATTEMPTS.with(|count| count.set(0));
}

pub(crate) fn parse_attempt_count() -> usize {
    PARSE_ATTEMPTS.with(std::cell::Cell::get)
}

pub(crate) fn system_read_count() -> usize {
    SYSTEM_READS.with(std::cell::Cell::get)
}

pub(crate) fn reset_system_reads() {
    SYSTEM_READS.with(|count| count.set(0));
}

pub(crate) fn record_setting_work(amount: usize) {
    SETTING_WORK.with(|count| count.set(count.get() + amount));
}

pub(crate) fn reset_setting_work() {
    SETTING_WORK.with(|count| count.set(0));
}

pub(crate) fn setting_work_count() -> usize {
    SETTING_WORK.with(std::cell::Cell::get)
}

pub(crate) fn record_equality_comparison() {
    EQUALITY_COMPARISONS.with(|count| count.set(count.get() + 1));
}

pub(crate) fn reset_equality_comparisons() {
    EQUALITY_COMPARISONS.with(|count| count.set(0));
}

pub(crate) fn equality_comparison_count() -> usize {
    EQUALITY_COMPARISONS.with(std::cell::Cell::get)
}
