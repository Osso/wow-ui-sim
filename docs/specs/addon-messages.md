# Outbound addon messages

Forever exposes three state-backed namespace senders, and Retail exposes `C_ChatInfo.SendAddonMessage`, in `src/c_api/addon_messages.rs`. Successful calls append outbound intent to the existing environment-local `SimState.message_log`; they do not deliver messages. See [Lua API](../wiki/systems/lua-api.md#forever-outbound-addon-messages).

[Addon-message prefix registration](addon-message-prefixes.md) is a separate
environment-local subscription registry and does not change these senders.

## What it must do

### Documented surface and security

Checked items mean implemented behavior with independent bounded acceptance, not exhaustive branch/profile proof. Other-profile absence and numeric ID shape guards remain source-only where noted below.

Pinned `wowforever/AddOns/Blizzard_APIDocumentationGenerated/ChatInfoDocumentation.lua:516/535` declares required `cstring` prefix/message, optional chatType (default PARTY) and target, and `SecretArguments = NotAllowed`. Normal result is non-nil; logged result is nilable. `BattleNetDocumentation.lua:279` declares numeric gameAccountID, required `stringView` prefix/data, non-nil enum result and `AllowedWhenUntainted`. These are source contracts, not native-client probes.

- [x] Publish `C_ChatInfo.SendAddonMessage`, `SendAddonMessageLogged`, and `C_BattleNet.SendGameData` under `client-wowforever`; leave existing enum publication unchanged.
- [x] Retail publishes `C_ChatInfo.SendAddonMessage` with two required `cstring` arguments, two optional `cstring` arguments, and one non-nil `SendAddonMessageResult` return, as declared by pinned Retail `ChatInfoDocumentation.lua:516-532`.
- [x] Retail rejects missing required and invalid boolean/table/function arguments, converts strings and numbers, skips nil optional arguments, and rejects secret arguments without appending records. Native channel acceptance and result values remain unknown.
- [x] Forever rejects missing/wrong required types and wrong non-nil optional types without appending records; it does not coerce numbers into strings or string IDs into numbers.
- [x] Reject secrets in all four chat arguments even for secure callers. BattleNet accepts wrapped numeric/string arguments only through existing VM-authenticated untainted access; ordinary tainted calls remain allowed and caller taint must not be cleared.

### Inferred local acceptance policy

Every limit, validation/result mapping, channel rule and local acceptance rule below is simulator policy/inference, not native-verified behavior. Retail argument conversion follows verified Retail 70688 evidence in `pr46-49-decomp-answers.md` §R88l.11; the Retail sender's result mapping and channel acceptance reuse the Forever simulator policy and remain inferred. Local AceComm evidence grounds the 16-byte prefix and 255-byte chat bounds. Actual BugSack ChatThrottleLib's BattleNet wrapper comment names 4078 as the native limit while choosing 255 for fairness; the simulator uses 4078, not that wrapper's fairness cap.

- [x] Require 1–16 UTF-8 bytes in prefix (`InvalidPrefix=1` otherwise); allow empty payload, cap chat payload at 255 bytes and BattleNet at 4078 (`InvalidMessage=2` on overflow). No NUL-specific validation is claimed.
- [x] Default omitted/nil chatType to PARTY. PARTY requires `party_group_active`. GUILD requires `world.guild_name` (`NotInGuild=10`). WHISPER requires nonempty target (`TargetRequired=6`), without inventing recipient availability. CHANNEL and INSTANCE_CHAT have no local routing model (`GeneralError=9`); other channels return `InvalidChatType=4`. No channel normalization is inferred. Retail result and channel mapping remains inferred.
- [ ] RAID uses the shared raid-group predicate and returns `NotInGroup=5` if it is false. The group must be active. In Retail and Forever, an explicit raid kind permits RAID even with one peer, and an explicit party kind rejects RAID regardless of roster size. With no explicit kind, the active group still needs at least six peers, not counting the player. PTR retains the active six-peer rule and does not consult explicit kind. This change is source-verified; runtime proof is not recorded here.
- [x] BattleNet requires a finite positive integral ID representable by the existing i32 game-account field (`GeneralError=9` otherwise). Resolve only nested friend game-account IDs whose `is_online` is true; absent/offline targets, including friend-account IDs, return `TargetOffline=12`.
- [x] On acceptance return `Success=0` and append one ordered record: chat kind `addon` or `addon_logged`, prefix/message/channel/target; BattleNet kind `bnet_game_data`, prefix/data, empty channel, decimal game-account target. Distinct logged kind is not native logging/throttling. Both chat methods return a result on every modeled content/routing outcome; logged nil outcomes remain unmodeled.
- [x] Rejection leaves existing records and pending events unchanged. An accepted message that comes back to the player queues one event; see [Returned messages](#returned-messages). State, recipient availability and logs remain environment-local.
- [x] Preserve legacy global `SendAddonMessage`: permissive argument extraction, no return values, existing record. Its `CHAT_MSG_ADDON` follows [Returned messages](#returned-messages). Do not alias it unconditionally to namespace status-returning behavior.

## Returned messages

The return to the sender is a simulator choice. VERIFIED on Retail, Forever, PTR and Mists: the send function makes no local echo, and the receive path does not drop the player's own message. UNKNOWN: which messages the server returns to their sender, and all of this on Era, Anniversary and Wrath.

The legacy global and `C_ChatInfo.SendAddonMessage` (Retail, Forever) queue `CHAT_MSG_ADDON` only when the message comes back to the player. `C_ChatInfo.SendAddonMessageLogged` queues `CHAT_MSG_ADDON_LOGGED` with the same payload (VERIFIED payload: `ChatInfoDocumentation.lua:821`). A logged message sends only this event, never `CHAT_MSG_ADDON` too (VERIFIED on Retail, Forever, PTR and Mists). A nil or empty legacy channel means `PARTY`. The `C_Commentator` senders queue no event.

- [x] `PARTY` returns in an active group, `RAID` in a raid group, `GUILD` in a guild (INFERRED routing).
- [x] `WHISPER` returns only when the target is the player (INFERRED). A whisper to another player sends no event.
- [x] Other channels send no event.
- [x] Except on Wrath 3.3.5a, the prefix must be registered (INFERRED: the client sends its prefix list to the server and does not filter at receipt, so the server filters). An empty prefix is dropped and one of more than 16 bytes is invalid (VERIFIED on the same four builds), so neither can be registered.
- [x] Payload: `prefix, text, channel, sender, target, zoneChannelID, localID, name, instanceID`. `sender` is `Name-NormalizedRealm`; `target` equals it for a whisper and is empty otherwise (INFERRED; the native value for each chat type is UNKNOWN). The channel values are `0, 0, "", 0`: VERIFIED for a message without a channel object, INFERRED that these chat types have none.
- [x] Wrath 3.3.5a: `prefix, text, channel, sender`, without realm or registration (INFERRED; that client has no API documentation).

## How it works

- [Lua API](../wiki/systems/lua-api.md#forever-outbound-addon-messages) — registration and backing state.

## Implementation inventory

- `src/c_api/addon_messages.rs` — strict parsing/security, acceptance and records.
- `src/c_api/mod.rs`, `src/c_api/registration.rs` — Forever-only module/chat publication.
- `src/c_api/c_battle_net.rs` — Forever-only BattleNet sender wiring.
- `src/lua_api/globals/message_verbs.rs` — legacy sender, and the returned event of all senders.

## Tests asserting this spec

- `tests/addon_messages.rs` — Forever enum, record, rejection, byte-bound, group/guild, typed-error, secret/taint, BattleNet and isolation behavior.
- `tests/retail_send_addon_message.rs` — Retail consumer call shape, result count, number conversion and invalid-argument rejection.
- `tests/party_convert_to_raid.rs` — `original_unit_popup_raid_addon_send_follows_explicit_group_kind` checks `NotInGroup=5` before conversion, `Success=0` after the original UnitPopup converts a one-peer party to raid, and `NotInGroup=5` after conversion back to party, even after the party grows to six peers. It checks one new record per successful sender, none on rejection, and no change to the pending event count. Retail checks `SendAddonMessage`; Forever also checks `SendAddonMessageLogged`.
- Retail baseline (source inspection at `bd97d368de`): the sender still required six peers after `IsInRaid()` recognized explicit conversion, so the one-peer raid took the `NotInGroup=5` path and appended no record. This is simulator evidence, not a native result or a test execution receipt.
- `tests/message_verbs.rs` — seven unchanged legacy controls.
- Tests-only `79bedc49e`: retained RED artifacts in `/home/osso/.local/state/wow-ui-sim-proof/addon-messages-2026-10-01/` show 22 cases, nine passes and thirteen assertion failures of unmodeled behavior, not missing methods. The minimal environment already exposed callable namespace senders: `require_senders` passed its function-type checks before the behavior assertions failed (`red.stderr:165–166` and other failure traces). Earlier actual BugSack `MissingRequirements` came from nil-symbol-access diagnostics, not `RequiresAPI` TOC metadata. The runtime fallback synthesizes nil-returning callables, explaining why function-type checks passed before RED behavior failures.
- Main artifacts at source `255adcbde` (unchanged during build) show build exit 0 and **36/36 GREEN**, exit 0: 15 messaging cases including one legacy-global contract, seven additional legacy controls, twelve module cases, one cached RestrictedExecution case and one real current-local BugGrabber/BugSack workflow. `green-build-ledger.json`, `green-ledger.json`, full `green.stdout` and `green.stderr` are retained beside RED. The intentional module-failure diagnostic and twice-dispatched capture marker are expected, not a zero-diagnostics claim. `verify-artifacts.json` is the earlier source audit; its pending-GREEN wording predates these main artifacts. `verify-green.json` independently confirms 36/36 exit 0 and one default `cargo fmt --check` and one default `cargo check --offline`, each exit 0 with zero warnings at `255adcbde`; docs-only `54c6bfaf2` preserves all 3252 build inputs. No addon-inventory credit follows.

## Known gaps (current cycle)

- [x] Observe parent targeted GREEN: 36/36, exit 0, unchanged build inputs at `255adcbde`.
- [x] Independent bounded final acceptance and default `cargo fmt --check` / `cargo check --offline`: `verify-green.json`, each invoked once, exit 0, zero warnings. Two source-audit readability findings are nonblocking, not correctness failures.
- [ ] Other-profile sender absence and every finite/fractional/NaN/infinite/overflow ID branch are source-reviewed, not individually runtime-proven.
- [ ] Rust `MessageLogEntry` string fields cannot represent arbitrary non-UTF-8 `stringView` payload bytes. Current boundary rejects them explicitly rather than coercing or claiming binary support; fixtures cover UTF-8/ASCII only.

## Out of scope

Network delivery/queues, incoming events from other players, native throttling/lockdown/channel rate limits, logged nil outcome modeling, unmodeled routing, native-client parity and vendor changes. These have no backing system/evidence in this bounded goal.
