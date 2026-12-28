# Plural words in text

Source: clean-room answer 423 (Retail 12.1.5, PTR, WoW Forever 1.60.1, Mists 5.5.4; English clients). Each rule has its label for these clients (R, T, F, M). On Era, Anniversary and Wrath all rules are **INFERRED**.

A code `|4singular:plural;` shows one of its forms.

## What it must do

### Where the word is chosen

- [ ] `SetText` and `SetFormattedText` of a FontString and a Button store the word. `GetText` returns it (**VERIFIED** R, T, F, **INFERRED** M). XML `text` does the same (**VERIFIED** R, F, M, **INFERRED** T). That `SetText` always has the step on is **INFERRED**; for `SetFormattedText` it is **VERIFIED** on R and **INFERRED** on the others.
- [ ] `SetText` compares the new text after the choice with the stored text. The same raw text again causes no layout. **VERIFIED**.
- [ ] Rows of a GameTooltip (`SetText`, `AddLine`, `AddDoubleLine`, client rows) store the word (**VERIFIED** R, **INFERRED** T, F, M; client rows **INFERRED** on all). `C_TooltipInfo` data keeps the code (**INFERRED** R, T, F; not checked on M). UNKNOWN: one item row of R that has the word in the data too.
- [ ] `AppendText` of a GameTooltip stores the word; a number in the present text counts. **INFERRED**: the answer does not name this function.
- [ ] SimpleHTML chooses in each block (**VERIFIED** R, **INFERRED** T, F, M). A number in an earlier block does not count (**INFERRED**).
- [ ] A message frame stores the raw message (`GetMessageInfo`). Its line on screen has the word, also for the place of a hyperlink. **INFERRED**, except the line of a MessageFrame on R (**VERIFIED**).
- [ ] An EditBox draws the code as written (**VERIFIED**) and stores it (**INFERRED**).
- [ ] `CopyToClipboard(text, true)` keeps the code. UNKNOWN whether the native removal of markup also chooses the word; the simulator keeps the code.
- [ ] The order of `SetText` is: general cut, choice of the word, cut to XML `bytes` ([text limits](fontstring-text-limits.md)). **INFERRED** from answers 341 and 423.

### Which form

**VERIFIED** on R, T, F, M, unless a rule says otherwise. That English selects the rule of the first form is **INFERRED**.

- [ ] The number is the last run of ASCII digits before the code, at any distance. Without digits it is 0. A sign, a point and a comma are not part of it: `1.5` is 5 and `1,000` is 0.
- [ ] The first form shows only for the number 1.
- [ ] Digits in a complete color code (`|cAARRGGBB`, `|cnNAME:`) do not count. Digits in an incomplete color code and in texture, atlas, link and `|K` codes count.
- [ ] Digits in the forms of an earlier code do not count.
- [ ] A run of digits above 32 bits wraps. **INFERRED**.
- [ ] Leading spaces of the chosen form are removed.
- [ ] `||4` is text, and its 4 is a digit. `|4` before a digit is text.

### Codes with an error

**VERIFIED** on R, T, F, M.

- [ ] `|4day;` has one form: `1 day`, and nothing for another number.
- [ ] Without `;`, the text after a `:` that ends the chosen form is lost: `1 |4day:days left` is `1 day`, `2 |4day:days left` is `2 days left`.
- [ ] Without `:` and `;`, the number 1 keeps the rest of the text; another number loses it.
- [ ] Of more than two forms, a number other than 1 shows the second.

## How it works

- `crates/sim-render/src/plural_words.rs`: the choice.
- `src/lua_api/frame/methods/text_attribute_event/text.rs`: `stored_text`, the order with the limits.
- `src/lua_api/tooltip.rs`: `TooltipLine::choose_words`.
- `src/lua_api/simple_html/document.rs`: `finish_block`.
- `crates/sim-gui/src/iced_app/message_frame_render.rs`: the text of a line on screen.

## Tests asserting this spec

- `crates/sim-render/src/plural_words.rs`
- `tests/plural_words.rs`
- `src/loader/tests/xml_font_string_plurals.rs`
- `crates/sim-gui/src/iced_app/hyperlink_tests.rs`

## Out of scope

- The rules of other languages.
