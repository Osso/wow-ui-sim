/// Explicit host context for testing/feeding the native outer cost gates.
/// Native normal getters use mode 0 with content suppression clear (WM98).
#[derive(Clone, Copy, Debug, Default)]
pub struct SpellTooltipCostContext {
    pub mode: i32,
    pub suppress_content: bool,
    pub attributes_9: Option<u32>,
}
