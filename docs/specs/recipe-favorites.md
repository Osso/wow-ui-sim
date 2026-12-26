# Recipe favorites

## Scope

Retail 12.1.5 publishes `C_TradeSkillUI.IsRecipeFavorite` and
`SetRecipeFavorite`. The pinned `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsRecipeSchematicForm.lua:460`
uses the getter, and `Blizzard_Professions.lua:843-851` uses the `favorite`
field of recipe information to build the favorites group. The selected Retail
`Blizzard_Professions.toc` loads the templates as a dependency. The generated
`TradeSkillUIDocumentation.lua:1327-1335` declares the favorite-event payload.
The API members themselves are not declared in the pinned generated docs.

**VERIFIED (PTR 12.1.7.70668 R85):** Native handler records map
`IsRecipeFavorite` and `SetRecipeFavorite` to their handlers, and their
verified wrapper contracts match Retail WM83. **INFERRED (PTR 12.1.7.70668):**
The neighboring method records place them in `C_TradeSkillUI`; exact Game/Glue
routing remains UNKNOWN.

PTR 70493 `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsRecipeSchematicForm.lua:469`
consumes `IsRecipeFavorite` during original crafting-form initialization.

**INFERRED (Forever 70707):** the same selected
`Blizzard_ProfessionsRecipeSchematicForm.lua:469` consumer and its favorite
checkbox (`:160`) need `IsRecipeFavorite`/`SetRecipeFavorite`, so Forever
publishes the shared Retail model. Native Forever publication is not verified.
**VERIFIED:** this consumer needs the API.

**VERIFIED (Retail WM83):** `HasFavoriteOrderRecipes` is registered on Retail.
**UNKNOWN (PTR 12.1.7.70668):** Native publication is not established. Its PTR
simulator registration is **INFERRED** from the PTR 70493 consumers
`TradeSkillUIDocumentation.lua:897` and
`ProfessionsCrafterOrderPage.lua:434,523`; the handler body does not prove
publication.

## Contract

- Numeric or numerically convertible recipe IDs are truncated to signed
  32-bit integers; invalid arguments and overflow produce the WM83 usage and
  overflow errors. The setter uses Lua truth conversion for its second argument.
- The getter returns one Boolean for a catalog recipe and zero values for an
  unknown recipe. Unlearned status alone does not make a cached recipe unknown.
- The setter returns no values. **VERIFIED (clean-room answer 236, d; Retail,
  PTR, Forever):** it does not use the profession of the window and does not
  wait for a data source change. A recipe that the player's data does not have,
  and an equal value, change nothing and are no error. **INFERRED:** that data has
  each catalog recipe, learned or not, of each profession that the player did not
  abandon.
- `IsRecipeFavorite` and `GetRecipeInfo().favorite` read one per-recipe model.
  Initially all favorites are false; this is an **EMULATED** default, not a
  claim about a live character's preferences. The simulator does not persist
  favorites across UI reload or process restart.
- Changed writes queue `TRADE_SKILL_FAVORITES_CHANGED` with `(favorite, recipeID)`.
  Delivery is deferred to a later update tick. Equal pending pairs coalesce;
  opposite values remain separate, in order. The favorites queue is drained
  before the separate recipe-list update marker. **INFERRED (Forever audit 34):**
  a changed favorite requests the shared deferred list update, so the original
  panel adds or removes the Favorites group without a search change. Unchanged
  writes do not request a list update. **INFERRED:** a favorite of a profession
  that is not open requests none, and none during a data source change, which
  sends its own. **UNKNOWN:** exact native rebuild timing.
- `HasFavoriteOrderRecipes` also reads this model; see
  [favorite order recipes](profession-tab-state-favorite-orders.md).
  The separate `firstCraft` field is described in
  [recipe first craft](recipe-first-craft.md).
- The update-tick boundary and immediate agreement of the two read APIs are
  simulator choices. Exact native delay and display-cache timing are unknown.
  Network submission, server acceptance and account-sharing behavior are not
  modeled.

## Evidence and tests

WM83 statically traced Retail 12.1.5 build 70688 registration, argument
conversion, local entry update, display projection, and the two separate event
queues. Initial preference and reload persistence were not established.
`tests/recipe_craftable_bag_refresh.rs` exercises the original favorite button,
Favorites heading and duplicate row for Copper Chain Pants and Fel Iron Plate
Gloves, including the search-refresh control.
`tests/workarounds_professions.rs` exercises the selected Blizzard favorites
provider, per-recipe reads and writes, argument conversion, coalescing, event
ordering, unknown IDs and the emulated reload policy. The local catalog has no
unlearned recipe fixture, so that native boundary is not independently tested.
`tests/professions_api.rs` asserts a favorite set during a data source change,
one of a profession that is not open, and one that the player's data does not have.
