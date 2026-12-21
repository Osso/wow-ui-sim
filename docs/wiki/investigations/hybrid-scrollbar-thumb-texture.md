# Hybrid Scrollbar Thumb Texture

## Summary

`HybridScrollBarTemplate` declares its thumb in Blizzard XML with
`<ThumbTexture name="$parentThumbTexture" ... parentKey="thumbTexture">`.
Retail and Forever create no thumb for a bare Slider. The XML loader creates and binds the declared thumb; legacy profiles can still reuse their synthesized thumb. Clean-room item 39 verifies declaration identity, not competing declarations.

## Root Cause

The runtime template path applied child `<Frames>` and layer textures, but did
not apply slider-specific `<ThumbTexture>` elements. A temporary
HybridScrollBar-specific fallback hid the issue by creating placeholder
children, but those placeholders had no Blizzard file, size, or texcoords.

The regression test also missed the real path because `env_with_shared_xml()`
was looking for the removed `Interface/BlizzardUI` tree. Tests now use the same
Blizzard UI cache path as the simulator and fall back only if the cache is
missing.

## Fix

`apply_thumb_texture()` resolves direct or inherited `<ThumbTexture>` XML,
reuses `parent:GetThumbTexture()` when present, applies texture source, size,
texcoords, color, visibility, global name, and parent key, then binds it through
`SetThumbTexture`. The HybridScrollBar-specific synthetic fallback was removed;
Blizzard XML now creates/configures the scrollbar pieces. An accepted Lua texture binding adopts that texture at `ARTWORK`, sublevel 0, unless it is already installed. File and path assignment creates or reuses the thumb and resets both layer values on every call.

