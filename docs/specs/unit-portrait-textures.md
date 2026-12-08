# Unit portrait textures

`SetPortraitTexture` applies portrait art for the current identity of a unit token. See [Lua API](../lua-api.md) for the simulator boundary.

## What it must do

- [ ] **INFERRED:** Retail and Forever use the supplied texture for the resolved unit GUID. A portrait refresh must replace the previous image when that observation changes.
- [ ] **INFERRED:** Without supplied art, preserve the simulator's stock class badge for known player classes with class coordinates, and question-mark art otherwise. These are simulator placeholders, not evidence of native portrait data.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/portraits.rs` resolves the unit observation and updates the texture through the existing texture API.

## Tests asserting this spec

- `tests/workaround_consumer_models.rs`: the original Character micro button refreshes two supplied images on `UNIT_PORTRAIT_UPDATE`.

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Native portrait masking, unresolved-unit behavior, and portrait rendering for secret identities.

## Out of scope

- Generating 3D portrait images. The simulator consumes supplied texture file IDs.

**VERIFIED (pinned source):** Retail `Blizzard_MicroMenu_Mainline.toc:10` and Forever `Blizzard_MicroMenu.toc:6` select `Mainline/MainMenuBarMicroButtons.lua`. `CharacterMicroButtonMixin.OnEvent` calls `SetPortraitTexture` there (Retail 553–562; Forever 609–618). `UnitDocumentation.lua` declares the setter (Retail 563–572; Forever 572–581).
