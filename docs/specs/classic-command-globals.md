# Classic command globals

The functions behind the pet, duel and item slash commands of Wrath, Mists, Era and Anniversary. They change the models that the other clients use. VERIFIED consumers: Wrath `FrameXML/ChatFrame.lua:1003-1011,1334-1398`; other clients `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:660-745` and `Classic/SlashCommandsOverrides.lua:18-42`.

## What it must do

- [ ] Mists, Era and Anniversary: `UnitVehicleSkinType(unit)` gives the frame style of the vehicle of the player ("Natural" is the organic frame, `PlayerFrame.lua:353`). INFERRED: "Mechanical" for the vehicle of the simulator, nothing without one. `UnitIgnoresVehicleComboPoints(unit)` is false (INFERRED: no vehicle has the flag).
- [ ] `PetPassiveMode`, `PetDefensiveMode` and `PetAggressiveMode` set the pet reaction to 0, 1 and 2. Each accepted call fires one `PET_BAR_UPDATE`, also without a change (VERIFIED on Mists for passive and defensive, clean room answer 113; INFERRED elsewhere). On Mists `PetAggressiveMode` does nothing (VERIFIED). The pet bar shows the stance as active. Without a pet they do nothing. INFERRED: the values 1 and 2.
- [ ] `PetAttack`, `PetFollow` and `PetWait` change the shared pet order. Each accepted order sends `PET_BAR_UPDATE` (INFERRED for `PetAttack`).
- [ ] `CastPetAction` on an order or stance of the pet bar does the same as the function of that order or stance, on all clients (INFERRED). `IsPetAttackAction(slot)` is true for a slot with the attack order when there is a pet, also while the pet does not attack (clean-room answer 517, VERIFIED for Retail, Forever and Mists); the stock bar flashes that slot while it is active.
- [ ] `PetDismiss` requests the dismissal and fires `PET_DISMISS_START` with 10000, as on Retail (INFERRED on these clients). `PetCanBeAbandoned` and `PetCanBeDismissed` read the supplied pet capabilities; the vendor callers of `PetDismiss` ask them first. VERIFIED consumers: Wrath `UnitPopup.lua:796-808,1274`; others `SlashCommands.lua:741-744` and `UnitPopupSharedButtonMixins.lua:1031-1042`.
- [ ] `PetCanBeRenamed` reads the supplied capability and is false without a pet (VERIFIED on Mists, clean room answer 119: active pet, permission bit 0 and a GUID comparison, INFERRED: the owner). The pet menu shows the rename entry only if `PetCanBeAbandoned` is also true. VERIFIED consumers: Wrath `UnitPopup.lua:800`; others `UnitPopupSharedButtonMixins.lua:1070`. Retail, PTR and Forever do not have it: their `Blizzard_UnitPopup` replaces this only caller.
- [ ] `PetRename(name)` stores the name, clears the rename capability and fires `UNIT_NAME_UPDATE("pet")`. `UnitName("pet")` and the pet frame show the name; on Wrath also the stable record of the current pet. It does nothing without a pet, without the capability, for a missing or empty name, or for more than 12 characters (VERIFIED on Mists, clean room answer 119; INFERRED elsewhere and for a name of spaces). VERIFIED consumers: `PETRENAMECONFIRM` in Wrath `StaticPopup.lua:1115`; others `Classic/GameDialogDefs.lua:281`.
- [ ] `PetAbandon()` removes the pet, its actions and its Wrath stable record, and fires the events of a pet change. It does nothing without a pet or in an arena (VERIFIED on Mists: a refusal on map type 4; INFERRED: arena). It does not test the abandon capability (VERIFIED on Mists); the menu does. VERIFIED consumers: `ABANDON_PET` in Wrath `StaticPopup.lua:1676`; others `Classic/GameDialogDefs.lua:745`.
- [ ] On all clients `UnitIsVisible("pet")` is false without a pet.
- [ ] All clients: the host gives a pet with `A_Admin.SetPet({ icon, name, level, healthMax, health, power, powerMax, powerType, happiness, damagePercent, loyaltyRate, xp, xpMax, canAbandon, canRename, creatureFamilyID, creatureTypeID })` and removes it with `A_Admin.ClearPet()`. The first four fields are required; the others are 0, false or absent. A new pet follows, is defensive (reaction 4, `PET_MODE_DEFENSIVEASSIST`, on Retail, PTR and Forever), and has the command and stance actions in its bar.
- [ ] A new pet fires `UNIT_PET` (`player`), `PET_BAR_UPDATE` and `PET_UI_UPDATE`; `PET_UI_CLOSE` comes first if the player is a hunter. The departure of the pet fires `UNIT_PET` and `PET_BAR_UPDATE`. VERIFIED on Mists (clean-room answer 161): this order in the two native update paths. INFERRED: the other clients, and one `PET_BAR_UPDATE` for both paths. `A_Admin.SetPetActionSlot` sends `PET_BAR_UPDATE`, then `PET_UI_UPDATE`.
- [ ] All clients but Wrath: the original `PetFrame` and `PetActionBar` are visible with a pet and hidden without one. The frame shows the name, portrait, health and power of the pet. VERIFIED consumers: `Blizzard_UnitFrame/Classic/PetFrame.lua:163-200`, `Blizzard_UnitFrame/Mainline/PetFrame.lua` (`UpdateShownState`), `Blizzard_ActionBar/Shared/PetActionBar.lua`.
- [ ] `GetPetHappiness` always returns three values. VERIFIED on Mists (clean-room answer 161): `nil, 100, 0` without a pet or for a pet that is not a hunter pet. INFERRED: the same on Era and Anniversary, and for a hunter pet on Mists (`Classic/PetFrame.lua:171`). Wrath and Forever return the supplied numbers.
- [ ] `HasPetUI` returns two booleans. The second is true only if the player is a hunter (VERIFIED on Mists and Retail, clean-room answer 161; INFERRED elsewhere).
- [ ] `PetUsesPetFrame` is true for a normal pet and false without a pet (VERIFIED on Mists and Retail, clean-room answer 161).
- [ ] Forever has the pet command functions of Retail: the original pet bar, pet menu, spellbook and slash commands call them (INFERRED: the same results).
- [ ] Mists, Era and Anniversary: `PetMoveTo` waits for a ground position, and `PetDefensiveAssistMode` sets reaction 4 (INFERRED, both as on Retail).
- [ ] Mists, Era and Anniversary: `IsPetAssistAvailable` is true on Mists, without a test of the pet or its stance (VERIFIED, clean room answer 117). INFERRED: false on Era and Anniversary. `/petassist` calls `C_PetInfo.PetAssistMode` only after a true result; Mists has this function (INFERRED: the reaction is 3, as on Retail).
- [ ] `EnableSpellAutocast`, `DisableSpellAutocast` and `ToggleSpellAutocast` change the pet action with the given name, `Name(rank)` or spell ID (INFERRED argument forms). The rank can also be a separate second argument. An action without autocast does not change (INFERRED). Each accepted call fires one `PET_BAR_UPDATE`, also without a change (VERIFIED on Mists, INFERRED elsewhere). `GetSpellAutocast` gives the state of the same action.
- [ ] On Wrath these functions also accept `(slot, bookType)`. VERIFIED consumers: `SpellBookFrame.lua:348,473`.
- [ ] `CancelDuel` declines the pending duel request and returns nothing. It sends no event itself (VERIFIED on Mists); `DUEL_FINISHED` follows as a later server message (INFERRED).
- [ ] `UseInventoryItem(slot)` casts the use spell of an equipped item ([item use](item-use.md)). Without a use spell or an item there is no error and no result (INFERRED from the silent native exit on Mists). The slot can be text, because `/use 13` passes text. This applies to all clients. `C_Item.UseItemByName` and a confirmed use of an equipped item cast the same spell.
- [ ] A tainted caller of `PetAttack`, `PetFollow`, `PetWait`, the three stance functions and `UseInventoryItem` is refused; `CancelUnitBuff` and `CancelSpellByName` refuse it in combat only: see [protected calls](protected-globals.md). `PetDismiss`, `PetDefensiveAssistMode`, `CancelDuel` and the autocast functions have no such check here (native rule UNKNOWN).

## Tests asserting this spec

- `tests/wrath_macro_commands.rs`: original slash commands and secure buttons.
- `tests/classic_pet_aura_commands.rs`: the functions on Mists, Era and Anniversary, and the original pet, aura and equip commands typed in the chat.
- `tests/pet_frame.rs`: the original pet frame and pet action bar on all clients but Wrath, and the events of a pet change.

## Known gaps

- Mists, Era and Anniversary have no model for the slots of the pet spellbook, so `(slot, bookType)` finds no action there.
- `CancelDuel` does not end a duel that has started; there is no model for it.
- The use of an item casts no spell and starts no cooldown. The target argument has no effect.
- UNKNOWN: the native result of `IsPetAssistAvailable` on Era and Anniversary, and whether the client accepts the defensive assist stance on these clients.
- INFERRED: the events of `PetRename` and `PetAbandon`. An abandon sends the events of each pet change.
- A pet without a supplied name has the name of the player.
- INFERRED: the slots of the command and stance actions.
- `PetUsesPetFrame` and `HasPetUI` have no model for a possessed unit or a vehicle. `UPDATE_VEHICLE_ACTIONBAR` is not sent for a pet change.
- `PetRename` has no name validator: the limit of 8 for two kinds of names and the declension forms (`PET_FORCE_NAME_DECLENSION`) have no model. A second native `PetAbandon` request for another GUID is UNKNOWN.
