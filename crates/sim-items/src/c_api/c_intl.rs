//! C_Intl locale storage, ICU4X text operations, and ICU4C number formatting.
//!
//! Published where the pinned `Blizzard_APIDocumentationGenerated/IntlDocumentation.lua`
//! declares `C_Intl`: Retail 12.1.5+ and Forever 1.60.1 (the Forever and Retail
//! files are byte-identical). Retail 12.0.5 and older epochs keep it absent.

/// Applies the C_Intl publication gate to each item.
macro_rules! intl_published {
    ($($item:item)*) => {
        $(#[cfg(modern_retail_api)] $item)*
    };
}

intl_published! {
    pub mod currency_metadata;
}
