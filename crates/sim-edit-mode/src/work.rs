//! Test counter for work that must stay linear.

thread_local! {
    static EQUALITY_COMPARISONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
