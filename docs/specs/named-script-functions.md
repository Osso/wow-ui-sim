# Client functions that stock XML names

A script element of XML can name a global: `<OnClick function="OfferPetition"/>`. The client looks the name up when it makes the frame, and warns when there is no function ([script support](script-support.md)).

## What it must do

- [ ] At login, stock XML names no function that the client has and the simulator does not have.
- [ ] The names that no stock Lua defines and that are not in the API list of the client stay unknown, and warn (INFERRED: the client does so too).
- [ ] `RequestBattlefieldScoreData` takes and returns nothing. During a match (Retail, Forever) each request gives `UPDATE_BATTLEFIELD_SCORE`, also with the same scores. A request less than 5000 ms after the last accepted one is dropped. After the scores of a finished match there are no more requests until the player leaves (VERIFIED on Mists, INFERRED on Retail and Forever). Without a match there is no event; the answer of the server is UNKNOWN.
- [ ] `TurnInGuildCharter` needs no open registrar. Without a guild charter in the backpack or the equipped bags it shows `ERR_NO_GUILD_CHARTER` with `UI_ERROR_MESSAGE`; with one the client sends the request and shows nothing itself.
- [ ] INFERRED (the answer of the server): a signed charter founds the guild. The charter goes away, the chat shows `ERR_GUILD_CREATE_S`, then come the events of a new guild: `PLAYER_GUILD_UPDATE`, `GUILD_ROSTER_UPDATE`. The player is the guild master, and the signers have the lowest rank. A player in a guild gets `ERR_ALREADY_IN_GUILD`, and a charter without all signatures gives `ERR_PETITION_NOT_ENOUGH_SIGNATURES`. `A_Admin.SignGuildCharter` supplies a signature.
- [ ] The use of a guild charter (item 5863) that the player bought opens the petition window (`PETITION_SHOW`) with the guild name, the player as guild master and no signature. It needs the signatures of 9 other players on Wrath, Era, Anniversary and Forever, and of 4 on Mists, Retail and PTR (INFERRED from player reports). The rename in the window changes the name on the charter.
- [ ] `OfferPetition` offers the open petition to the target. For another player it shows the chat line `ERR_PETITION_OFFERED_S` at once; for the player it shows `ERR_PETITION_CREATOR` with `UI_ERROR_MESSAGE`. It is silent without an open petition, without a target and for a creature (VERIFIED, answer 458).
- [ ] Wrath: `CancelSkillUps` drops the skill ranks that the player did not accept and sends `SKILL_LINES_CHANGED` if there were any (INFERRED).
- [ ] All of them are native functions, each with its own name (wowless lists). On Mists an addon that calls one of the four `VehicleAim...` hold functions gets `ADDON_ACTION_FORBIDDEN`; on Era and Anniversary it does not.
- Evidence for the behavior: clean-room answer 458 (Mists 70631, Retail 70688, Forever 70707).
- [ ] `ConvertToRaid`: see [party conversion](party-conversion.md). `VehicleAim...` on all clients but Wrath: see [vehicle bindings](retail-vehicle-bindings.md).

## Implementation inventory

- `src/lua_api/globals/real/interaction_dialogs/petition.rs` — `OfferPetition`.
- `src/lua_api/globals/real/legacy_skills.rs` — `CancelSkillUps`.
- `src/c_api/guild_charter.rs` — `TurnInGuildCharter`, the used charter.
- `src/c_api/pvp_match_type/scoreboard.rs` — the score request.

## Tests asserting this spec

- `tests/named_script_functions.rs`

## Known gaps (current cycle)

- [ ] INFERRED: the charter is item 5863 on every client. A charter that the host put in the bags has no name, so its request has no answer.
- [ ] The target of `OfferPetition` does not answer. Only the host signs.
- [ ] `OfferPetition`: the guild, the faction and the level limits of the target are not modeled, so these refusals do not come: `ERR_ALREADY_IN_GUILD_S`, `ERR_GUILD_NOT_ALLIED` (Mists, Forever), `ERR_ARENA_TEAM_TARGET_TOO_LOW_S` and `ERR_ARENA_TEAM_TARGET_TOO_HIGH_S` (Mists), and `ERR_OUT_OF_RANGE` for a target that the client cannot resolve.
- [ ] In an arena the client can refuse a second score request because of a player flag of UNKNOWN meaning.
- [ ] The effect of `VehicleAim...` on Wrath and the native behavior of `CancelSkillUps` are UNKNOWN.
- [ ] Wrath gives no warning for an unknown name, because the text is UNKNOWN; its names are checked one by one.
