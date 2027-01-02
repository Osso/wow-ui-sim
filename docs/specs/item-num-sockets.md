# C_Item.GetItemNumSockets and C_Item.GetItemNumAddedSockets

Status: implemented, matching the native count contract for the builds we hold.
Authority: pinned declarations plus the Round 2 handler decomp
(`/home/osso/.local/state/wow-ui-sim/handoff/pr46-49-decomp-answers.md`, Q2),
proved in Retail 12.1.5.**70688**, PTR 12.1.7.**70668** and Forever 1.60.1.**70707**.
The sibling `GetItemNumAddedSockets` gained its Rust registration in
keep-models-85 from the same Q2.b evidence (selector 8, sealed-answer
lines 215-239).

## What it must do

- [x] `GetItemNumSockets(itemInfo)` publishes one number for each accepted argument.
- [x] The argument resolves to an item like the other `itemInfo` readers: item ID, hyperlink, or item name.
- [x] Retail, PTR and Forever reject a secret `itemInfo` argument from tainted execution; an untainted caller can read the secret payload (Round 7).
- [x] An item that does not resolve, or is not cached, publishes the integer `0`. It never publishes nil and never returns nothing (Q2: the carried value stays 0 and is published as an integer).
- [x] Publication is every profile with a pinned declaration: Retail, PTR, Forever, Mists, Era and Anniversary. Wrath pins no generated documentation.

## Count sources

The handler sums two sources in one 32-bit add, with **no clamp** (Q2.e):

1. **Fixed sockets — modelled.** The number of non-zero entries in the item record's three
   fixed socket slots (`SocketType_0..2`, maximum 3). This is the whole effective total in the
   builds we hold.
2. **Bonus sockets — code-live, data-dead.** The first of three `SpellItemEnchantment`
   selector words equal to **8** contributes its positionally paired effect-points dword
   (Q2.a, Q2.b, Q2.c). The key that selects those entries is a dword inside `itemInfo` that
   **nothing writes** in 70688, 70668 or 70707 — the link parser, the GUID/instance converter
   and the default-constructed per-call `itemInfo` all leave it zero (Q2.d). The guard
   therefore always takes the skip edge, so the addend is 0.

Consequences the simulator implements:

- [x] A record reports at most 3 sockets, because only the first three fixed slots count.
- [x] The record type holds exactly those three slots (`public socket_types: [u8; 3]`,
      `crates/sim-data/data/blizzard/items.rs:22`, generated in `src/bin/wow_cli/gen_items.rs:1451`), so a
      wider record is unrepresentable rather than counted and then clamped.
- [x] A link that carries bonus-id fields still reports the record count: the bonus half adds 0.
- [ ] The three types come from `ItemSparse` of the client (`tools/gen_item_sockets.py`). Retail and
      PTR share one list, because each item that both have has the same sockets. Era, Anniversary and
      Forever have no item with a socket and no list. The socket panel and the item tooltip read the
      same types (`ItemInfo::socket_types`).
- [x] No bonus path is implemented. It retires when a producer for the `itemInfo` key exists, and
      then the addend must be added without a clamp (Q2.e).

Not proved in the evidence: the selector's intended producer (weakest link is the key writer,
inferred from the queried table), and the behaviour for builds 70493 and 70575, which are not held.

## Declarations

`ItemDocumentation.lua`: Retail `854-867`, PTR `876-889`, WowForever `876-889`, Mists/Era/Anniversary
`586-598`, all declaring `itemInfo: ItemInfo` in and `socketCount: number`
(`Nilable = false`) out. Retail, PTR and WowForever also declare
`SecretArguments = "AllowedWhenUntainted"`; Mists, Era and Anniversary do not.

## GetItemNumAddedSockets

- [x] Publishes only the added half: the selector-8 effect-points addend.
      VERIFIED for the selector (Q2.b, proved twice per build in 70688,
      70668 and 70707); the addend itself is data-dead because its
      `itemInfo` key dword has no writer (Q2.d), so the published value is
      the integer `0` for the modelled arguments (a socketed item with
      bonus fields, and an unknown item). The identical-conversion and
      unknown-item publication for every other argument form are not
      proved.
- [x] An unresolved item publishes `0` (one non-nilable number), matching
      the declaration return and the sibling unknown-item rule.
- [x] Retail, PTR and Forever apply the same `AllowedWhenUntainted` reader
      as the sibling. VERIFIED for PTR (keepmodels85q1q2 answer:12: both
      PTR handlers call the same `readItemInfoArgument` reader); INFERRED
      for Retail (same direction by reader name, exact equality not
      proved there).
- [x] Publication is every profile with a pinned declaration except Wrath,
      alongside the sibling registration.
- UNKNOWN: whether a future build wires a producer for the key dword;
  then the addend must publish without a clamp (Q2.e), replacing the `0`.

## Implementation inventory

- `src/c_api/item_spell/c_item.rs` — `c_item_get_item_num_sockets`, with
  `RECORD_SOCKET_SLOTS` bounding the count to the three fixed slots;
  `c_item_get_item_num_added_sockets` publishes the data-dead addend `0`.

- `crates/sim-data-profile/src/item_socket_table.rs`, `src/items.rs`: the list and its one reader.

## Tests asserting this spec

`tests/c_item_probes.rs` (module of the `integration` target):

- `get_item_num_sockets_counts_the_record_sockets` — two record sockets by item ID, one by
  hyperlink and by name, plus zero for an item without sockets and for an unknown ID.
- `get_item_num_sockets_caps_at_the_three_fixed_slots` — the value is a number and stays inside
  the three record slots.
- `get_item_num_sockets_ignores_the_unwritten_bonus_fields` — a link with bonus-id fields reports
  the same record count as the plain link.
- `get_item_num_sockets_publishes_a_number_for_an_unknown_item` — `type(count) == "number"` and
  `count == 0` for an uncached ID.
- `tooltip_round7_item_num_sockets_checks_secret_input_without_guessing_output_policy` — rejects a
  secret selector from tainted execution and preserves the numeric result contract for ordinary input.
- `tests/keep_models_85.rs`: `get_item_num_added_sockets_publishes_zero_for_socketed_item` and
  `get_item_num_added_sockets_publishes_zero_for_unknown_item` — the added half is `0` even for a
  socketed item with bonus fields; arity is exactly one number.
- `tests/keep_models_85.rs`: `get_item_num_added_sockets_rejects_secret_from_tainted_execution` —
  a bare constant-zero producer fails here: tainted execution with a secret argument raises
  the `AllowedWhenUntainted` error, while an untainted caller reads the secret ID and gets `0`.
  The sibling `GetItemNumSockets` secret policy is shared, so this distinguishes the Rust
  producer from a constant `return 0` stub.

## Known gaps

- [ ] Retail, PTR and Forever publish through a secret-result helper, but the helper's enable byte
      and mode are UNKNOWN. The simulator does not claim whether the returned socket count is tagged.
- [ ] The VM does not expose the native three-mode argument policy selector. The simulator enforces
      the observed tainted-caller rejection and untainted access, but does not reproduce the other
      native access-mode messages.
