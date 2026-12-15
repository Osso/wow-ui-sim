# Anonymous XML frame bindings

- [x] INFERRED: Retail and Forever must not publish simulator-generated frame names for unnamed XML children, template children, or bar, thumb and color selector textures. Keep named children public even if their names resemble internal names.
- [x] Keep parent keys, scripts, and the explicit `$parent` name substitution through anonymous wrappers intact.
- [x] Do not forward descendant keys through anonymous frames created by Lua inside a template handler. Bind SimpleHTML fonts and empty button slots even if the owner is unnamed.
- [x] Keep other profiles unchanged.

`tests/wowless_anonymous_frames.rs` checks object identity and global enumeration, including the runtime template path. This contract concerns child creation, not root XML lifecycle order.
