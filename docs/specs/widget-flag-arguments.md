# Flag arguments of widget methods

## What it must do

- [ ] A widget setter reads an on/off argument by its Lua truth: `nil`, `false` and an absent argument are off; each other value, also `0` and `""`, is on. VERIFIED for `resetTexCoords` of `SetAtlas` on Retail, PTR, Forever and Mists (clean-room answer 450, part 4). INFERRED for the other setters and clients; stock classic code calls `SetDesaturated(1)` and `SetNumeric(1)`.

## How it is tested

- `tests/methods_texture.rs::widget_flags_follow_lua_truth`

## Implementation

- `src/lua_api/frame/methods/widgets/shared.rs` — `val_to_bool`, `bool_arg`
