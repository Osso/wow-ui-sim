//! Wrath (3.3.5a) client-profile compatibility layer.
//!
//! This module is compiled for non-retail profiles that need pre-mainline
//! compatibility helpers. Retail builds never see it; Mists, Era, and
//! Anniversary reuse the shared frame-method stubs; the rest is Wrath only.
//!
//! Contents:
//! - `frame_methods` — Rust-side frame method stubs (`SetBackdropColor`,
//!   `SetBackdropBorderColor`, `IgnoreDepth`, `SetPlayerTextureHeight`) that
//!   legacy addons call directly on Frame; retail moved these to
//!   `BackdropTemplateMixin`.
//! - `backdrop` — Wrath-only frame backdrops (methods and XML `<Backdrop>`).

#[cfg(feature = "client-wrath")]
pub mod backdrop;
