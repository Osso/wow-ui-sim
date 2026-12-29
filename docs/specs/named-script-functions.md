# Client functions that stock XML names

A script element of XML can name a global: `<OnClick function="OfferPetition"/>`. The client looks the name up when it makes the frame, and warns when there is no function ([script support](script-support.md)).

## What it must do

- [ ] At login, stock XML names no function that the client has and the simulator does not have.
- [ ] The names that no stock Lua defines and that are not in the API list of the client stay unknown, and warn (INFERRED: the client does so too).
- [ ] `RequestBattlefieldScoreData` sends `UPDATE_BATTLEFIELD_SCORE` when there are new scores (Retail, Forever). The other clients have no score table and send nothing.
- [ ] All of them are native functions, each with its own name (wowless lists). On Mists an addon that calls one of the four `VehicleAim...` hold functions gets `ADDON_ACTION_FORBIDDEN`; on Era and Anniversary it does not.
- [ ] `ConvertToRaid`: see [party conversion](party-conversion.md). `VehicleAim...` on Retail, PTR and Forever: see [vehicle bindings](retail-vehicle-bindings.md).

## Implementation inventory

- `src/lua_api/workarounds/temporary/xml_script_requests.rs` — the requests without a model, each with the missing system.

## Tests asserting this spec

- `tests/named_script_functions.rs`

## Known gaps (current cycle)

- [ ] `OfferPetition` and `TurnInGuildCharter` (all clients), `SignPetition` (Forever and the classic clients), the score request (PTR and the classic clients), the vehicle aim (the classic clients) and `CancelSkillUps` (Wrath) do nothing.
- [ ] Wrath gives no warning for an unknown name, because the text is UNKNOWN; its names are checked one by one.
