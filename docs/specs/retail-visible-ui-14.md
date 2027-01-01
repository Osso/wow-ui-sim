# Retail visible UI actions — audit 14

VERIFIED: the selected Retail UI consumes the eight operations below. INFERRED: the local input and response semantics are simulator contracts, not native server parity.

## What it must do

- [x] INFERRED: accept the original decoded talent entries, create a named saved loadout, and publish its creation through the existing config lifecycle (ClassTalentsDocumentation.lua:207–224).
- [x] INFERRED: Retail Open All observes the same retrieval pending state as Forever; successive retrievals claim money and attachments (MailInfoDocumentation.lua:51–57).
- [x] INFERRED: LeaveSingleLFG removes only the specified queued wing or matching proposal and notifies the original Raid Finder (Shared/RaidFinder.xml:239–252). R88h160 establishes JoinSingleLFG, not cancellation.
- [x] INFERRED: Retail modified clicks use the same button context and profession gear query as Forever; Shift-left splits an ordinary stack (TradeSkillUIDocumentation.lua:843).
- [x] INFERRED: party popup RAF visibility follows a supplied GUID relationship; an unsupplied GUID has no link (RecruitAFriendDocumentation.lua:126).
- [x] INFERRED: the player popup displays loot specialization options when the current class has catalog specializations (SpecializationSharedDocumentation.lua:84).
- [x] INFERRED: canceling acceptance leaves the trade open and preserves the offer; the original acceptance highlight clears (TradeFrame.lua:225–231).
- [x] INFERRED: View in Dressing Room reads the supplied appearance list of the selected inspected GUID; no observation returns no values (TransmogItemsDocumentation.lua:495).

- [ ] INFERRED: the same original popups read per-GUID pet duel and voice observations, local server identity, control state, and supplied Garrison visit state (UnitDocumentation.lua:784,2261; VoiceChatDocumentation.lua:544; PlayerScriptDocumentation.lua:988; UnitPopupSharedButtonMixins.lua:2826 and Standard/UnitPopupButtons.lua:566).

## How it works

- [Runtime surface and systems](../wiki/index.md).

## Implementation inventory

- `src/c_api/class_talent_configs/retail.rs` — saved loadout creation.
- `crates/sim-items/src/c_api/c_mail.rs` — shared mail pending state.
- `src/c_api/c_lfg_info.rs` — selected queue cancellation.
- `crates/sim-items/src/c_api/c_trade_skill_profession_info.rs` and `src/lua_api/globals/real/modifier_keys.rs` — profession catalog and button context.
- `src/c_api/c_recruit_a_friend.rs` and `crates/sim-items/src/lua_api/globals/real/loot_specialization.rs` — popup visibility inputs.
- `crates/sim-system/src/c_api/c_trade_info.rs` — local acceptance withdrawal.
- `src/c_api/c_transmog_collection.rs` — inspected appearance input and list retrieval.

## Tests asserting this spec

- `tests/retail_visible_ui_14.rs` — original Retail consumers.
- `tests/lfg_queue_consumers.rs` — original two-wing Raid Finder action.
- `tests/forever_visible_ui_13.rs` — Forever preservation.

## Known gaps (current cycle)

- [ ] UNKNOWN: precise purchased-rank/choice fidelity and native acceptance.
- [ ] UNKNOWN: exact native validation, transport, response timing, and inspection-cache lifetime.

## Out of scope

- Native wire-format validation, remote services, 3D fidelity and secure physical popup dispatch.
