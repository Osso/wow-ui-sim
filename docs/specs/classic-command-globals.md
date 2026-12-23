# Classic command globals

The functions behind the pet, duel and item slash commands of Wrath, Mists, Era and Anniversary. They change the models that the other clients use. VERIFIED consumers: Wrath `FrameXML/ChatFrame.lua:1003-1011,1334-1398`; other clients `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:660-745` and `Classic/SlashCommandsOverrides.lua:18-42`.

## What it must do

- [ ] `PetPassiveMode`, `PetDefensiveMode` and `PetAggressiveMode` set the pet reaction to 0, 1 and 2 and fire `PET_BAR_UPDATE`. The pet bar shows the stance as active. Without a pet they do nothing. INFERRED: the values 1 and 2.
- [ ] `PetAttack`, `PetFollow` and `PetWait` change the shared pet order.
- [ ] `PetDismiss` requests the dismissal and fires `PET_DISMISS_START`, as on Retail. `PetCanBeAbandoned` and `PetCanBeDismissed` read the supplied pet capabilities; the vendor callers of `PetDismiss` ask them first. VERIFIED consumers: Wrath `UnitPopup.lua:796-808,1274`; others `SlashCommands.lua:741-744` and `UnitPopupSharedButtonMixins.lua:1031-1042`.
- [ ] `PetCanBeRenamed` reads the supplied capability and is false without a pet. The pet menu shows the rename entry only if `PetCanBeAbandoned` is also true. VERIFIED consumers: Wrath `UnitPopup.lua:800`; others `UnitPopupSharedButtonMixins.lua:1070`. Retail, PTR and Forever do not have it: their `Blizzard_UnitPopup` replaces this only caller.
- [ ] Mists, Era and Anniversary: `PetMoveTo` waits for a ground position, and `PetDefensiveAssistMode` sets reaction 4 (INFERRED, both as on Retail).
- [ ] Mists, Era and Anniversary: `IsPetAssistAvailable` is true on Mists only (INFERRED). `/petassist` calls `C_PetInfo.PetAssistMode` only after a true result.
- [ ] `EnableSpellAutocast`, `DisableSpellAutocast` and `ToggleSpellAutocast` change the pet action with the given name, `Name(rank)` or spell ID. An action without autocast does not change. `GetSpellAutocast` gives the state of the same action.
- [ ] On Wrath these functions also accept `(slot, bookType)`. VERIFIED consumers: `SpellBookFrame.lua:348,473`.
- [ ] `CancelDuel` declines the pending duel request and fires `DUEL_FINISHED`.
- [ ] `UseInventoryItem(slot)` records the use of an equipped item that has a use effect. The slot can be text, because `/use 13` passes text. This applies to all clients. `C_Item.UseItemByName` and a confirmed use of an equipped item record the same request.
- [ ] A tainted caller is refused: see [protected calls](protected-globals.md).

## Tests asserting this spec

- `tests/wrath_macro_commands.rs`: original slash commands and secure buttons.
- `tests/classic_pet_aura_commands.rs`: the functions on Mists, Era and Anniversary.

## Known gaps

- Mists, Era and Anniversary have no model for the slots of the pet spellbook, so `(slot, bookType)` finds no action there.
- `CancelDuel` does not end a duel that has started; there is no model for it.
- The use of an item casts no spell and starts no cooldown. The target argument has no effect.
- UNKNOWN: the native result of `IsPetAssistAvailable`, and whether the client accepts the defensive assist stance on these clients.
- `PetRename` and `PetAbandon` do not exist. The dialogs behind the rename and abandon entries call them (Wrath `StaticPopup.lua:1115,1676`; others `Classic/GameDialogDefs.lua:281`). The entries are visible only if a scenario supplies the capabilities.
- UNKNOWN: the native rule of `PetCanBeRenamed`.
