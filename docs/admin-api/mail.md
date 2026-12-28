# Mail

| Function | Description |
|----------|-------------|
| `A_Admin.AddMail(...)` | Add a mail item to the inbox |
| `A_Admin.ClearInbox()` | Remove all mail from the inbox |
| `A_Admin.SetInboxCount(n)` | Set the number of unread mail items |

`A_Admin.AddMail(sender, subject, body, money, items, daysLeft, textCopyEligible, stationery)` accepts an optional nonnegative finite remaining lifetime in days. Omit `daysLeft` to retain the normal 30-day fixture. On Forever, this fixture treats a nonempty body as an eligible player letter unless `textCopyEligible` is explicitly `false`. Empty bodies are not eligible. `stationery` is a number of the `Stationery` table: 41 for a normal letter (the default), 61 for a GM, 62 for the auction house. This host contract does not assert the native system-mail policy.
