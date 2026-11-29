# Forever summoned pet presentation (70707)

INFERRED from `PetInfoDocumentation.lua:11,26,36,48,57,82,93,150` and unchanged `Blizzard_FrameXML/PetHappiness.lua:38-49,102`. `Blizzard_FrameXML.toc:154` selects the mainline consumer on Camelot.

## What it must do

- [ ] Read the summoned pet's happiness, diet, loyalty, talent tree, training points and scene from supplied scenario state; food eligibility depends on the current pet and supplied edible items.
- [ ] Return no happiness or loyalty/talent values when those observations are absent; zero scene means no supplied scene, not a native model ID.
- [ ] Apply assist mode to the summoned pet and publish the pet bar update.

## Implementation inventory

- `src/c_api/c_pet_forever.rs` — Forever publication and input projections.

## Tests asserting this spec

- `tests/pet_stats.rs` — `forever_pet_presentation_tracks_summoned_state`.

## Out of scope

Native food eligibility rules and default DB2 model-scene selection remain unknown.
