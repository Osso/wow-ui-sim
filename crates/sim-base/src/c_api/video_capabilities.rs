//! R63 video capability inputs, separate from high-resolution textures.
//!
//! Native answer tasklt-a667#110 verifies all five members in Game and Glue on
//! PTR 70668 and Forever 70707. Retail 70688 registers only spell density; the
//! other four exact members are absent, while dynamic aliases remain UNKNOWN.
//! The inspected image bytes are PTR (0, 0, 0, 0, 1), Forever (1, 1, 1, 1, 1),
//! and Retail spell density 1, in the field order below. Holding those image
//! values as environment defaults is INFERRED policy, not a live capability
//! measurement. Ordinary boolean projections are INFERRED: nonzero except for
//! the inverted outline-disabled byte. Forever's no-argument boolean shape is
//! verified; PTR return tails remain UNKNOWN. Other argument behavior is not
//! claimed. These bytes are neither CVars nor renderer/device probes.

use crate::client_profile::{ACTIVE, ClientProfile};
pub mod graphics;
pub use graphics::GraphicsCapabilityInputs;

pub mod monitors;
pub use monitors::GraphicsMonitor;

/// A supplied multisample antialiasing option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultisampleAntialiasingGroup {
    pub msaa_quality: String,
    pub sample_count: i32,
    pub coverage_count: i32,
}

/// Explicit, environment-local video capability inputs. MSAA is a runtime/device
/// capability separate from R60 high-resolution textures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoCapabilityBytes {
    pub linear_enabled_on_start: u8,
    pub outline_disabled: u8,
    pub pbr_water_supported: u8,
    pub secondary_lighting_supported: u8,
    pub spell_visual_density_supported: u8,
    pub multisample_anti_aliasing_groups: Vec<MultisampleAntialiasingGroup>,
    pub cmaa_supported: bool,
    pub cmaa2_supported: bool,
    pub monitors: Vec<GraphicsMonitor>,
    pub graphics: GraphicsCapabilityInputs,
}

impl Default for VideoCapabilityBytes {
    fn default() -> Self {
        let forever = u8::from(ACTIVE == ClientProfile::WowForever);
        Self {
            linear_enabled_on_start: forever,
            outline_disabled: forever,
            pbr_water_supported: forever,
            secondary_lighting_supported: forever,
            spell_visual_density_supported: u8::from(publishes_capabilities()),
            multisample_anti_aliasing_groups: desktop_multisample_groups(),
            cmaa_supported: true,
            cmaa2_supported: true,
            monitors: monitors::single_monitor(),
            graphics: GraphicsCapabilityInputs::default(),
        }
        // Unpublished fields are inert zero host inputs, not native evidence.
    }
}

/// The multisample levels of a normal desktop (INFERRED: the levels depend on the driver).
/// VERIFIED (clean room request 108): Forever offers no level on any hardware.
fn desktop_multisample_groups() -> Vec<MultisampleAntialiasingGroup> {
    if ACTIVE == ClientProfile::WowForever {
        return Vec::new();
    }
    (1..=3)
        .map(|level| MultisampleAntialiasingGroup {
            msaa_quality: format!("{level},0"),
            sample_count: 1 << level,
            coverage_count: 1 << level,
        })
        .collect()
}

pub fn publishes_capabilities() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}
