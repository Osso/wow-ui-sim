"""The spell texts whose `$` tokens the simulator resolves itself.

`gen_item_effect_texts.py` uses this module: each effect that such a text names needs a row in
`data/blizzard/item_effect_texts/<client>-amounts.tsv`. The texts are in Rust sources, except the ones that
Forever reads for the spells of a fixed list and the aura texts.
"""

import collections
import re
from pathlib import Path

from class_ability_rows import class_ability_rows, talent_spells as class_talents
from talent_points import CLIENTS as TALENT_CLIENTS

ROOT = Path(__file__).resolve().parent.parent
SHARED = "crates/sim-data/data/blizzard/spell_descriptions.rs"
RESOLVER = "crates/sim-combat/src/spell_description_resolver.rs"
FOREVER = (
    "crates/sim-combat/src/spell_descriptions.rs",
    "crates/sim-combat/src/forever_starter_spells.rs",
    "crates/sim-combat/src/c_api/forever_talents/spell_catalog.rs",
)
FOREVER_SPELL_IDS = "data/blizzard/forever-spell-ids.txt"
BOOK = "crates/sim-base/src/lua_api/globals/spellbook_data.rs"
RETAIL_BOOK = "crates/sim-base/src/lua_api/globals/spellbook_data/retail.rs"
# The auras that the simulator applies itself: the buffs and debuffs of the seeded units, and the seeded mounts.
SEEDED_AURAS = "crates/sim-base/src/lua_api/game_data/seeded_auras.rs"
SEEDED_MOUNTS = "crates/sim-base/src/lua_api/state_defaults.rs"
FOREVER_MOUNTS = "data/blizzard/db2/wowforever-1.60.1.71619/MountRows.tsv"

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
AMOUNT = re.compile(r"\$(?:[*/]\d+;)?(?:\d*(?:proccooldown|[smoSMO]|[taAdefFxhnuivHNUIV](?![A-Za-z]))\d*|<\w+>)")
# The variables without a value in the resolver: `$<name>`, and the letters and names of the other ones.
UNREAD = re.compile(r"<\w+>|\$(?:[*/]\d+;)?\d*(?:[bErRT](?![A-Za-z])|ec|procrppm|maxcast|ctrmax|sw)")
# A variable or an expression of a text. Two texts that differ only here can show the same.
VARIABLE = re.compile(
    r"\$\{[^}]*\}(?:\.\d)?|\$\?[^\[]*|\$@\w+|\$<\w+>|\$[lg][^;]*;|\$(?:[*/]\d+;)?\d*[A-Za-z]\d*"
)
# The spell of a variable, `$20185d`.
NAMED_SPELL = re.compile(r"\$(?:[*/]\d+;)?(\d+)[A-Za-z]")
# A spell of a book in Rust, `passive(3127)`, and the lines of the professions, that each client has.
BOOK_SPELL = re.compile(r"\b(?:spell|passive)\((\d+)\)")
PROFESSIONS = re.compile(r"static (?:BLACKSMITHING|MINING)_SPELLS.*?\];", re.S)
# `(19740, "player", true)` and `(7386, 30.0, 1, None)`.
SEEDED_AURA = re.compile(r"\((\d{3,}), ")
# `spell_id: 458` and `older_mount((246, 59567, 236230)`.
SEEDED_MOUNT = re.compile(r"\bspell_id: (\d+)|\bolder_mount\(\(\d+, (\d+)")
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
    source = (ROOT / "crates/sim-combat/src/spell_description_resolver/references.rs").read_text()
    return sorted(set(CLIENT_NAME.findall(source)))


def variables():
    source = (ROOT / RESOLVER).read_text()
    yield from ((int(match[1]), match[2]) for match in VARIABLES_ARM.finditer(source))
    effects = (ROOT / "crates/sim-combat/src/spell_description_resolver/retail_effects.rs").read_text()
    yield from ((0, match[1]) for match in VARIABLES_CONST.finditer(effects))


def forever_texts(tables):
    for path in FOREVER:
        yield from entries(path, MATCH_ARM)
        yield from constant_entries(path)
    rows = tables.by_id("Spell")
    for spell in map(int, (ROOT / FOREVER_SPELL_IDS).read_text().split()):
        yield spell, rows[spell]["Description_lang"]


def seeded_auras(client):
    """The auras and the mounts that the simulator applies on some client."""
    read = lambda path: (ROOT / path).read_text()
    auras = SEEDED_AURA.findall(read(SEEDED_AURAS))
    mounts = [spell or older for spell, older in SEEDED_MOUNT.findall(read(SEEDED_MOUNTS))]
    if client in ("era", "wowforever"):
        mounts = [row.split("\t")[1] for row in read(FOREVER_MOUNTS).splitlines() if row[:1].isdigit()]
    cached = read(FOREVER_SPELL_IDS).split() if client == "wowforever" else []
    return set(map(int, auras + mounts + cached))


def aura_texts(tables, spells):
    """`{spell: text}` of the auras of `spells`, of the spells that these trigger, and of the seeded auras. Also the
    auras that such a text names."""
    known = tables.by_id("Spell")
    triggered = {
        int(row["EffectTriggerSpell"]) for row in tables.rows("SpellEffect") if int(row["SpellID"]) in spells
    }
    wanted = spells | triggered | seeded_auras(tables.client)
    texts = {}
    while wanted := {spell for spell in wanted if spell in known} - texts.keys():
        texts |= {spell: known[spell]["AuraDescription_lang"] or "" for spell in wanted}
        named = [text for spell in wanted for text in (texts[spell], known[spell]["Description_lang"] or "")]
        wanted = {int(spell) for text in named for kind, spell in OTHER_TEXT.findall(text) if kind == "aura"}
    return {spell: text for spell, text in sorted(texts.items()) if text.strip()}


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
    """The spells of the spellbooks of all classes and races, with all ranks: the lists that `spellbook_data` reads."""
    source = (ROOT / BOOK).read_text()
    if client in ("retail", "ptr"):
        source += (ROOT / RETAIL_BOOK).read_text()
        return set(map(int, BOOK_SPELL.findall(source)))
    rows = (ROOT / f"data/blizzard/spellbook/{client}.tsv").read_text()
    professions = "".join(PROFESSIONS.findall(source))
    return set(map(int, re.findall(r"^S\t(\d+)\t", rows, re.M) + BOOK_SPELL.findall(professions)))


def flyout_spells(client):
    """The members of the flyouts of the spellbook."""
    path = ROOT / f"data/blizzard/spellbook/flyouts-{client}.tsv"
    rows = [row.split("\t") for row in own_lines(path)] if path.exists() else []
    return {int(spell) for row in rows for spell in row[4].split(",") if spell}


def glyph_spells(client):
    """The applied spells of the glyphs, and the spells that a glyph puts in the place of a spell of the book. Only
    Mists has such glyphs."""
    path = ROOT / f"data/blizzard/glyphs/{client}.tsv"
    if not path.exists():
        return set()
    applied = {int(row.split("\t")[4]) for row in own_lines(path)}
    return applied | {int(row.split("\t")[2]) for row in own_lines(path.with_name(f"{client}-overrides.tsv"))}


def own_lines(path):
    return [row for row in path.read_text().splitlines() if not row.startswith("#")]


def trainer_spells(client):
    """The spells of the class trainers. Only the clients with such trainers have a list."""
    path = ROOT / f"data/blizzard/class_trainers/{client}.tsv"
    if not path.exists():
        return set()
    return {int(row.split("\t")[1]) for row in path.read_text().splitlines() if not row.startswith("#")}


def linked_trainer_spells(tables):
    """The spells that come from a trainer spell or a talent, followed to the end: the trigger of an effect (34754,
    Clearcasting) and a spell that a text names (`$20185d` in Judgement of Light). Also the other spells of the
    class with the name of a trainer spell, which have no such link (47632, Death Coil)."""
    trained = trainer_spells(tables.client)
    if not trained:
        return set()
    texts = tables.by_id("Spell")
    names = {spell: row["Name_lang"] for spell, row in tables.by_id("SpellName").items()}
    links = collections.defaultdict(set)
    for row in tables.rows("SpellEffect"):
        links[int(row["SpellID"])].add(int(row["EffectTriggerSpell"] or 0))
    for spell, row in texts.items():
        for text in (row["Description_lang"], row["AuraDescription_lang"]):
            links[spell].update(map(int, NAMED_SPELL.findall(text or "")))
    of_name = collections.defaultdict(set)
    for row in class_ability_rows(tables):
        if int(row["ClassMask"]) > 0:
            of_name[row["ClassMask"], names.get(int(row["Spell"]))].add(int(row["Spell"]))
    helpers = set().union(*(spells for spells in of_name.values() if spells & trained))
    found, wanted = set(), trained | class_talents(tables) | helpers
    while wanted:
        found |= wanted
        wanted = set().union(*(links[spell] for spell in wanted)) & texts.keys() - found
    return found - class_talents(tables)


def pet_spells(tables):
    """The spells of the summoned pets, with all ranks: the skill lines `Pet - Imp`, `Pet - Wolf` and so on. These lines
    still name spells that the client no longer has, as 6307 (Blood Pact) on Retail; a pet cannot have them."""
    lines = {row["ID"] for row in tables.rows("SkillLine") if row["DisplayName_lang"].startswith("Pet - ")}
    listed = {int(row["Spell"]) for row in tables.rows("SkillLineAbility") if row["SkillLine"] in lines}
    return listed & tables.by_id("Spell").keys()


def talent_spells(tables):
    """The spells of the talents, as Agony, and the spells that these teach, as Devotion Aura. The Retail and PTR lists
    of the spellbook do not have them."""
    if tables.client not in TALENT_CLIENTS:
        return set()
    columns = ("SpellID", "OverridesSpellID", "VisibleSpellID")
    spells = {int(row[column]) for row in tables.rows("TraitDefinition") for column in columns} - {0}
    return spells | {
        int(row["LearnSpellID"]) for row in tables.rows("SpellLearnSpell") if int(row["SpellID"]) in spells
    }


def spells_of_trait_texts(tables):
    """The spells whose text is in the own text of a talent, as `$@spelldesc432496` in the one of Holy Armaments, and
    that the shared Retail extract does not have."""
    if tables.client not in TALENT_CLIENTS:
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
    known = tables.by_id("Spell")
    for spell, text in entries(SHARED, SHARED_ENTRY):
        if spell in known and spell not in generated:
            yield spell, text
