# Self-resurrection option use

VERIFIED: Forever and Retail `DeathInfoDocumentation.lua:66–76` declare `C_DeathInfo.UseSelfResurrectOption(optionType, id)`. The original death dialog matches both fields and checks `canUse` (`Blizzard_StaticPopup_Game/GameDialogDefsUtil.lua:22–51`). The same helper calls the undeclared `CannotBeResurrected` predicate before dismissal.

## What it must do

- [ ] INFERRED: A usable supplied option revives a dead, unblocked player, ends the release timer, and emits `PLAYER_ALIVE`. A limited supplied option becomes unavailable after one use. A blocked player stays dead and the dialog remains open.

- [ ] INFERRED: Mists, Era and Anniversary have the same contract (`DeathInfoDocumentation.lua:53,63`). Their death dialog also reads the release timer, the cannot-release effect (`PlayerScriptDocumentation.lua:378,455`) and the encounter policy (`InstanceEncounterDocumentation.lua:11,20,29,38`).

- [ ] Wrath: `PLAYER_DEAD` opens the death window only with a release timer (VERIFIED: `UIParent.lua:488`). The host supplies it with `A_Admin.SetReleaseTimeRemaining`.

- [ ] INFERRED: `RepopMe`, the resurrect-offer globals and the area-spirit-healer globals have one model on every client. The stock files of each client call them. `UnitIsGhost` and `UnitIsDead` follow the ghost state. `PortGraveyard` and the map graveyards stay on Retail, PTR and Forever.

- [ ] INFERRED (Wrath `StaticPopup.lua:1131,1160,1174,1183`): `HasSoulstone()` returns the name of the first supplied option with `canUse`, else nil. `UseSoulstone()` uses that option with the effect above.

- [ ] The spirit healer NPC. `A_Admin.SetSpiritHealer(true)` opens the interaction `SpiritHealer` (18) and sends `CONFIRM_XP_LOSS`; `false` is the player who walks away. The stock `XP_LOSS` windows do the rest:

| Clients | Accept | Distance check |
|---|---|---|
| Mists, Era, Anniversary, Retail, PTR, Forever | `C_PlayerInteractionManager.ConfirmationInteraction(18)` | `IsValidNPCInteraction(18)` |
| Wrath (`StaticPopup.lua:2187-2292`) | `AcceptXPLoss()` | `CheckSpiritHealerDist()` |

  INFERRED: accept gives a ghost full health, sends `PLAYER_UNGHOST`, withdraws the offer to recover the corpse (`CORPSE_OUT_OF_RANGE`) and ends the interaction. Without an open healer, or for a player who is no ghost, it changes nothing. VERIFIED (wowless lists): every client but Wrath has the two methods.

## How it works

- [Event dispatch](../event-system.md)

## Implementation inventory

- `src/c_api/c_death_info.rs` validates the selected option and settles the local revival.
- `src/lua_api/globals/real/death_release/spirit_healer.rs`: the spirit healer NPC on every client.

## Tests asserting this spec

- `tests/visible_ui_self_resurrect.rs::original_reincarnation_button_revives_only_with_a_usable_option`
- `tests/wrath_death_dialog.rs` (not run yet)
- `tests/classic_player_dialogs.rs`: the Mists, Era and Anniversary death dialog and spirit healer (not run yet)
- `tests/death_release_consumers.rs`: the Retail and Forever spirit healer (not run yet)

## Known gaps (current cycle)

- [ ] UNKNOWN: Native health and power formulas, charges, and response ordering.

- [ ] The spirit healer gives no resurrection sickness aura and takes no durability: the simulator has no producer for them. `A_Admin.SetResSicknessDuration` supplies only the text of the window.
- [ ] UNKNOWN: what closes the `XP_LOSS` window on Retail, PTR and Forever when the player walks away. Its stock `OnUpdate` only clears the interaction; a later accept changes nothing.

## Out of scope

Graveyard selection, corpse recovery and native server settlement.
