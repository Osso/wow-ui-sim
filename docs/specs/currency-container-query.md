# Currency-container query

Retail and PTR `C_CurrencyInfo.IsCurrencyContainer(currencyID, quantity)` returns one boolean. The generated Retail declaration is `CurrencyInfoDocumentation.lua:442-455`. Both arguments require signed 32-bit numeric conversion, with range checked before truncation. A currency matches if any associated row has an inclusive minimum and an inclusive maximum, or a zero maximum. Unknown currencies return false. These decisions are VERIFIED and the boolean publisher is EMULATED in WM53-A.

Rows come from the 70391 `CurrencyContainer.csv` export, SHA-256 `438d4627054979bfc6fcb81fac3d1673400a1752b6ee0ded6ae4ef91ead01dd0`. The CurrencyTypeID, MinAmount and MaxAmount column meanings are INFERRED; their equality to 70688 data is unknown. Regenerate with `python3 tools/gen_currency_containers.py <CurrencyContainer.csv> crates/sim-data/data/blizzard/currency_containers.rs`. Two independent outputs had SHA-256 `bfbf15b656c14aac9bb4f0eda14632f3d7d98f232640f3266c1e50a63afc6236`.

Native secret-policy installation and output secrecy remain unknown; this model does not claim secret parity.

Mists, Era and Anniversary declare the same function and register the same handler with the same argument checks, over an empty table: every currency gives false. VERIFIED: `CurrencyContainer.db2` (file 1934603) in the local installs of Mists 5.5.4.71089 and Era 1.15.9.70576 has 0 records. INFERRED: the pinned builds 5.5.4.70268 and 1.15.9.70003, and Anniversary, which was not read, are empty too. The stock consumer is `Blizzard_FrameXMLUtil/CurrencyContainer.lua:11-17`. Wrath has no such function.

INFERRED best guess for Forever: its pinned `CurrencyInfoDocumentation.lua:442–455` declares the same arguments and boolean result. The original `Blizzard_FrameXMLUtil/CurrencyContainer.lua:11–17` uses the currency ID and reward quantity to choose the container-display branch, and the addon's TOC selects that file at line 29. Forever reuses the simulator scenario's generated ranges, not a verified 70707 native catalog.
