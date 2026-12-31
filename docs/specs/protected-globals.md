# Protected global calls

Some functions refuse add-on code. One table, `RULES` in `src/lua_api/globals/real/protected_globals.rs`, gives for each function the kind of the refusal and its place before or after the arguments.

## Basis

Clean-room answer 554 read Retail, PTR, Forever and Mists. What it shows is VERIFIED here. Era, Anniversary and Wrath behave like Mists (INFERRED). The other members come from the Warcraft Wiki `World_of_Warcraft_API` tags of 2026-10-31: their membership and kind are best guesses. The mark `HasRestrictions` of the API documentation is a hint only, and no reason to refuse.

| Kind | Refused | Event |
|---|---|---|
| always | each call of add-on code | `ADDON_ACTION_FORBIDDEN` |
| combat lockdown | in combat | `ADDON_ACTION_BLOCKED` |
| input scope | in the world, when no script or binding of a key or a mouse button runs | `ADDON_ACTION_BLOCKED` |
| policy | by state of the server or the account; the simulator has no such state and never refuses | none |

A refused call has no effect, no returns and no Lua error. A refusal in a handler of the report sends no second report. Blizzard code is never refused, also when an event of an add-on call starts it.
 For Logout and Quit, native return behavior is UNKNOWN; the common policy takes precedence over the older session-specific error expectation, so refusal emits the event and returns normally.

## What it must do

- [x] An insecure `TargetUnit` call returns no values, leaves the target unchanged, and emits `ADDON_ACTION_FORBIDDEN` with the addon origin and `TargetUnit()`.
- [x] The Blizzard `GameEvent` consumer shows `ADDON_ACTION_FORBIDDEN` for that event.
- [x] A secure `TargetUnit` call executes normally.
- [x] Insecure `Logout` and `Quit` emit `ADDON_ACTION_FORBIDDEN`, return normally and leave session state unchanged; secure calls retain their transitions.
- [x] Insecure direct and callback-mediated `securecall` invocations cannot launder protected calls.
- [x] Insecure `SetBinding` executes outside combat, but in combat returns no values, leaves the binding unchanged, and emits `ADDON_ACTION_BLOCKED` with origin and `SetBinding()`.
- [x] Classic (clean room request 105, VERIFIED on Mists, INFERRED on Wrath, Era and Anniversary): a tainted `C_Macro.RunMacroText` call emits `ADDON_ACTION_FORBIDDEN` in and out of combat, before the argument checks, and returns nothing. The Wrath global `RunMacroText` does the same (INFERRED).
- [x] Classic, same evidence: a tainted `RunMacro` call for a macro that does not exist returns without an event. For a macro that exists it emits `ADDON_ACTION_FORBIDDEN`.
- [x] Wrath: the global `UseItemByName` has the policy of `C_Item.UseItemByName` (INFERRED).
- [ ] Mists: `JoinWorldPVPQueue` of add-on code sends `ADDON_ACTION_FORBIDDEN` and joins nothing (VERIFIED, answer 535).
- [ ] Retail, PTR and Forever: `C_HousingCatalog.HousingMarketActionAddToCart`, `ClearCart`, `RemoveFromCart` and `ViewInStore` refuse add-on code before the arguments. For secure code they return nothing and change no cart (VERIFIED on Retail and Forever, answer 570; INFERRED on PTR).
- [ ] Retail, PTR and Forever: `JoinArena`, `JoinRatedSoloShuffle` and `C_PvP.JoinRatedBGBlitz` refuse add-on code before the check of the role (VERIFIED on Retail and Forever, answers 508 and 541; INFERRED on PTR). So does `C_PetInfo.PetAssistMode` (VERIFIED on Retail, WM35; INFERRED on PTR and Forever).
- [ ] Forever: `C_CharacterServices.IsRealmlessRealmSelectionEnabled` refuses add-on code (VERIFIED, answer 548; that the event is `ADDON_ACTION_FORBIDDEN` is INFERRED).
- [ ] `UseWorldMapActionButtonSpellOnQuest` of add-on code needs the input scope, before its argument (VERIFIED on Retail and Forever, answer 543: reason 2; INFERRED on the other clients).
- [ ] In combat, `SetPropagateKeyboardInput` refuses add-on code on every frame, before the check of the receiver and the argument.
- [ ] In combat, add-on code cannot use the binding and override-binding setters, `ClearOverrideBindings`, `LoadBindings`, `SaveBindings`, `CreateMacro`, `EditMacro`, `DeleteMacro`, `C_NamePlate.SetNamePlateSize`, `SetRaidSubgroup`, `SwapRaidSubgroup`, `CancelUnitBuff`, `C_EquipmentSet.UseEquipmentSet` and `C_PetJournal.SummonPetByGUID`. `C_PartyInfo.ConvertToParty` refuses on Retail, PTR and Forever, and not on Mists. `C_PartyInfo.ConvertToRaid` and `C_PartyInfo.ConfirmConvertToRaid` do the same (INFERRED from `ConvertToParty`).
- [ ] In combat, `SetMouselookOverrideBinding` refuses add-on code after it read the key (VERIFIED on Retail, Forever and Mists, answer 549; INFERRED on PTR, Era and Anniversary). Wrath does not have it.
- [ ] Retail, PTR and Forever: in combat, `C_SpecializationInfo.SetSpecialization` sends the error `ERR_AFFECTING_COMBAT` to add-on code and to secure code, and starts no cast (VERIFIED, 554). That it returns false is INFERRED. The rule of Mists is UNKNOWN.
- [ ] In combat, `PickupInventoryItem` refuses the slots 0 to 18 only, and `UseContainerItem` refuses only a use that equips the item.
- [ ] In combat, `C_Item.EquipItemByName` and the global `EquipItemByName` refuse add-on code (VERIFIED on Retail, WM44-B; INFERRED on the other clients). Without a slot, the check comes after the item is on the cursor, and it stays there.
- [ ] In combat, `SetUIVisibility(false)` is refused and `SetUIVisibility(true)` is not.
- [ ] In combat, `CheckInteractDistance`, and on Retail `C_Item.IsItemInRange`, refuse a unit that exists and is friendly. That the relation is "friendly" is INFERRED.
- [ ] In combat, `SetCVar` and `SetCVarBitfield` refuse only the CVars with the combat flag: no value, no write, no `CVAR_UPDATE`, and no Lua error. Flagged: `daltonize`, `colorblindWeaknessFactor`, `colorblindSimulator`, `loadDeprecationFallbacks`, and on Retail, PTR and Forever `latestSplashScreen`.
- [ ] In the world, `C_UI.Reload` and `ReloadUI` of add-on code run in `PreClick`, `OnClick`, `PostClick` and click bindings of a real input. `Button:Click()` is not refused and gives no input scope. A timer or an `OnUpdate` after the click has none.
- [ ] `DeleteCursorItem` of add-on code runs in the same input scope, and once for each script of an input: a call that passes ends the scope (VERIFIED, 554). That it is the scope of `C_UI.Reload`, and the event, are INFERRED.
- [ ] On Forever, a `SetCVar` of `InputDeviceInterfaceStyle` asks for its reload with the same check.
- [ ] Apply the same policy to the other registered names in the community list, without publishing missing functions.

## How it works

- See [Lua API](../wiki/systems/lua-api.md).

## Implementation inventory

- `src/lua_api/globals/real/protected_globals.rs`: the rules, and the checks before and after the arguments.
- `src/c_api/cvar_combat_policy.rs`: the CVars.
- `src/lua_api/env_events.rs`, `src/lua_api/key_dispatch.rs`: the input scope.
- `src/lua_api/env_init/mod.rs`: installs the policy during environment initialization.
- `src/lua_api/globals/real/mod.rs`: registers the module.

## Tests asserting this spec

- `tests/spell_macro_verbs.rs`: the macro calls on Classic.
- `tests/wrath_macro_commands.rs`: `UseItemByName` on Wrath.
- `tests/protected_call_kinds.rs`: each kind and order, on every client.
- `tests/patch_10_2_5_secure_cvars.rs`, `tests/patch_5_4_8_combat_restrictions.rs`: the CVar writes on Retail.
- `tests/protected_globals.rs`: loader-tainted addon, original Blizzard popup consumer, secure calls and combat binding behavior on Retail and PTR.

## Known gaps (current cycle)

- [ ] A refused call from a running macro emits `ADDON_ACTION_FORBIDDEN`, not `MACRO_ACTION_FORBIDDEN` (VERIFIED on Mists for the macro source). The taint model has no macro source.
- [ ] Retail, PTR and Forever do not refuse a tainted `C_Macro.RunMacroText`; request 105 did not read those clients.
- [ ] UNKNOWN, kept as before: combat lockdown of `C_PetJournal.SummonRandomPet`, `CancelSpellByName`, `LearnTalents`, `RemoveTalent`, `UnlearnSpecialization`, and `C_Map.OpenWorldMap`.
- [ ] UNKNOWN: the relation in `C_Item.IsItemInRange` on PTR, Forever and the classic clients, which refuse every unit.
- [ ] UNKNOWN: the combat flag of the CVars from the notes of the patches 5.4.8 and 10.2.5. Retail and PTR refuse them.
- [ ] UNKNOWN: which scripts other than the click scripts give the input scope. The other mouse and key scripts and typed slash commands give it here.
- [ ] UNKNOWN: the state that lets the client refuse `SendChatMessage` and `DoCountdown`. They always run.
- [ ] Known difference: `PreClick`, `OnClick` and `PostClick` each start their own input scope, so each can delete one item. The second branch of the client, a stored source marker (554), is not modeled.
- [ ] Exact native protection membership and event payload text remain unknown.
- [ ] 126 of the 188 names in the rule table rest on the community list only: a best guess. 228 more names carry the `HasRestrictions` mark or the list tag and are not refused; the mark is no proof (554).
- [ ] Protection lists can differ between client builds and profiles; the community list is not native proof for each build.
- [ ] Test the remaining registered names and profile-specific exposure.
