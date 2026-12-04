# Retail visible UI audit 18

VERIFIED: At base `db91e8553`, twelve original UI routes reproduced failed actions or missing presentation. The repairs use the existing Rust models. The pinned UI build is `12.1.5.70783`; R88h171 is static native evidence from `12.1.5.70688`.

## Producer boundaries

| Rank | Verified consumer/native boundary | Simulator policy or unverified behavior |
|---|---|---|
| 1–3 | VERIFIED: Upgrade selects item identity before clearing the cursor. The quest item dispatch resolves a log index, not a quest ID or spell ID supplied by the button. Graphics applies the trial mode before the original timer opens. | INFERRED: restore the simulator's displaced bag record when selecting; do not claim a native transfer. Quest dispatch is not cast completion. Actual monitor and resolution transition behavior is UNKNOWN. |
| 4–5 | VERIFIED: Split stages a cursor operation in the interaction's tab and slot. Native amount validation uses an ItemSparse field. The enabled query stages literal true; tab permissions project three selected-rank bits and one signed stack limit. | INFERRED: settle the partial stack locally through the existing withdrawal model. Native withdrawal debit and reconciliation are UNKNOWN. |
| 6–7, 9, 12 | VERIFIED: the stable passes pet numbers for commands and a slot for diet. The native diet builder tests mask bits against food record IDs. | INFERRED: update the existing roster projections together and defer one stable refresh. Native action acknowledgements and food iterator order are UNKNOWN. |
| 8, 10, 11 | VERIFIED: the recipe response has recipe, parent skill line and expansion skill line inputs. PvP links use talent IDs, spell names, and a second numeric result. The mail getter projects three sender slots rather than deriving them on demand. | INFERRED: derive the mail slots at inbox receipt and update boundaries. Native mail producer ordering and server policy are UNKNOWN. |

## Sources

- [Upgrade cursor selection](../../specs/item-upgrade-cursor-selection.md), [quest items](../../specs/tracked-quest-item-use.md), and [display mode](../../specs/display-mode-confirmation.md)
- [Guild bank split and permissions](../../specs/guild-bank-retail-split-and-permissions.md) and [stable actions and diet](../../specs/retail-stable-pet-actions.md)
- [Tracked recipes](../../specs/tracked-recipe-open.md), [PvP chat links](../../specs/pvp-talent-chat-link.md), and [minimap mail](../../specs/minimap-unread-senders.md)
- [Original-consumer tests](../../../tests/retail_visible_ui_18.rs)

## See Also

- [[consumer-selection-and-red-proof]] — runtime selection and qualification of original consumers.
