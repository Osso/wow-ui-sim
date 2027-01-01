# Trade-skill session lifecycle

Opening an original profession panel must establish its active base skill and deliver the data and visibility events. The known profession catalog and the active crafting session are different states. The native event timing and empty-record fields remain INFERRED from the pinned original consumers.

## What it must do

- [x] Before open or after close, `GetBaseProfessionInfo` returns an empty non-nil record with `professionID=0`; opening a known base skill returns its actual profession record. VERIFIED declaration: Forever 70707 `TradeSkillUIDocumentation.lua:130–136` returns a non-nil `ProfessionInfo`. INFERRED empty-record policy.
- [ ] Open 164 (Blacksmithing) and show the original recipe rows; open 186 (Mining) and show its own recipes (Retail and PTR have none) and no Blacksmithing rows. `GetAllRecipeIDs` and `GetFilteredRecipeIDs` list the open profession only; without a session they list all (simulator rule). Reopening 164 restores its visible recipe rows.
- [ ] `C_TradeSkillUI.OpenRecipe` of another profession changes the data source over later ticks, with its own events: [open a tracked recipe](tracked-recipe-open.md).
- [ ] On `OpenTradeSkill`, notify `TRADE_SKILL_LIST_UPDATE`, `TRADE_SKILL_SHOW`, and `TRADE_SKILL_NAME_UPDATE`; on closing an active base session, notify `TRADE_SKILL_CLOSE`. INFERRED event order. VERIFIED consumers: `Blizzard_Professions_Bootstrap.lua:13–20` and `Blizzard_ProfessionsFrame.lua:134–218`.
- [ ] `C_Garrison.CloseGarrisonTradeskillNPC` clears an active supplied NPC trade-skill session and emits `GARRISON_TRADESKILL_NPC_CLOSED` once. With no session, it leaves the state unchanged. INFERRED behavior from the Forever 70707 `GarrisonInfoDocumentation.lua:1092` event and original `Blizzard_ProfessionsFrame.lua:540` call (the API is absent from the Forever generated declarations). Retail 70688 secure-publication data verifies the API's Game publication.

## How it works

- [Lua API](../lua-api.md)
- [Trade-skill recipe filters](trade-skill-recipe-filters.md)

## Implementation inventory

- `crates/sim-base/src/lua_api/state_types/crafting.rs`: active base skill and NPC session state.
- `src/lua_api/globals/missing_surface/professions.rs`: profession reads and session event producers.
- `crates/sim-items/src/c_api/c_garrison_trade_skill.rs`: NPC closure and event publication.

## Tests asserting this spec

- `tests/professions_api.rs::test_base_profession_info`
- `tests/professions_api.rs::original_crafting_page_populates_new_profession_session`
- `tests/professions_api.rs::original_professions_close_notifies_only_open_npc_session`

## Known gaps (current cycle)

- The selected close consumer also calls `C_WowSurvey.TriggerSurveyServe`, which is a separate unresolved service boundary.

## Out of scope

Native Garrison-specific recipe catalogs, crafting orders, surveys, and exact live event timing.
