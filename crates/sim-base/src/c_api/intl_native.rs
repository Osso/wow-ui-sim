/// WoW selector values; the C shim explicitly maps these to ICU's different order.
#[repr(i32)]
#[derive(Clone, Copy, Debug)]
pub enum CurrencyNameStyle {
    Symbol = 0,
    NarrowSymbol = 1,
    Long = 2,
    FormalSymbol = 3,
    VariantSymbol = 4,
}
