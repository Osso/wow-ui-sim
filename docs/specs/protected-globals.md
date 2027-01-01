# Protected global calls

Some functions refuse add-on code. One table, `RULES` in `src/lua_api/globals/real/protected_globals.rs`, gives for each function the kind of the refusal and its place before or after the arguments.

## Basis

Clean-room answers 554 and 630 to 633 read Retail, PTR, Forever and Mists. What they show is VERIFIED here. Era, Anniversary and Wrath behave like Mists (INFERRED). The other members come from the Warcraft Wiki `World_of_Warcraft_API` tags of 2026-10-31: their membership and kind are best guesses. The mark `HasRestrictions` of the API documentation is a hint only, and no reason to refuse.

| Kind | Refused | Event |
|---|---|---|
| always | each call of add-on code | `ADDON_ACTION_FORBIDDEN` |
| combat lockdown | in combat | `ADDON_ACTION_BLOCKED` |
| input scope | in the world, when no script or binding of a key or a mouse button runs | `ADDON_ACTION_BLOCKED` |
| chat | while the add-on restriction state "Chat" is active: [chat messaging lockdown](chat-messaging-lockdown.md) | `ADDON_ACTION_BLOCKED` |
| policy | by a state that the simulator does not have, so it never refuses | none |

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
- [ ] Retail, PTR and Forever: in combat, `C_SpecializationInfo.SetSpecialization` with a valid index sends the error `ERR_AFFECTING_COMBAT` to add-on code and to secure code, and starts no cast (VERIFIED, 554 and 633). It returns one false (INFERRED). On Mists the global `SetSpecialization` does the same with zero results (VERIFIED, 633).
- [ ] In combat, `PickupInventoryItem` refuses the slots 0 to 18 only, and `UseContainerItem` refuses only a use that equips the item.
- [ ] In combat, `C_Item.EquipItemByName` and the global `EquipItemByName` refuse add-on code (VERIFIED on Retail, WM44-B; INFERRED on the other clients). Without a slot, the check comes after the item is on the cursor, and it stays there.
- [ ] In combat, `SetUIVisibility(false)` is refused and `SetUIVisibility(true)` is not.
- [ ] In combat, `CheckInteractDistance` and `C_Item.IsItemInRange` refuse a unit that exists and is friendly. That the relation is "friendly" is INFERRED.
- [ ] In combat, `SetCVar` and `SetCVarBitfield` refuse only the CVars with the combat flag: no value, no write, no `CVAR_UPDATE`, and no Lua error. The flag is `isSecure` of `C_CVar.GetCVarInfo`, from the capture of each client; it has all names that answer 554 found in the program. Wrath has no flags. `nameplateShowEnemies` has lost the protection of patch 5.4.8.
- [ ] A CVar with `isReadOnly` refuses each Lua write, also from secure code and out of combat: no value, no write, no event and no report (VERIFIED, 287). `isLockedFromUser` does the same for `SetCVar` (VERIFIED on Retail, Forever and Mists, 318, 558 and 661; PTR has the same refusal, and its link to the flag is INFERRED) and for `SetCVarBitfield` (INFERRED). Both tests come before the combat flag.
- [ ] The text of `RunScript` from secure code, as `/run` in the chat or in a macro, has the empty taint source (INFERRED from 432). A refused call with that source sends `MACRO_ACTION_FORBIDDEN` or `MACRO_ACTION_BLOCKED` with the function text only (VERIFIED on Retail, PTR, Forever and Mists, 432). The text that add-on code runs keeps a source that is not empty.
- [ ] In the world, `C_UI.Reload` and `ReloadUI` of add-on code run in `PreClick`, `OnClick`, `PostClick` and click bindings of a real input. `Button:Click()` is not refused and gives no input scope. A timer or an `OnUpdate` after the click has none.
- [ ] `DeleteCursorItem` of add-on code runs in the input scope of `C_UI.Reload`, once for each input: `PreClick`, `OnClick` and `PostClick` of a click share one scope, and a call that passes ends it; `C_UI.Reload` does not end it (VERIFIED, 554 and 633).
- [ ] On Forever, a `SetCVar` of `InputDeviceInterfaceStyle` asks for its reload with the same check.
- [ ] Add-on code can never call `C_PvP.JoinBattlefield`, `JoinArena` (also Mists), `C_Housing.TeleportHome`, `C_Housing.VisitHouse`, `C_HousingCatalog.HousingMarketActionViewBundle`, `C_Bank.PurchaseBankTab` (UNKNOWN on Mists), `ReportPlayerIsPVPAFK`, `ToggleSit` (VERIFIED, 631), `C_PaperDollInfo.CancelTemporaryEnchantment` and `C_Macro.RunMacroText` (VERIFIED, 632), before the arguments and also with an input. `PickupPlayerMoney` and `DropCursorMoney` do the same (INFERRED: the check reads type bits that the GUID of each player has).
- [ ] In combat, add-on code cannot call `C_PartyInfo.PromoteToLeader`, `C_PartyInfo.SetEveryoneIsAssistant`, `UnitSetRole`, `C_KeyBindings.ActivateBindingContext` (VERIFIED, 631), `C_Spell.CancelSpellByID` and `AutoEquipCursorItem`, before the arguments. `EquipCursorItem` and `PickupAction` read their slot first, and `C_UnitAuras.CancelAuraByInstanceID` checks the access to secret auras first (VERIFIED, 632). What is on the cursor stays there.
- [ ] In combat, add-on code cannot call `SetPassThroughButtons` on any frame, before the receiver and the buttons, nor `C_Map.OpenWorldMap` on Retail, PTR and Forever, before the arguments. `CancelSpellByName` reads its name first. `C_PetJournal.SummonRandomPet` is refused only when there is a pet to summon. `C_Item.IsItemInRange` is refused only for a friendly unit, on each client (VERIFIED, 633), and gives one nil (INFERRED).
- [ ] `LearnTalents`, `RemoveTalent` and `UnlearnSpecialization` refuse no caller (VERIFIED, 633).
- [ ] While the chat restriction is active, add-on code cannot call `SendChatMessage` and `DoCountdown` (VERIFIED, 554), `PerformEmote`, `DoReadyCheck`, `ConfirmReadyCheck`, `ReadyCheck`, `SetLootMethod`, `SetRestrictPings`, `C_BattleNet.SetAFK` and `SetDND` (INFERRED from 631 and the notes of patch 12.0.5), before the arguments; `ConfirmReadyCheck` reads its argument first. Combat alone does not refuse them. Secure code always runs them.
- [ ] Add-on code needs the input scope for `C_FriendList.SendWho`, `C_PartyInfo.UninviteUnit`, `C_LFGList.Search`, `CreateListing` and `UpdateListing` (VERIFIED, 631), `C_AuctionHouse.PlaceBid`, `C_Calendar.AddEvent`, `C_Calendar.UpdateEvent`, and on PTR and Forever `C_Item.DeleteItem` and `C_Item.ConfirmDeleteItem` (VERIFIED, 632), before the arguments.
- [ ] The globals with the action of such a member (`JoinBattlefield`, `SendWho`, `CalendarAddEvent` and `CalendarUpdateEvent` on Wrath, `PromoteToLeader`, `SetEveryoneIsAssistant`, `UninviteUnit`) have its rule (INFERRED).
- [ ] `C_Item.UseItemByName` and the global read the item and the unit first. Then the use of the item is refused at all times, also with an input. An item without a use spell sends no report (INFERRED). `C_Item.ConfirmOnUse`, `ConfirmBindOnUse` and `ConfirmNoRefundOnUse` have the same check for the pending item, and none without one (VERIFIED, 632; that each item has the usual class is INFERRED).
- [ ] Add-on code does not see `C_UnitAurasPrivate`: only `__secureenv` has it (VERIFIED on Retail and PTR, 368, and Mists, 630; INFERRED on Forever, Era and Anniversary). `C_TooltipInfo.GetUnitPrivateAura` is secure only on Retail, PTR and Forever. It and, on the classic clients, `C_UnitAurasPrivate.GetAuraAppliedSoundsForSpell` refuse add-on code that has the function, with `ADDON_ACTION_FORBIDDEN` (VERIFIED, 630).
- [ ] `C_UnitAuras.AddAuraSound` and `AddPrivateAuraAppliedSound` run for add-on code, also in combat, and return the ID. They refuse, with `ADDON_ACTION_BLOCKED` and no Lua error, only in the [simulated encounter, Mythic+ or PvP state](private-aura-sound-add-context.md): VERIFIED that taint alone is not enough (630), INFERRED that these states are the cause.
- [ ] In combat, `SetWidth` and `AdjustPointsOffset` change an add-on frame that is anchored to a protected frame (VERIFIED, 630; INFERRED on PTR, Era, Anniversary and Wrath).
- [ ] Apply the same policy to the other registered names in the community list, without publishing missing functions.

## How it works

- See [Lua API](../wiki/systems/lua-api.md).

## Implementation inventory

- `src/lua_api/globals/real/protected_globals.rs`: the rules, and the checks before and after the arguments.
- `crates/sim-system/src/c_api/cvar_write_policy.rs`: the CVars.
- `src/lua_api/env_events.rs`, `src/lua_api/key_dispatch.rs`: the input scope.
- `src/lua_api/env_init/mod.rs`: installs the policy during environment initialization.
- `src/lua_api/globals/real/mod.rs`: registers the module.

## Tests asserting this spec

- `tests/spell_macro_verbs.rs`: the macro calls on Classic.
- `tests/wrath_macro_commands.rs`: `UseItemByName` on Wrath.
- `tests/protected_call_kinds.rs`: each kind and order, on every client, with one table for each kind.
- `tests/chat_lockdown_ready_checks.rs`: the state and the events of a ready check that is refused.
- `tests/patch_12_0_7_b23_b28.rs`, `tests/private_aura_sound_add_context.rs`: the refusal of the sound calls.
- `tests/patch_10_2_5_secure_cvars.rs`, `tests/patch_5_4_8_combat_restrictions.rs`: the CVar writes on Retail.
- `tests/protected_globals.rs`: loader-tainted addon, original Blizzard popup consumer, secure calls and combat binding behavior on Retail and PTR.

## Known gaps (current cycle)

- [ ] UNKNOWN (661): which source the text of `RunScript` has in the client. The client gives its helper the mark `*** ForceTaint_Strong ***`, which is not the macro source; that the chunk keeps this mark is not proved.
- [ ] UNKNOWN: `C_Map.OpenWorldMap` on Mists, where the simulator does not have it, the specialization error of the classic clients other than Mists, and the number of results of a refused `CancelSpellByName`.
- [ ] Input scope: VERIFIED for `PreClick`, `OnClick`, `PostClick`, `OnMouseDown`, `OnMouseUp`, `OnKeyDown` and `OnEnterPressed` (633). A typed slash command gets it from `OnEnterPressed` (INFERRED). UNKNOWN for the other mouse and key scripts, which give it here. A Lua `Click()` gives none (VERIFIED on Retail and Mists, UNKNOWN on PTR and Forever).
- [ ] UNKNOWN: the state that lets the client refuse `ClearRaidMarker` and `RemoveRaidTargets`. `C_FriendList.AddFriend` refuses only a taint mark that add-ons do not have. They always run.
- [ ] One region value, not known which, frees the listing calls of `C_LFGList` and the two calendar calls from the input scope. The simulator has no such exception.
- [ ] UNKNOWN: which items `C_Item.UseItemByName` lets add-on code use, always or with an input. The simulator refuses each item with a use spell. `C_Container.UseContainerItem` refuses only the use that equips: the rule of its other routes is UNKNOWN.
- [ ] `C_Item.ConfirmDeleteItem` sends the error `ERR_ITEM_CANT_BE_DESTROYED` for the items 122270 and 122284 (VERIFIED, 632). The item data of Forever has neither of them.
- [ ] Not modeled: the second branch of the client, a stored source marker (554).
- [ ] Exact native protection membership and event payload text remain unknown.
- [ ] 119 of the 237 names in the rule table rest on the community list only: a best guess. The other names that carry the `HasRestrictions` mark or the list tag are not refused; the mark is no proof (554).
- [ ] Protection lists can differ between client builds and profiles; the community list is not native proof for each build.
- [ ] Test the remaining registered names and profile-specific exposure.
