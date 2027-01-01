# Retail pet commands

Retail 12.1.5 build 70688 native evidence (R88h191) distinguishes the legacy reaction commands, positioning and dismissal requests, and pet capabilities. The selected original consumers are `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:660–711,744–750`, `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1053–1084`, and `Blizzard_PlayerSpells/SpellBook/Blizzard_SpellBookCategory.lua:339–341` (included by `SpellBook/Blizzard_SpellBookFrame.xml:3`). No declaration for these legacy globals was found in the pinned generated Retail API documentation.

The Classic clients use the same model with other stances: see [Classic command globals](classic-command-globals.md).

## What it must do

- [ ] VERIFIED: `PetAggressiveMode` and `PetDefensiveMode` return zero values without changing reaction or firing a pet event. These are preservation cases, not active stance producers.
- [ ] VERIFIED: `PetPassiveMode` and `PetDefensiveAssistMode` request cached reactions 0 and 4 respectively; a supplied ordinary controlled pet accepts the request. The reaction is written before the bar update, including repeated selections. Existing assist remains reaction 3.
- [ ] VERIFIED: accepted follow and stay write their respective local commands before an optional bar update; both clear move-to pending state. VERIFIED: the attack path can reset the cursor after per-unit checks and before request submission, also on rejected attacks. INFERRED: a valid hostile target resolves to an identity for the attack command, and an absent target defaults to the current target.
- [ ] VERIFIED: move-to arms destination selection without taking coordinates. INFERRED: the ordinary summoned pet represents the eligible controlled unit. The simulator records the pending command without inventing a native cursor selector.
- [ ] VERIFIED: abandon defaults to false, dismissible defaults to true, and the ordinary dismissal request can notify `PET_DISMISS_START` with 10000. INFERRED: supplied abandonment and dismissal restriction flags represent the resolved pet's capability checks; an accepted request remains pending until host state changes. No synthetic pet-removal or `UNIT_PET` sequence.
- [ ] VERIFIED: `PetHasSpellbook` shares the `PetHasActionBar` handler; the latter returns false without a first pet identity. The simulator uses the supplied pet icon as its ordinary pet identity and supplied action-slot presence as its eligibility input. The spellbook category separately requires pet spells.

## How it works

- [Pet action and command state](../wiki/systems/action-bars.md)

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/real/pet_bar/commands.rs`: Retail-only command and capability implementations.
- `src/lua_api/globals/real/pet_bar.rs`: projects the cached command and reaction to the action buttons and registers the shared move-to endpoint by profile.
- `crates/sim-base/src/lua_api/sim_substates/mod.rs`: supplied pet capabilities, order and dismissal request.

## Tests asserting this spec

- `tests/pet_assist_consumer.rs`: selected slash-command callbacks, pet action button mixin, pet popup mixins and the load-on-demand spellbook category.

## Known gaps (current cycle)

- [ ] UNKNOWN: exact native linked-unit eligibility, dead-pet and vehicle-seat predicates, attack name lookup and default-target choice, move-to cursor selector and ground-click result, optional notification conditions, server acceptance and dismissal completion/cleanup.

## Out of scope

- World movement, combat execution, server acceptance, and new publication on other profiles.
