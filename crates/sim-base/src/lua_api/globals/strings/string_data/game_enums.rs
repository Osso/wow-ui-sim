// ============================================================================
// Item Quality Colors Data (for register_item_quality_colors)
// ============================================================================

/// (quality_index, r, g, b, hex)
pub const ITEM_QUALITY_COLORS_DATA: &[(i32, f64, f64, f64, &str)] = &[
    (0, 0.62, 0.62, 0.62, "ff9d9d9d"), // Poor (gray)
    (1, 1.00, 1.00, 1.00, "ffffffff"), // Common (white)
    (2, 0.12, 1.00, 0.00, "ff1eff00"), // Uncommon (green)
    (3, 0.00, 0.44, 0.87, "ff0070dd"), // Rare (blue)
    (4, 0.64, 0.21, 0.93, "ffa335ee"), // Epic (purple)
    (5, 1.00, 0.50, 0.00, "ffff8000"), // Legendary (orange)
    (6, 0.90, 0.80, 0.50, "ffe6cc80"), // Artifact (light gold)
    (7, 0.00, 0.80, 1.00, "ff00ccff"), // Heirloom (light blue)
    (8, 0.00, 0.80, 1.00, "ff00ccff"), // WoW Token
];
