# WoW Token item and redemption types

VERIFIED on Mists, Retail and Forever (clean room answer 345, part 7); INFERRED on PTR, Era and Anniversary, which have the same names. Wrath has neither function.

## What it must do

- [ ] `C_WowTokenPublic.IsConsumableWowToken(item)` is true only for item 122284, given as a number or a numeric string. A link, a name, nil and every other type give false without an error.
- [ ] `C_WowTokenSecure.GetValidRedemptionTypes()` gives two booleans: game time, then Battle.net balance. The server supplies them as a mask (bit 1, bit 2); without a message both are false. The simulator reads the mask from the host state `wow_token.secure.redemption_types`.
- [ ] A tainted call of `GetValidRedemptionTypes` is reported as blocked and gives zero values.

## Implementation inventory

- `crates/sim-social/src/c_api/c_wow_token_public.rs`
- `src/c_api/c_wowtoken_secure.rs`

## Tests asserting this spec

- `tests/c_wow_token_public.rs`: `is_consumable_wow_token_only_for_the_item_id`, `redemption_types_follow_the_server_mask_and_need_secure_code`
