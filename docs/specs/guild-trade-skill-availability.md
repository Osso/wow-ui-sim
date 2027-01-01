# Guild trade-skill availability

Retail `TradeSkillUIDocumentation.lua:908` and Forever `:923` declare the no-argument, boolean `C_TradeSkillUI.IsGuildTradeSkillsEnabled`. Both selected `Blizzard_Communities/CommunitiesMemberList.lua:165` use it to decide whether to offer the profession view of the guild roster.

## What it must do

- [ ] INFERRED host input: `A_Admin.SetGuildTradeSkillsEnabled(enabled)` stores a boolean observation; unsupplied state is false. The original menu includes or omits the Profession option according to the observation.
- [ ] INFERRED host input: `A_Admin.SetGuildRecipeLine(skillLineID, available)` tells of which professions the guild has recipes. `CanViewGuildRecipes(skillLineID)` reads it, and the roster shows its "All recipes" button by it.
- [ ] On Retail, PTR and Forever `ViewGuildRecipes(skillLineID)` opens the profession window for the guild (VERIFIED, answer 543: no value, and nothing happens for another line). `C_TradeSkillUI.IsTradeSkillGuild()` is then true until the window closes or the player opens a profession. INFERRED: the window lists the same recipes as that of the player, because no roster of guild recipes is modeled.
- [ ] Mists, Era and Anniversary have the same query and the same input; Wrath has neither.
- [ ] No client has the globals `GetProfessionSkillLineID` and `GetTradeSkillTexture` (wowless lists).

## Implementation inventory

- `crates/sim-items/src/c_api/guild_trade_skills.rs` — availability query and validated host input.

## Tests asserting this spec

- `tests/social_restriction_consumers.rs` — selected guild menu.
- `tests/vanilla_trade_skill_api.rs` — the classic clients.

## Known gaps (current cycle)

- [ ] Native service authorization and refresh notifications are unverified.

## Out of scope

- Guild profession service access, roster retrieval, and crafting permissions.
