//! Edit Mode refresh after a change of the screen size.

use super::WowLuaEnv;

/// Run the vendor broadcast that ends each layout update again.
///
/// Systems such as MicroMenu select their anchor from the screen quadrant of their
/// container, so they need it when the screen gets a new size.
pub(crate) fn invoke_anchor_changed_hooks(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if EditModeManagerFrame
            and EditModeManagerFrame.InvokeOnAnyEditModeSystemAnchorChanged then
            local force = true
            pcall(
                EditModeManagerFrame.InvokeOnAnyEditModeSystemAnchorChanged,
                EditModeManagerFrame,
                force
            )
        end
    "#,
    );
}
