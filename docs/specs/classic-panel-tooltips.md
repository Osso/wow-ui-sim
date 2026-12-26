# Classic panel tooltips

`GameTooltip` setters of the auction, guild bank, currency, glyph, item upgrade and mastery panels on Mists, Era, Anniversary and Wrath. Source: `src/lua_api/frame/methods/widgets/tooltip/panel_rows.rs`.

## What it must do

| Method | Registered on | Stock caller |
|---|---|---|
| `SetAuctionItem(list, index)` | all four | `Blizzard_AuctionUI` item buttons |
| `SetAuctionSellItem()` | all four | `Blizzard_AuctionUI` sell item button |
| `SetGuildBankItem(tab, slot)` | Mists, Wrath | `Blizzard_GuildBankUI` slot buttons; the stock TOC excludes Era and Anniversary |
| `SetCurrencyByID(id, quantity)` | Mists, Era, Anniversary | loot, merchant, currency and embedded reward rows |
| `SetUpgradeItem()` | Mists | `Blizzard_ItemUpgradeUI` item button |
| `SetGlyphByID(glyphID)` | Mists | `Blizzard_GlyphUI` list button |
| `AddSpellByID(spellID)` | Mists | mastery row of the character frame |

- [ ] An item row shows the item tooltip and runs `OnTooltipSetItem` before the tooltip shows. None of these methods returns a value; the simulator has no battle pet rows.
- [ ] An empty or unknown row keeps the old content and raises no error. INFERRED: the native rules were not examined.
- [ ] `AddSpellByID` adds the spell rows below the present rows. It does not show the tooltip and runs no script (INFERRED).
- [ ] INFERRED: `SetUpgradeItem` shows the placed item as it is now.
- [ ] INFERRED: `SetGlyphByID` shows the glyph name and runs no script.

## Tests asserting this spec

- `tests/classic_auction_house.rs`
- `tests/classic_guild_bank.rs`
- `tests/mists_item_upgrade.rs`
- `tests/mists_glyph_mastery_tooltips.rs`

## Known gaps (current cycle)

- [ ] The upgraded stats of `SetUpgradeItem` and the description rows of `SetGlyphByID` are not modelled. The Mists glyph list is a temporary bootstrap table with one glyph.
- [ ] `SetLFGDungeonReward`, `SetLFGDungeonShortageReward` (Mists, Wrath): no input supplies reward rows on these clients, and `GetLFGDungeonRewardInfo` is absent.
- [ ] `SetLFGCompletionReward` (Wrath): `GetLFGCompletionReward` is absent.
- [ ] `SetItemKey` (Mists): only `Blizzard_AuctionHouseUI` calls it, and the stock code loads the legacy `Blizzard_AuctionUI` while `IsUsingLegacyAuctionClient()` is true.
