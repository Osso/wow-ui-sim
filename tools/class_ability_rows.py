"""The SkillLineAbility rows of a Vanilla or Wrath client, with the class of class spells that have none.

The tables give some class spells to no class (ClassMask 0): 48467 `Hurricane` Rank 5 on Wrath, while the free
spell 48466 that it triggers has the class. Unused spells (24530 `Felfire`) and spells of tomes have no class either.
INFERRED: such a spell belongs to the class of its skill line when one of these is true:
- the Mists client gives the same spell ID to that class;
- it is a higher rank with a cost, and the class has a spell, or there is a talent, with its name;
- it is a higher rank without a cost of such a Mists spell, and no rank without a class has a cost (Water Shield);
- it is a talent, which the higher ranks require;
- it is in TRAINED, the spells that Mists no longer has.
"""

import re
from collections import Counter
from pathlib import Path

from classic_db2 import is_seasonal

MISTS_BOOK = Path(__file__).resolve().parents[1] / "data/blizzard/spellbook/mists.tsv"
CLASS_CATEGORY = "7"
# Shaman trainers teach them: Cure Toxins, Call of the Elements, Ancestors and Spirits, Tranquil Air Totem.
# Names checked with warcraft.wiki.gg, Shaman_abilities_(Classic), and for the last one wowhead.com/classic/spell=25908.
TRAINED = {526, 66842, 66843, 66844, 25908}


def rank_of(subtext):
    match = re.fullmatch(r"Rank (\d+)", subtext)
    return int(match.group(1)) if match else 0


def talent_spells(tables):
    talents = tables.rows("Talent")
    return {int(row[f"SpellRank_{i}"]) for row in talents for i in range(9)} - {0}


def class_of_lines(rows):
    """Skill line ID to the one class that most of its rows name; a line of several classes is left out."""
    masks = {}
    for row in rows:
        if int(row["ClassMask"]) > 0:
            masks.setdefault(row["SkillLine"], Counter())[int(row["ClassMask"])] += 1
    usual = {line: counter.most_common(1)[0][0] for line, counter in masks.items()}
    return {line: mask.bit_length() for line, mask in usual.items() if mask.bit_count() == 1}


def mists_class_spells():
    """(class ID, spell ID) of the class tabs in the Mists spellbook."""
    spells, class_id = set(), 0
    for row in MISTS_BOOK.read_text().splitlines():
        kind, *fields = row.split("\t")
        if kind == "L":
            class_id = int(fields[0])
        elif kind == "S" and class_id:
            spells.add((class_id, int(fields[0])))
    return spells


class Classless:
    """The class spells without a class."""

    def __init__(self, tables):
        self.names = {int(key): row["Name_lang"] for key, row in tables.by_id("SpellName").items()}
        self.subtexts = {int(key): row["NameSubtext_lang"] or "" for key, row in tables.by_id("Spell").items()}
        self.costly = {int(row["SpellID"]) for row in tables.rows("SpellPower")}
        self.talents = talent_spells(tables)
        self.lines = tables.by_id("SkillLine")
        rows = tables.rows("SkillLineAbility")
        self.classes = class_of_lines(rows)
        candidates = [(self.classes[row["SkillLine"]], int(row["Spell"])) for row in rows if self.is_candidate(row)]
        confirmed = mists_class_spells() | {key for key in candidates if key[1] in TRAINED}
        own = {
            (class_id, self.names.get(int(row["Spell"])))
            for row in rows if self.is_class_line(row)
            for class_id in range(1, 12) if int(row["ClassMask"]) & 1 << (class_id - 1)
        }
        added = {(key[0], self.names[key[1]]) for key in candidates if key in confirmed}
        costly_names = {(key[0], self.names[key[1]]) for key in candidates if key[1] in self.costly}
        talent_names = {self.names.get(spell) for spell in self.talents}

        def belongs(class_id, spell):
            if (class_id, spell) in confirmed or spell in self.talents:
                return True
            if rank_of(self.subtexts[spell]) < 2:
                return False
            name = (class_id, self.names[spell])
            if spell in self.costly:
                return name in own | added or name[1] in talent_names
            return name in added - costly_names

        self.spells = {key for key in candidates if belongs(*key)}

    def is_class_line(self, row):
        line = self.lines.get(int(row["SkillLine"]), {})
        return line.get("CategoryID") == CLASS_CATEGORY and not line["DisplayName_lang"].startswith("Pet")

    def is_candidate(self, row):
        spell = int(row["Spell"])
        return (
            int(row["ClassMask"]) == 0
            and row["SkillLine"] in self.classes
            and self.is_class_line(row)
            and not is_seasonal(spell, self.lines[int(row["SkillLine"])]["DisplayName_lang"])
            and spell in self.names
            and spell in self.subtexts
        )

    def with_class(self, row):
        class_id = self.classes.get(row["SkillLine"])
        if self.is_candidate(row) and (class_id, int(row["Spell"])) in self.spells:
            return row | {"ClassMask": str(1 << (class_id - 1))}
        return row


def class_ability_rows(tables):
    classless = Classless(tables)
    return [classless.with_class(row) for row in tables.rows("SkillLineAbility")]
