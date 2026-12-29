"""The spell texts whose `$` tokens the simulator resolves itself.

`gen_item_effect_texts.py` uses this module: each effect that such a text names needs a row in
`data/item_effect_texts/<client>-amounts.tsv`. The texts are in Rust sources, except the ones that
Forever reads from its spell cache and the aura texts of Retail.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHARED = "crates/sim-data/data/spell_descriptions.rs"
RESOLVER = "src/spell_description_resolver.rs"
FOREVER = (
    "src/spell_descriptions.rs",
    "src/forever_starter_spells.rs",
    "src/c_api/forever_talents/spell_catalog.rs",
)
FOREVER_CACHE_IDS = "data/forever-spell-ids.txt"
BOOK = "src/lua_api/globals/spellbook_data.rs"
RETAIL_BOOK = "src/lua_api/globals/spellbook_data/retail.rs"
RETAIL_AURAS = "data/spell-catalog/retail-aura-description-comparison.json"

RUST_TEXT = r'(?:r(?P<hashes>#*)"(?P<raw>.*?)"(?P=hashes)|"(?P<text>(?:[^"\\]|\\.)*)")'
SHARED_ENTRY = re.compile(r"\(\s*(\d+),\s*" + RUST_TEXT, re.S)
# `133 => "text"`, also with `Some(`, `return` or `{` before the text.
MATCH_ARM = re.compile(r"\b(\d+)(?:u32)?\s*=>[\s{]*(?:return\s+)?(?:Some\(\s*)?" + RUST_TEXT, re.S)
# `465u32 => DEVOTION_DESCRIPTION`, and the constant.
CONST_ARM = re.compile(r"\b(\d+)(?:u32)?\s*=>\s*([A-Z_]+)\b")
CONST_TEXT = re.compile(r"const ([A-Z_]+): &str = " + RUST_TEXT, re.S)
# A name behind `$@` that a client has.
CLIENT_NAME = re.compile(r'\("(\w+)", Name::')
# The variables `$<name>` of a spell in the resolver.
VARIABLES_ARM = re.compile(r"\b(\d+) => &\[(.*?)\]", re.S)
VARIABLES_CONST = re.compile(r"_VARIABLES: .*?&\[(.*?)\];", re.S)
# The values that come from the rows of a spell: amounts, periods, radii, chain amplitudes, durations, counts.
AMOUNT = re.compile(r"\$(?:[*/]\d+;)?(?:\d*(?:proccooldown|[smoSMO]|[taAdfFxhnuiHNUI](?![A-Za-z]))\d*|<\w+>)")
# The variables without a value in the resolver: `$<name>`, and the letters and names of the other ones.
UNREAD = re.compile(r"<\w+>|\$(?:[*/]\d+;)?\d*(?:[beErRT](?![A-Za-z])|ec|procrppm|ctrmax|sw)")
# A variable or an expression of a text. Two texts that differ only here can show the same.
VARIABLE = re.compile(
    r"\$\{[^}]*\}(?:\.\d)?|\$\?[^\[]*|\$@\w+|\$<\w+>|\$[lg][^;]*;|\$(?:[*/]\d+;)?\d*[A-Za-z]\d*"
)
# A spell of a book in Rust, `passive(3127)`, and the lines of the professions, that each client has.
BOOK_SPELL = re.compile(r"\b(?:spell|passive)\((\d+)\)")
PROFESSIONS = re.compile(r"static (?:BLACKSMITHING|MINING)_SPELLS.*?\];", re.S)
# The text of another spell.
OTHER_TEXT = re.compile(r"\$@spell(desc|aura)(\d+)")
ESCAPES = {"n": "\n", "r": "\r", "t": "\t"}


def rust_text(match):
    """The value of a Rust string literal. Only the tokens in it matter."""
    if match["raw"] is not None:
        return match["raw"]
    joined = re.sub(r"\\\n\s*", "", match["text"])
    return re.sub(r"\\(.)", lambda escape: ESCAPES.get(escape[1], escape[1]), joined)


def entries(path, pattern):
    source = (ROOT / path).read_text()
    return [(int(match[1]), rust_text(match)) for match in pattern.finditer(source)]


def constant_entries(path):
    source = (ROOT / path).read_text()
    texts = {match[1]: rust_text(match) for match in CONST_TEXT.finditer(source)}
    return [(int(spell), texts[name]) for spell, name in CONST_ARM.findall(source) if name in texts]


def client_names():
    source = (ROOT / "src/spell_description_resolver/references.rs").read_text()
    return sorted(set(CLIENT_NAME.findall(source)))


def variables():
    source = (ROOT / RESOLVER).read_text()
    yield from ((int(match[1]), match[2]) for match in VARIABLES_ARM.finditer(source))
    effects = (ROOT / "src/spell_description_resolver/retail_effects.rs").read_text()
    yield from ((0, match[1]) for match in VARIABLES_CONST.finditer(effects))


def forever_texts(tables):
    for path in FOREVER:
        yield from entries(path, MATCH_ARM)
        yield from constant_entries(path)
    rows = tables.by_id("Spell")
    for spell in map(int, (ROOT / FOREVER_CACHE_IDS).read_text().split()):
        yield spell, rows[spell]["Description_lang"]
        yield spell, rows[spell]["AuraDescription_lang"]


def retail_aura_texts():
    for spell, row in json.loads((ROOT / RETAIL_AURAS).read_text())["spells"].items():
        yield int(spell), row["aura_description"] or ""


def shared_spells():
    return {spell for spell, _ in entries(SHARED, SHARED_ENTRY)}


def replaced_texts(tables):
    """The spells of the shared Retail extract that need the text of the client: its words, numbers, colors, marks or
    breaks are others, or its values. The effects of such a Retail text do not fit the spell of the client. Also the
    spells whose text contains the text of a spell that the extract does not have. A spell without a text in the
    client shows nothing."""
    rows = tables.by_id("Spell")
    shared = dict(entries(SHARED, SHARED_ENTRY))
    for spell, text in shared.items():
        if spell not in rows:
            continue
        own = rows[spell]["Description_lang"] or ""
        others = OTHER_TEXT.findall(own)
        if (
            VARIABLE.sub("$", own) != VARIABLE.sub("$", text)
            or AMOUNT.findall(own) != AMOUNT.findall(text)
            or any(kind == "aura" or int(other) not in shared for kind, other in others)
        ):
            yield spell


def unread_texts():
    """The spells of the shared Retail extract with a variable that the resolver cannot read. The resolver has the
    variables of some spells."""
    defined = {spell for spell, _ in variables()}
    for spell, text in entries(SHARED, SHARED_ENTRY):
        if spell not in defined and UNREAD.search(text):
            yield spell


def book_spells(client):
    """The spells of the spellbooks of all classes and races, with all ranks: the lists that `spellbook_data` reads.
    The host supplies the rows of the pet book, so it has no list."""
    source = (ROOT / BOOK).read_text()
    if client in ("retail", "ptr"):
        source += (ROOT / RETAIL_BOOK).read_text()
        return set(map(int, BOOK_SPELL.findall(source)))
    rows = (ROOT / f"data/spellbook/{client}.tsv").read_text()
    professions = "".join(PROFESSIONS.findall(source))
    return set(map(int, re.findall(r"^S\t(\d+)\t", rows, re.M) + BOOK_SPELL.findall(professions)))


def spells_of_trait_texts(tables):
    """The spells whose text is in the own text of a talent, as `$@spelldesc432496` in the one of Holy Armaments, and
    that the shared Retail extract does not have."""
    if tables.client not in ("retail", "ptr", "wowforever"):
        return
    shared = dict(entries(SHARED, SHARED_ENTRY))
    for row in tables.rows("TraitDefinition"):
        for _, spell in OTHER_TEXT.findall(row["OverrideDescription_lang"] or ""):
            if int(spell) not in shared:
                yield int(spell)


def raw_texts(tables, generated):
    """`(spell, text)` of each text of the client. The shared Retail extract is the last source, so
    it does not count for the spells in `generated`."""
    yield from variables()
    if tables.client == "wowforever":
        yield from forever_texts(tables)
    if tables.client in ("retail", "ptr"):
        yield from retail_aura_texts()
    known = tables.by_id("Spell")
    for spell, text in entries(SHARED, SHARED_ENTRY):
        if spell in known and spell not in generated:
            yield spell, text
