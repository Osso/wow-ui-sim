# Personal resource display game rule

## What it must do

- [ ] Retail, PTR, Forever, Mists, Era and Anniversary `C_GameRules.IsPersonalResourceDisplayEnabled()` return one boolean: false when `PersonalResourceDisplayDisabled` is true (Retail rule 129); otherwise the effective `nameplateShowSelf` setting controls the result.
- [ ] A missing disabling rule is false. Ordered nonzero numeric rule values are true; zero and NaN are false. An absent setting uses the recovered cached default false.
- [ ] The original personal-resource frame reflects the decision in `UpdateShownState`. Its Edit Mode startup update completes and applies the authored bar heights.

- [ ] Wrath has no such function. **VERIFIED:** the Wrath files have no generated documentation, and no Wrath vendor file calls it.

## Best-guess basis

**VERIFIED:** the generated `GameRulesDocumentation.lua` of the six clients above declares the function, and their `Blizzard_PersonalResourceDisplay.lua` calls it. **VERIFIED:** PTR 12.1.7 has the Retail decision (clean-room request 87). **INFERRED:** Mists, Era and Anniversary use it.

Retail `Blizzard_APIDocumentationGenerated/GameRulesDocumentation.lua:231` declares the boolean and identifies the CVar. `Blizzard_PersonalResourceDisplay/Blizzard_PersonalResourceDisplay.lua:176` consumes it. The WM23-rules build 70688 handoff provides the local game-rule/CVar decision and conditional emulation of boolean publication; no live-client result is claimed.

Forever 1.60.1.70707 `GameRulesDocumentation.lua:258–265` declares the same boolean and decision inputs. `Blizzard_PersonalResourceDisplay.lua:191` calls it during the original Edit Mode setting update; an absent predicate interrupts this update before the authored height settings are applied. The shared decision is inferred for Forever; exact native rule evaluation remains unverified.

## Implementation inventory

- `crates/sim-system/src/c_api/game_rules_personal_resource.rs`: decision over the existing game-rule and CVar state.
- `src/c_api/c_game_rules/register.rs`: registration on every client but Wrath.

## Tests asserting this spec

- `tests/personal_resource_game_rule.rs`: predicate on each client; original Retail frame visibility through CVar and rule transitions.
- `tests/personal_resource_display_fill.rs`: original startup geometry and emitted fills with changing health and power on Retail and Forever.

## Known gaps

- [ ] Live CVar object and cached-setting update timing, native treatment of unmodeled rule types, and extra arguments remain unverified. The simulator reads the effective CVar string as an integer.
