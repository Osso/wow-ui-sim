# Click-binding interaction profile

`C_ClickBindings` exposes per-environment interaction bindings for secure unit clicks. The initial unmodified LeftButton target / RightButton context-menu entries are **inferred simulator policy**, not native-verified defaults.

## What it must do

- [x] Report interaction bindings for unmodified left and right clicks; report no binding for an unassigned button/modifier pair.
- [x] Return `ClickBindingInfo` entries with numeric `type`, numeric `actionID`, string `button`, and numeric `modifiers`, without exposing mutable stored entries.
- [x] Replace the active profile through `SetProfileByInfo`, use it for binding/effective-button queries, and restore defaults through `ResetCurrentProfile`.
- [x] Let unchanged Blizzard `SecureUnitButton_OnClick` target player and party units through the default profile.
- [ ] **INFERRED:** The original secure unit button reads the same profile that the host supplies. A left click targets the selected unit only while the matching targeting assignment is active.
- On Retail and Forever, start the assigned known spell on the original secure button's resolved unit without changing player selection. Keep the recipient through timed completion. Do not retarget an unresolved unit to the current target.
- Keep the original unit button responsible for interaction clicks, including target and context menu.

## How it works

- See [Lua API](../lua-api.md) for environment initialization and C API boundaries.

## Implementation inventory

- `src/c_api/c_click_bindings.rs` — per-environment profile lookup and Rust spell-click execution.
- `src/lua_api/globals/combat_verbs.rs` and `src/lua_api/cast_completion.rs` — explicit spell recipient at start and completion.
- `src/lua_api/env_init/mod.rs` — registers the modeled profile.
- `src/lua_api/globals/real/modifier_keys.rs` — Retail and Forever `MakeModifiers` model backed by modifier-key state.
- `src/lua_api/workarounds/temporary/click_bindings_defaults.rs` — legacy-profile modifier fallback and other temporary click-binding gaps.

## Tested scope

- `tests/workaround_consumer_models.rs` checks stock targeting with the host profile switched between two mouse buttons. **VERIFIED (pinned source):** `Blizzard_FrameXML.toc:34` (Retail) and `:35` (Forever) select `SecureTemplates.lua`; Retail `:844–875` and Forever `:841–872` route clicks through `GetBindingType`. `ClickBindingsDocumentation.lua:39–77,89–103` declares profile queries and mutations on both pins.

- `tests/make_modifiers.rs` exercises Shift+Alt and Control-only inputs through `A_Admin` and the Retail/Forever Rust provider.

- Commit `c00f44d0e`: profile queries, replacement, copied results, effective-button mapping, and reset: 2/2; unchanged Blizzard `SecureUnitButton_OnClick` targets `player` and `party1`: 1/1.
- Commit `dfcacefbe` replaces the handpicked fixture startup list with production Blizzard Game-screen discovery/loading. Independent inspection of `/tmp/wow-unit-frame-bug/click-production-fixture.log` records `blizzard_full_ui_click_chain_targets_and_casts` PASS 1/1: PlayerFrame and PartyFrame target their units, and spell/action paths cast Flash of Light. The PlayerFrame assertion has no direct `TargetUnit` fallback.
- The owned prior-release probe `/tmp/wow-unit-frame-bug/aura-global/probe.txt` records PlayerFrame `target` and `menu` attributes. Those attributes are supporting configuration evidence, not separate GUI or native proof.
- Final bounded local Forever GUI evidence is recorded in [[final-unit-frame-click-aura-proof]]: clicking PlayerFrame selected Uther with the matching player GUID and zero hook/final errors. This is simulator-local GUI evidence, not native proof or broad hit-testing coverage.
- Retail `/tmp/retail-regression/native-input-app.json` uses application debug-key and internal hit-tested-mouse endpoints, not native physical input. It opens/closes/reopens Character, opens/closes Social and Talents, opens Talents through the PlayerSpells microbutton, and shows Head/Shoulder tooltips. `mainhand-close-popup.json` identifies the intercepting `OnShow` upvalue as CraftSim's `PATCH_NOTES`; hit-testing its close button then `CharacterMainHandSlot` shows a nonempty GameTooltip, and `OnLeave` hides it. Its stdout/stderr contain no Lua error line. No simulator or vendor change is indicated; the earlier Ellesmere guess is disproven.

### Spell click evidence

- **VERIFIED (cached Retail and Forever UI):** `ClickBindingsDocumentation.lua:26–36` declares the restricted, no-return `ExecuteBinding(targetToken, button, modifiers)` call and its secret-argument policy. The selected `Blizzard_FrameXML.toc` entries load `SecureTemplates.lua`; Retail line 856 and Forever line 853 pass the modified unit token for spell, macro, and pet-action entries.
- **VERIFIED (cached editor, R88h204):** the editor checks whether a dragged spell can bind and clears conflicting displayed assignments before Save. This is not evidence for which record wins if duplicate assignments reach native execution.
- **INFERRED (simulator):** a secure click resolves the supplied token and executes a known spell through the simulator's ordinary spell model. Unknown spell IDs and unresolved tokens do not cast. Interaction bindings still use the original secure unit handler; macro and pet-action execution remain unmodeled.
- `tests/click_targeting.rs` supplies two different spell/button/recipient combinations through the original handler and checks a heal after the selected target changes.

## Known gaps (current cycle)

- [x] **INFERRED R88g9 (native evidence pending):** `MakeModifiers` reads modeled Shift, Control, and Alt state and encodes them as bits 1, 2, and 4. Exact combinations are asserted for two distinct inputs.
- [ ] Native modifier-bit assignments remain unverified.
- [ ] Broader GUI hit-testing coverage remains unverified: current retail app-endpoint evidence is not native physical input. MainHand close/hover/leave is bounded application-dispatch proof only.
- [ ] The target-aura `OnUpdate` root cause is outside the click-chain contract; see [[target-aura-private-count]].

## Out of scope

- Macro and pet-action execution; full click-casting UI; persistence and native default-profile conformance.
- **UNKNOWN:** the native execution outcomes for unresolved recipients or unsupported actions, and duplicate-binding precedence outside the stock editor.

## Modifier labels

- **VERIFIED (Retail 70783 and Forever 70707):** `InputDocumentation.lua` declares `GetStringFromModifiers`; the Click Binding UI TOC selects `Blizzard_ClickBindingUI.xml`, which loads `Blizzard_ClickBindingUI.lua`. The binding row at lines 214–242 formats the returned modifier label with the mouse button.
- **INFERRED:** the existing Shift, Control, and Alt mask bits (1, 2, 4) select the corresponding localized key names, in that order, joined with a hyphen. No active bit gives an empty string. The exact native combined ordering and handling of unknown bits are UNKNOWN.
