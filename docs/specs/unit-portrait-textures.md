# Unit portrait textures

Portrait setters apply art for a unit identity or a creature display ID. See [Lua API](../lua-api.md) for the simulator boundary.

## What it must do

- [ ] **INFERRED:** Every client uses the supplied texture for the resolved unit GUID. A portrait refresh must replace the previous image when that observation changes.
- [ ] **INFERRED:** `SetPortraitTextureFromCreatureDisplayID` uses supplied art for the display ID, independently of unit identity. An unobserved display uses the existing question-mark art. The caller still controls whether to flip the texture.
- [ ] **INFERRED:** Without supplied unit art, preserve the simulator's stock class badge for known player classes with class coordinates, and question-mark art otherwise. These are simulator placeholders, not evidence of native portrait data.
- [ ] `A_Admin.SetPlayerClass` sends `UNIT_PORTRAIT_UPDATE(player)` when the class changes, so each portrait gets the badge of the new class.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/portraits.rs` resolves the unit observation and updates the texture through the existing texture API.

## Tests asserting this spec

- `tests/workaround_consumer_models.rs`: the original Character micro button refreshes two supplied images on `UNIT_PORTRAIT_UPDATE`.
- The same test file checks two supplied creature display portraits through Retail's original Stable slot.

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Native portrait masking, unresolved-unit or unobserved-display behavior, and portrait rendering for secret identities.

## Out of scope

- Generating 3D portrait images. The simulator consumes supplied texture file IDs.

**VERIFIED (pinned source):** Retail `Blizzard_MicroMenu_Mainline.toc:10` and Forever `Blizzard_MicroMenu.toc:6` select `Mainline/MainMenuBarMicroButtons.lua`. `CharacterMicroButtonMixin.OnEvent` calls `SetPortraitTexture` there (Retail 553–562; Forever 609–618). `UnitDocumentation.lua` declares the setter (Retail 563–572; Forever 572–581).

**VERIFIED (pinned source):** Retail `Blizzard_StableUI.toc:2–5` selects `Blizzard_StableUI.lua`; `StableActivePetButtonTemplateMixin.SetPet` at lines 600–610 sends `petData.displayID` to the helper at lines 84–87, which sets the portrait before flipping its coordinates. `UnitDocumentation.lua` declares the creature setter (Retail 575–583; Forever 584–592).
