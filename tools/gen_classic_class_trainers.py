#!/usr/bin/env python3
"""Generate data/class_trainers/<client>.tsv from the client's DB2 tables.

Usage: python3 tools/gen_classic_class_trainers.py CACHE_DIR

One row is one spell that a class trainer teaches: class ID, spell ID, required
level, required spell (0 for none), `talent` when that spell is a talent, race
mask, skill line name, and the description of a spell that has no spell text in the
simulator (a value that it cannot show is `?`). Run it after gen_item_effect_texts.py.
Prices are not in the client tables. The name, icon and rank are in the spell table of
the client, and the other descriptions in its spell texts.
"""

import json
import re
from collections import Counter
from pathlib import Path

from classic_db2 import (
    TREE_CLIENTS, SpellText, Tables,
    cache_argument, is_seasonal, race_mask,
)

OUTPUT = Path(__file__).resolve().parents[1] / "data/class_trainers"
TEXT_PROVENANCE = OUTPUT.parent / "item_effect_texts/provenance.json"
CLIENT_PROFILE = Path(__file__).resolve().parents[1] / "src/client_profile.rs"
CLASS_CATEGORY = "7"


def level_cap(client):
    """The client's arm of `DEFAULT_MAX_PLAYER_LEVEL`, the one level-cap source."""
    source = CLIENT_PROFILE.read_text()
    arms = re.search(r"DEFAULT_MAX_PLAYER_LEVEL: i32 = match ACTIVE \{(.*?)\};", source, re.S).group(1)
    arm = next(line for line in arms.splitlines() if f"ClientProfile::{client.capitalize()}" in line)
    return int(re.search(r"=> (\d+),", arm).group(1))


def without_values(text):
    text = re.sub(r"\$\{[^}]*\}(?:\.\d)?", "?", text)
    return re.sub(r"\$<\w+>|\$\??\w+", "?", text)


def spells_without_text(client):
    return set(map(int, json.loads(TEXT_PROVENANCE.read_text())[client]["book spells left out"]))


def talent_spells(tables):
    return {int(t[f"SpellRank_{i}"]) for t in tables.rows("Talent") for i in range(9)} - {0}


def class_abilities(tables):
    """(class ID, spell ID) to (SkillLineAbility row, skill line name)."""
    lines = tables.by_id("SkillLine")
    abilities = {}
    for row in tables.rows("SkillLineAbility"):
        line = lines.get(int(row["SkillLine"]), {})
        name = line.get("DisplayName_lang")
        spell = int(row["Spell"])
        if line.get("CategoryID") != CLASS_CATEGORY or is_seasonal(spell, name):
            continue
        mask = int(row["ClassMask"])
        for class_id in range(1, 12):
            if mask & (1 << (class_id - 1)):
                abilities[class_id, spell] = (row, name)
    return abilities


def class_of_lines(tables):
    """Skill line ID to the one class that most of its rows name; a line of several classes is left out."""
    masks = {}
    for row in tables.rows("SkillLineAbility"):
        mask = int(row["ClassMask"])
        if mask > 0:
            masks.setdefault(int(row["SkillLine"]), Counter())[mask] += 1
    usual = {line: counter.most_common(1)[0][0] for line, counter in masks.items()}
    return {line: mask.bit_length() for line, mask in usual.items() if mask.bit_count() == 1}


def rank_of(subtext):
    match = re.fullmatch(r"Rank (\d+)", subtext)
    return int(match.group(1)) if match else 0


class Catalog:
    def __init__(self, tables):
        self.tables = tables
        self.level_cap = level_cap(tables.client)
        self.text = SpellText(tables)
        self.names = tables.by_id("SpellName")
        self.levels = {int(r["SpellID"]): r for r in tables.rows("SpellLevels") if r["DifficultyID"] == "0"}
        self.misc = self.text.misc
        self.without_text = spells_without_text(tables.client)
        self.talents = talent_spells(tables)
        self.abilities = class_abilities(tables)
        self.costly = {int(r["SpellID"]) for r in tables.rows("SpellPower")}
        self.abilities = self.ranks_without_class() | self.abilities
        self.cast = {}
        for key in sorted(self.abilities):
            self.cast.setdefault(self.identity(*key), []).append(key[1])
        self.cast = {
            key: min(spells, key=lambda spell: self.helper_order(key[0], spell))
            for key, spells in self.cast.items()
        }
        self.main = {(class_id, self.name(spell), self.is_ranked(spell)) for class_id, spell in self.abilities
                     if spell in self.costly or spell in self.talents}
        self.ranks = {}
        for (class_id, _, name, subtext), spell in self.cast.items():
            self.ranks.setdefault((class_id, name, rank_of(subtext)), spell)

    def identity(self, class_id, spell):
        race = race_mask(self.abilities[class_id, spell][0])
        return (class_id, race, self.name(spell), self.subtext(spell))

    def helper_order(self, class_id, spell):
        """Spells that share name and rank: the cast one has a cost, its helpers do not.
        Then the one a trainer can teach wins: helpers can have level 1 or no text."""
        return (spell not in self.costly, spell not in self.talents,
                not self.trainable(class_id, spell), spell)

    def name(self, spell):
        return self.names.get(spell, {}).get("Name_lang", "")

    def subtext(self, spell):
        return self.text.spells.get(spell, {}).get("NameSubtext_lang", "")

    def ranks_without_class(self):
        """Higher ranks that SkillLineAbility gives to no class (ClassMask 0), with the class of
        their skill line: 48467 `Hurricane` Rank 5, which triggers the free helper 48466. Also the
        talents without a class: their higher ranks require them."""
        lines = self.tables.by_id("SkillLine")
        classes = class_of_lines(self.tables)
        known = {(class_id, self.name(spell)) for class_id, spell in self.abilities}
        talents = {self.name(spell) for spell in self.talents if spell in self.names}
        ranks = {}
        for row in self.tables.rows("SkillLineAbility"):
            spell, line = int(row["Spell"]), lines.get(int(row["SkillLine"]), {})
            class_id, line_name = classes.get(int(row["SkillLine"])), line.get("DisplayName_lang")
            if (
                int(row["ClassMask"]) == 0
                and class_id
                and line.get("CategoryID") == CLASS_CATEGORY
                and not line_name.startswith("Pet")
                and not is_seasonal(spell, line_name)
                and spell in self.costly
                and (spell in self.talents or rank_of(self.subtext(spell)) > 1)
                and ((class_id, self.name(spell)) in known or self.name(spell) in talents)
            ):
                ranks[class_id, spell] = (row, line_name)
        return ranks

    def is_ranked(self, spell):
        return rank_of(self.subtext(spell)) > 0

    def is_helper_by_rank(self, class_id, spell):
        """A spell without a cost beside a cast spell or a talent with its name, when only one of
        the two has a rank: 19993 `Flash of Light` beside 19750 `Flash of Light` Rank 1."""
        return (spell not in self.costly
                and (class_id, self.name(spell), not self.is_ranked(spell)) in self.main)

    def level(self, spell):
        row = self.levels.get(spell, {})
        return int(row.get("SpellLevel") or 0) or int(row.get("BaseLevel") or 0)

    def previous(self, class_id, spell, row):
        rank = rank_of(self.subtext(spell))
        by_name = self.ranks.get((class_id, self.name(spell), rank - 1), 0) if rank > 1 else 0
        return int(row["SupercedesSpell"]) or by_name

    def trainable(self, class_id, spell):
        """The conditions of a trainer row that do not depend on the other spells."""
        return bool(
            self.abilities[class_id, spell][0]["AcquireMethod"] == "0"
            and 1 < self.level(spell) <= self.level_cap
            and self.name(spell)
            and self.text.description(spell)
            and spell in self.misc
        )

    def teaches(self, class_id, spell):
        return (
            spell == self.cast[self.identity(class_id, spell)]
            and spell not in self.talents
            and not self.is_helper_by_rank(class_id, spell)
            and self.trainable(class_id, spell)
        )

    def row(self, class_id, spell):
        ability, line = self.abilities[class_id, spell]
        previous = self.previous(class_id, spell, ability)
        talent = previous in self.talents
        if not talent and self.level(previous) <= 1:
            previous = 0  # a starting spell
        fields = [class_id, spell, self.level(spell), previous, "talent" if talent else "",
                  race_mask(ability), line]
        if spell in self.without_text:
            fields.append(without_values(self.text.description(spell)))
        return "\t".join(map(str, fields))


def generate(client, cache):
    tables = Tables(client, cache)
    catalog = Catalog(tables)
    rows = [catalog.row(*key) for key in sorted(catalog.abilities) if catalog.teaches(*key)]
    header = tables.header(f"Class trainer spells of the {client} client")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / f"{client}.tsv").write_text("\n".join(header + rows) + "\n")
    print(client, len(rows), "rows")


if __name__ == "__main__":
    cache = cache_argument(__doc__)
    for client in TREE_CLIENTS:
        generate(client, cache)
