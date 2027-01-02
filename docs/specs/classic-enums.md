# Classic enums

`Enum` of Mists, Era and Anniversary comes from generated data, not from the tables of the other clients. `tools/gen_classic_enums.py` writes `crates/sim-data-profile/data/blizzard/client_enums_classic.rs`.

## What it must do

- [ ] Every enum in the client's `Blizzard_APIDocumentationGenerated` files has exactly the documented members, values and `Meta`. Exception: `AuctionHouseFilterCategory` and `ItemCommodityStatus` are absent on Era and Anniversary, as in their captures.
- [ ] Enums that no document lists come from wowless `enums.yaml` of the client.
- [ ] Enums that only client code reads stay published. Each has a named value source in the generator (`VENDOR_ONLY`). Their native values are unknown.
- [ ] `ClickBindingType` is absent: no Classic capture has it, and its readers need `C_ClickBindings` or the click-binding mode.
- [ ] `QuestWatchType` is absent: no Classic capture has it, and the Mists program does not have the name (answer 528). INFERRED for all three clients.
- [ ] `Constants.QuestWatchConsts_Classic` has the members of the client: 1 world quest and 5 hard watches, on Mists also 25 quests. The Retail table `QuestWatchConsts` is absent.
- [ ] No other enum of the simulator is in `Enum` when client code starts, in the ordinary or the secure environment.
- [ ] The generator stops when a source differs between the three clients, or when client code reads an enum that has no source.

Wrath has no documentation. It keeps the shared tables; no Wrath source can prove them.

## Update

Run `python3 tools/gen_classic_enums.py --wowless <wowless clone>` after a change of a Classic Blizzard UI cache or of wowless.

## Implementation inventory

- `tools/gen_classic_enums.py`: reads the three sources and writes the data.
- `crates/sim-data-profile/src/lib.rs`: selects the data for the client.
- `crates/sim-system/src/lua_api/env_init/enums/generated.rs`: publishes the tables and removes the simulator's other entries.

## Tests asserting this spec

- `tests/classic_enums.rs`

## Out of scope

- A keyring bag: `Enum.BagIndex.Keyring` is -2 and the simulator models no contents for it.
- Bank bag contents. Client code numbers bank bags from `NUM_BAG_SLOTS + 1` (`ITEM_INVENTORY_BANK_BAG_OFFSET`), and `Enum.BagIndex.BankBag_1` is 6. The native container numbers are unknown.
