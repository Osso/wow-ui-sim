# NPC of an interaction

The units `npc` and `questnpc` name the NPC behind the open window. Stock windows take their title and portrait from them (flight master, trainer, gossip, bank, auction, merchant, guild rename).

- [x] There is one source for all interactions, `crates/sim-base/src/lua_api/interaction_npc.rs`: `UnitName`, `UnitExists`, `UnitGUID` and the portrait read it. All interactions, a trade too, share one stored `npc` (`SimState::current_npc`): a new interaction replaces it, and only the close of the matching interaction clears it, before the close events (VERIFIED, answer 654).
- [x] `questnpc` exists only while a quest window is open, not with plain gossip (VERIFIED, answer 654). Both units stay when the quest panel replaces the gossip window, which then calls `CloseGossip`.
- [x] `A_Admin.SetInteractionNPC(type, name, creatureID)` names the NPC of an `Enum.PlayerInteractionType`. Gossip has the NPC of `QuestGiver`. `A_Admin.OpenMerchant(canRepair, name, creatureID)` names the merchant.
- [x] Without a name from the host the NPC has the name of its role, for example "Flight Master" (simulator policy: the client tables have no creature names).
- [x] A mailbox or another object is no `npc`. In the client `UnitName` gives the name of the object.
- [ ] A window that gossip opens has the NPC of its own type. In the client it keeps the NPC of the gossip.
- [ ] The pet stable, petition and tabard windows do not set `npc`.
- [x] The portrait is the 2D picture of the GUID (`SimState::unit_portraits`), else the question mark. There is no 3D portrait.

All is INFERRED for Era and Anniversary.

Tests: `tests/interaction_npc.rs`, `tests/classic_flight_master.rs`, `tests/quest_giver_close.rs`, `tests/classic_merchant.rs`, `tests/merchant_purchases.rs`.
