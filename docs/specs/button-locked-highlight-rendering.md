# Button locked-highlight rendering

An enabled Button or CheckButton draws its shown HighlightTexture slot while it is locked or has the mouse over it, also while pushed. The shown flag belongs to the texture; lock and mouse-over belong to the button. Clean-room answer 229: the flag rules are VERIFIED for Retail 12.1.5.70688, Mists 5.5.4.70631 and Forever 1.60.1.70707; that the disabled state is the excluded state, and that the renderer uses this test for the highlight layer, are INFERRED.

## What it must do

- [x] Lua-created Button `LockHighlight()` or `SetHighlightLocked(true)` emits one highlight quad in a full registry batch without hover.
- [x] Locked hover emits only one highlight quad; `UnlockHighlight()` or `SetHighlightLocked(false)` restores nonhover suppression and single hover emission.
- [x] A hidden ancestor suppresses both locked and hovered highlight emission.
- [x] Unlocked standard HighlightTexture renders on hover, not without hover.
- [ ] A pushed button keeps its highlight (INFERRED). A disabled button draws none, locked or hovered; it resumes once enabled.
- [ ] `LockHighlight`, `UnlockHighlight` and `SetHighlightLocked` change only the button flag: `IsShown()` of the highlight texture does not change (VERIFIED).
- [ ] A highlight texture hidden with `Hide()` draws in no pass, locked or hovered.
- [ ] `SetHighlightAtlas`, and `SetHighlightTexture` with a file (also the same file) or another texture, set the texture to shown again (VERIFIED). `SetHighlightTexture` with the current object does not (VERIFIED). `Texture:SetAtlas` does not change the flag (INFERRED).

## How it works

`button_vis.rs` decides for the regular pass: a `HighlightTexture` slot child draws there only when the button is locked and enabled and the child is shown. Both hover passes use one button predicate (unlocked, enabled, visible ancestors) and skip a hidden child, so a locked and hovered button emits once. No Lua method writes the child's shown flag for lock or hover.

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-gui/src/iced_app/button_vis.rs` — distinguishes a locked standard slot child from generic HIGHLIGHT regions, repairs the early cull, and supplies the shared hover predicate.
- `crates/sim-gui/src/iced_app/strata_emit.rs` — emits registry batches and hover overlays.
- `crates/sim-gui/src/iced_app/render_textures.rs` — emits live hover overlays.
- `crates/sim-gui/src/iced_app/quad_builders.rs` — emits the surviving locked slot child.
- `crates/sim-frames/src/lua_api/frame/methods/misc/highlight.rs` — the lock flag.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/textures.rs` — the setters that set the texture to shown.

## Tests asserting this spec

- `tests/button_state_textures.rs`: `locked_button_highlight_renders_once_without_hover_and_unlock_restores_hover`, `highlight_texture_only_when_hovered`, `highlight_lock_leaves_the_texture_shown`, `explicitly_hidden_highlight_does_not_draw`, `highlight_setters_show_a_hidden_highlight_again`.
- `/tmp/cross-version-locked-highlight-proof.md`: RED is 0/1 (locked nonhover emitted zero quads); committed `204f52235` GREEN is the full `button_state_textures::` group, 9/9.

## Known gaps (current cycle)

The unchecked lines above are not built and not run. Earlier proof (`e545bdcda`, `204f52235`) covered the lock rendering before the pushed-state change.
- [ ] No native client ran. Generic HIGHLIGHT-layer regions draw on hover only; whether a lock also draws them natively is INFERRED from answer 229 and not implemented.

## Out of scope

Generic HIGHLIGHT-layer behavior and the button font under lock or disabled state. Field-only highlights without a standard child are not covered.
