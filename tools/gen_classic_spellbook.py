#!/usr/bin/env python3
"""Generate data/blizzard/spellbook/<client>.tsv, the class spells and abilities of a Classic or
Forever client.

Usage: python3 tools/gen_classic_spellbook.py CACHE_DIR [CLIENT...]

CLIENT is wrath, era (Anniversary reads it too), mists or wowforever; the default is
all four.
An `L` row starts a spellbook tab: class ID (0 is General), name, icon (the name; the
file ID for Mists and Forever) and, for a tab of a Mists specialization, the specialization number
(1 is the first) and the ChrSpecialization ID. An `R` row of Mists is a new and an old
spell: with the new spell the old one leaves the book (SkillLineAbility.SupercedesSpell
and SpecializationSpells.OverridesSpellID). An `H` row of Mists is a listed spell that the
client does not put in the book, by its attributes; the player still has the spell.
Builds: Era 1.15.9.70003 and Mists 5.5.4.70268 are `CLIENT_BUILD` of the client in
`src/client_profile.rs`. Forever 1.60.1.70707 is its build in
`data/blizzard/blizzard-ui-builds`. The UI file list `data/blizzard/blizzard-ui-files/` names no build.
An `S` row is one spell of that tab: ID, level, race mask, class mask, 1 for a passive
spell. A mask of 0 means all. `gen_item_effect_texts.py` writes the descriptions.

Talents and spells that a talent gives are not listed. INFERRED: a spell that shares
its name and rank with another one is a triggered copy if its ID is higher. The names
in INTERNAL are triggered or unused spells that the tables do not mark. Abilities of a
line without a talent tab are in General.

Era and Wrath: `class_ability_rows.py` gives a class to the class spells without one. INFERRED: of
spells with one name and rank, the one with a cost is in the book.

Era: Season of Discovery content and pet abilities are not listed. INFERRED: of a craft
line (Poisons, Beast Training) only its own spell is listed, in General. INFERRED: a spell without rank whose
name has a ranked spell in the class is a triggered copy. A talent name is one of the
talents of the same class.
Forever: the talents are the spells of `TraitDefinition`, not of `Talent`. INFERRED:
Season of Discovery content is an ID from 100000 that the Era tables also have; a
trainer teaches the rows with AcquireMethod 0 and the player starts with those with 2;
the rows with 3 are triggered spells, except a spell that the Era tables give from a
trainer and that no other spell gives. The data has no second specialization of a class.
Mists: the class tab holds the spells of the class line that are learned automatically
(AcquireMethod 2); a specialization tab holds its SpecializationSpells. The class tab
also holds what each player of the class gets from a trainer or a quest: the teleports
and portals of his faction (the spells with a faction attribute) and TAUGHT_IDS. The
other rows with AcquireMethod 0 are not listed: spells of tomes (the Polymorph variants,
Ancient Dalaran) and internal effects.
"""

import argparse
import re
from pathlib import Path

from class_ability_rows import class_ability_rows
from classic_db2 import SEASONAL_LINES, SpellText, Tables, is_seasonal, race_mask

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "data/blizzard/spellbook"
CLASSES = {
    "wrath": (1, 2, 3, 4, 5, 6, 7, 8, 9, 11),
    "era": (1, 2, 3, 4, 5, 7, 8, 9, 11),
    "mists": (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11),
    "wowforever": (1, 2, 3, 4, 5, 7, 8, 9, 11),
}
# Clients whose `L` rows have the icon file ID.
ICON_ID_CLIENTS = ("mists", "wowforever")
MISTS_CLASS_LINES = {1: 840, 2: 800, 3: 795, 4: 921, 5: 804, 6: 796, 7: 924, 8: 904, 9: 849, 10: 829, 11: 798}
LEARNED_FROM_TRAINER, LEARNED_AUTOMATICALLY, TRIGGERED = "0", "2", "3"
DUMMY_AURA = "4"
INITIAL_SPECIALIZATION = 4
UNLISTED_MARKS = ("(DND)", "<DND>", "(Do not display)")
CLASS_LINE, RACIAL_LINE, COMBAT_LINE = "7", "9", "6"
AUTO_ATTACK, MOUNTS_LINE = 6603, 777
LINES_WITHOUT_TAB = ("Lockpicking", "Runeforging")
# Era lines that list what a craft window makes; the player casts only the spell
# with the name of the line. Lines of pet abilities are not the player's.
RECIPE_LINES = ("Poisons", "Beast Training")
PET_LINE_PREFIX = "Pet - "
PASSIVE, HIDDEN = 0x40, 0x80
# With HIDDEN, the bits that keep a spell out of the Mists book.
MISTS_BOOK_HIDE_BITS = {"Attributes_0": 0x20, "Attributes_4": 0x8000, "Attributes_7": 0x10000}
# Attributes_7: the races of the faction that can have the spell, as in ChrRaces.
FACTION_RACES = {
    0x100: sum(1 << (race - 1) for race in (2, 5, 6, 8, 9, 10, 26)),
    0x200: sum(1 << (race - 1) for race in (1, 3, 4, 7, 11, 22, 25)),
}
# Teleport and Portal: Dalaran (trainer of both factions), Death Gate (reward of the quest
# that ends the start zone of each death knight): warcraft.wiki.gg, Mage_abilities_(Classic)
# and Death_Gate.
TAUGHT_IDS = {53140, 53142, 50977}
GENERAL_ICON = "inv_misc_book_09"
# Debuff of Judgement of Justice (ability 53407), old Seal of Righteousness (ability 21084).
INTERNAL_IDS = {20184, 20154}
# Forever starts a paladin with 20154; in Mists it is Seal of Righteousness.
INTERNAL_IDS_OF_CLIENT = {"wowforever": {20184}, "mists": {20184}}
INTERNAL_SUFFIXES = (" (Passive)", " Effect")
INTERNAL = {
    "Atrocity", "Blood Corruption", "Chilled", "Create Soulwell", "Focused", "Holy Vengeance",
    "Judgement of Blood", "Judgement of Corruption", "Judgement of Righteousness",
    "Judgement of Vengeance", "Judgement of the Martyr", "Lightwell Renew", "Mangle (Bear)",
    "Mangle (Cat)", "Mass Resurrection", "Moonkin Aura", "Pounce Bleed", "Stance Mastery",
    "Trap Launcher: Explosive Trap",
    # A Druid gives it to another class for the time of its own buff.
    "Symbiosis",
}
# Names that are triggered spells on one client only; Vanilla trainers teach it.
INTERNAL_OF_CLIENT = {"wrath": {"Greater Blessing of Sanctuary"}}


def class_mask(ability):
    """Classes of a SkillLineAbility row; 0 is all, as in `race_mask`."""
    return max(int(ability["ClassMask"]), 0)


class Catalog:
    def __init__(self, client, cache):
        self.client = client
        self.tables = Tables(client, cache)
        self.lines = self.tables.by_id("SkillLine")
        self.names = {key: row["Name_lang"] for key, row in self.tables.by_id("SpellName").items()}
        self.text = SpellText(self.tables)
        self.levels = {
            int(row["SpellID"]): int(row["SpellLevel"])
            for row in self.tables.rows("SpellLevels")
            if row["DifficultyID"] == "0"
        }
        self.talent_names = {self.names.get(spell) for spell in self.talent_spells()} - {None}
        self.internal = INTERNAL | INTERNAL_OF_CLIENT.get(client, set())
        self.internal_ids = INTERNAL_IDS_OF_CLIENT.get(client, INTERNAL_IDS)
        self.era_spells, self.era_trained, self.granted = set(), set(), set()
        if client == "wowforever":
            era = Tables("era", cache).rows("SkillLineAbility")
            self.era_spells = {int(row["Spell"]) for row in era}
            self.era_trained = {int(row["Spell"]) for row in era if row["AcquireMethod"] == LEARNED_FROM_TRAINER}
            self.granted = granted_spells(self.tables.rows("SpellEffect"))
        self.costly = set()
        if client in ("era", "wrath", "wowforever"):
            self.costly = {int(row["SpellID"]) for row in self.tables.rows("SpellPower")}
        has_trainers = client in ("era", "wrath")
        self.abilities = class_ability_rows(self.tables) if has_trainers else self.tables.rows("SkillLineAbility")
        self.mounts = {int(row["Spell"]) for row in self.abilities if int(row["SkillLine"]) == MOUNTS_LINE}
        self.icons = read_icons()

    def talent_spells(self):
        if self.client == "wowforever":
            definitions = self.tables.rows("TraitDefinition")
            return {int(row["SpellID"]) for row in definitions} - {0}
        talents = self.tables.rows("Talent")
        if self.client == "mists":
            return {int(talent["SpellID"]) for talent in talents}
        return {int(talent[f"SpellRank_{i}"]) for talent in talents for i in range(9)}

    def talent_names_of(self, class_id):
        """The names that a talent gives. Vanilla shares names between classes, and Forever too:
        Enrage is a warrior talent and a druid spell."""
        if self.client not in ("era", "wowforever"):
            return self.talent_names
        own, other = self.tab_talent_names(class_id)
        return own if self.client == "era" else self.talent_names - (other - own)

    def tab_talent_names(self, class_id):
        """The names in the `TalentTab` rows of the class, and those in the other rows."""
        class_of_tab = {row["ID"]: int(row["ClassMask"]) for row in self.tables.rows("TalentTab")}
        own, other = set(), set()
        for talent in self.tables.rows("Talent"):
            is_own = class_of_tab.get(talent["TabID"]) == 1 << (class_id - 1)
            names = own if is_own else other
            names.update(self.names.get(int(talent[f"SpellRank_{i}"])) for i in range(9))
        return own - {None}, other - {None}

    def attributes(self, spell):
        return int(self.text.misc[spell]["Attributes_0"])

    def is_listed(self, spell):
        name = self.names.get(spell, "")
        return (
            spell in self.text.misc
            and spell in self.text.spells
            and not self.attributes(spell) & HIDDEN
            and spell not in self.mounts | self.internal_ids
            and name not in self.internal
            and not name.endswith(INTERNAL_SUFFIXES)
            and not any(mark in name for mark in UNLISTED_MARKS)
        )

    def icon(self, file_id):
        """The icon field of an `L` row."""
        if self.client in ICON_ID_CLIENTS:
            return str(file_id)
        return self.icons.get(int(file_id), "INV_Misc_QuestionMark")

    def general_icon(self):
        if self.client not in ICON_ID_CLIENTS:
            return GENERAL_ICON
        return str(next(key for key, name in self.icons.items() if name.lower() == GENERAL_ICON))

    def spell_row(self, ability):
        spell = int(ability["Spell"])
        fields = [
            "S",
            spell,
            self.levels.get(spell, 1),
            race_mask(ability),
            class_mask(ability),
            int(bool(self.attributes(spell) & PASSIVE)),
        ]
        return "\t".join(map(str, fields))

    def tab(self, class_id, name, icon, abilities, specialization=None):
        chosen = {}
        def cast_first(row):
            spell = int(row["Spell"])
            return (spell not in self.costly, spell)

        for ability in sorted(abilities, key=cast_first):
            spell = int(ability["Spell"])
            if self.is_listed(spell):
                rank = self.text.spells[spell]["NameSubtext_lang"]
                key = (self.names[spell], rank, race_mask(ability), class_mask(ability))
                chosen.setdefault(key, ability)
        if not chosen:
            return []
        rows = [self.spell_row(ability) for ability in chosen.values()]
        tab = ["L", str(class_id), name, icon]
        if specialization:
            tab += [str(value) for value in specialization]
        return ["\t".join(tab)] + rows


def granted_spells(effects):
    """Spells that an effect of another spell gives: a triggered spell, or the value of
    a dummy aura, as a Seal names its Judgement."""
    granted = set()
    for effect in effects:
        value = effect["EffectBasePointsF"] if effect["EffectAura"] == DUMMY_AURA else 0
        for spell in (int(effect["EffectTriggerSpell"] or 0), int(float(value or 0))):
            if spell != int(effect["SpellID"]):
                granted.add(spell)
    return granted


def read_icons():
    """File ID to icon name, from the repository listfile."""
    icons = {}
    for line in (ROOT / "data/third-party/wow-listfile/wow-ui-sim-listfile.csv").read_text().splitlines():
        file_id, _, path = line.partition(";")
        if path.startswith("interface/icons/") and file_id.isdigit():
            icons[int(file_id)] = Path(path).stem
    return icons


def general_abilities(catalog):
    def is_general(row):
        line = catalog.lines.get(int(row["SkillLine"]), {})
        category, spell = line.get("CategoryID"), int(row["Spell"])
        racial = category == RACIAL_LINE and "Racial" in line["DisplayName_lang"] and race_mask(row)
        combat = category == COMBAT_LINE and catalog.names.get(spell) in ("Dodge", "Block", "Parry")
        name = line.get("DisplayName_lang", "")
        craft = catalog.client == "era" and name in RECIPE_LINES and catalog.names.get(spell) == name
        no_tab = category == CLASS_LINE and (name in LINES_WITHOUT_TAB or craft)
        return spell == AUTO_ATTACK or racial or combat or no_tab

    return [row for row in catalog.abilities if is_general(row)]


def is_era_book_line(spell, line_name):
    if line_name in RECIPE_LINES or line_name.startswith(PET_LINE_PREFIX):
        return False
    return not is_seasonal(spell, line_name)


def is_book_ability(catalog, row, line_name):
    """Whether the client's trainer or class gives the row, apart from talents."""
    spell = int(row["Spell"])
    if catalog.client == "era":
        return is_era_book_line(spell, line_name)
    if catalog.client != "wowforever":
        return True
    if line_name in RECIPE_LINES or line_name.startswith(PET_LINE_PREFIX):
        return False
    season_of_discovery = spell in catalog.era_spells and is_seasonal(spell, line_name)
    method = row["AcquireMethod"]
    taught = method in (LEARNED_FROM_TRAINER, LEARNED_AUTOMATICALLY) or (
        method == TRIGGERED and spell in catalog.era_trained - catalog.granted
    )
    return taught and not season_of_discovery and line_name not in SEASONAL_LINES


def class_abilities(catalog, class_id):
    """Vanilla, Wrath and Forever class abilities by skill line.

    A name in two lines stays where it is learned first."""
    found = {}
    talent_names = catalog.talent_names_of(class_id)
    for row in catalog.abilities:
        line, spell = int(row["SkillLine"]), int(row["Spell"])
        info = catalog.lines.get(line, {"CategoryID": "", "DisplayName_lang": ""})
        is_class_line = info["CategoryID"] == CLASS_LINE and info["DisplayName_lang"] not in LINES_WITHOUT_TAB
        if not is_book_ability(catalog, row, info["DisplayName_lang"]):
            continue
        if int(row["ClassMask"]) == 1 << (class_id - 1) and is_class_line and spell in catalog.levels:
            if catalog.names.get(spell) not in talent_names:
                found.setdefault(catalog.names.get(spell), []).append((catalog.levels[spell], line, row))
    lines = {}
    for rows in found.values():
        if catalog.client in ("era", "wowforever"):
            rows = without_unranked_copies(catalog, rows)
        home = min(rows, key=lambda entry: entry[:2])[1]
        lines.setdefault(home, []).extend(row for _, line, row in rows if line == home)
    return lines


def without_unranked_copies(catalog, entries):
    """The `(level, line, row)` entries of one name, ranked ones only if there are any."""
    def is_ranked(entry):
        return bool(catalog.text.spells.get(int(entry[2]["Spell"]), {}).get("NameSubtext_lang"))

    return [entry for entry in entries if is_ranked(entry)] or entries


def skill_line_tabs(catalog, class_id):
    """One tab per class skill line, as `(name, icon file ID, abilities, specialization)`."""
    lines = class_abilities(catalog, class_id)
    for line in sorted(lines, key=lambda key: catalog.lines[key]["DisplayName_lang"]):
        info = catalog.lines[line]
        yield info["DisplayName_lang"], info["SpellIconFileID"], lines[line], None


def is_trained_rank(row, automatic):
    """A trainer teaches it, and it replaces an automatic spell: Swift Flight Form."""
    return row["AcquireMethod"] == LEARNED_FROM_TRAINER and row["SupercedesSpell"] in automatic


def faction_races(catalog, row):
    """The races of the only faction that can have the spell; 0 for both factions."""
    attributes = int(catalog.text.misc.get(int(row["Spell"]), {}).get("Attributes_7", 0))
    return sum(races for bit, races in FACTION_RACES.items() if attributes & bit)


def mists_line_abilities(catalog, class_id):
    line, mask = MISTS_CLASS_LINES[class_id], 1 << (class_id - 1)
    talents = catalog.talent_spells()
    rows = [row for row in catalog.abilities if int(row["SkillLine"]) == line]
    automatic = {row["Spell"] for row in rows if row["AcquireMethod"] == LEARNED_AUTOMATICALLY}

    def is_learned(row):
        return (
            row["AcquireMethod"] == LEARNED_AUTOMATICALLY
            or is_trained_rank(row, automatic)
            or int(row["Spell"]) in TAUGHT_IDS
            or faction_races(catalog, row)
        )

    return [
        row | {"RaceMask_0": faction_races(catalog, row) or row["RaceMask_0"]}
        for row in rows
        if is_learned(row)
        and int(row["ClassMask"]) in (0, mask)
        and int(row["Spell"]) in catalog.levels
        and int(row["Spell"]) not in talents
    ]


def specialization_abilities(catalog, class_id, specialization_id):
    """SpecializationSpells rows in the form of SkillLineAbility rows."""
    mask = str(1 << (class_id - 1))
    return [
        {"Spell": row["SpellID"], "ClassMask": mask, "RaceMask_0": "0"}
        for row in catalog.tables.rows("SpecializationSpells")
        if row["SpecID"] == specialization_id
    ]


def mists_tabs(catalog, class_id):
    """The class tab, then one tab per specialization."""
    line = catalog.lines[MISTS_CLASS_LINES[class_id]]
    abilities = mists_line_abilities(catalog, class_id)
    yield line["DisplayName_lang"], line["SpellIconFileID"], abilities, None
    specializations = sorted(
        (int(row["OrderIndex"]), row["ID"], row["Name_lang"], row["SpellIconFileID"])
        for row in catalog.tables.rows("ChrSpecialization")
        if row["ClassID"] == str(class_id) and int(row["OrderIndex"]) < INITIAL_SPECIALIZATION
    )
    for order, identifier, name, icon in specializations:
        yield name, icon, specialization_abilities(catalog, class_id, identifier), (order + 1, identifier)


def successor_rows(catalog, rows):
    """The `U` rows: the next rank and the rank before it, both in the same book."""
    listed = {int(row.split("\t")[1]) for row in rows if row.startswith("S\t")}
    pairs = {(int(row["Spell"]), int(row["SupercedesSpell"])) for row in catalog.abilities}
    return [f"U\t{new}\t{old}" for new, old in sorted(pairs) if new in listed and old in listed]


def replacement_rows(catalog, rows):
    """The `R` rows of the listed spells."""
    listed = {int(row.split("\t")[1]) for row in rows if row.startswith("S\t")}
    superceded = {(int(row["Spell"]), int(row["SupercedesSpell"])) for row in catalog.abilities}
    overridden = {
        (int(row["SpellID"]), int(row["OverridesSpellID"]))
        for row in catalog.tables.rows("SpecializationSpells")
    }
    pairs = sorted(superceded | overridden)
    return [f"R\t{new}\t{old}" for new, old in pairs if new in listed and old in listed]


def hidden_rows(catalog, rows):
    """The `H` rows of the listed spells and the talents."""
    listed = {int(row.split("\t")[1]) for row in rows if row.startswith("S\t")}
    listed |= {int(row["SpellID"]) for row in catalog.tables.rows("Talent")}

    def is_hidden(spell):
        misc = catalog.text.misc[spell]
        return any(int(misc[column]) & bits for column, bits in MISTS_BOOK_HIDE_BITS.items())

    return [f"H\t{spell}" for spell in sorted(listed) if is_hidden(spell)]


def generate(client, cache):
    catalog = Catalog(client, cache)
    rows = catalog.tab(0, "General", catalog.general_icon(), general_abilities(catalog))
    tabs_of = mists_tabs if client == "mists" else skill_line_tabs
    counts = {}
    for class_id in CLASSES[client]:
        start = len(rows)
        for name, icon, abilities, specialization in tabs_of(catalog, class_id):
            rows += catalog.tab(class_id, name, catalog.icon(icon), abilities, specialization)
        counts[class_id] = sum(row.startswith("S\t") for row in rows[start:])
    if client == "mists":
        rows += replacement_rows(catalog, rows) + hidden_rows(catalog, rows)
    if client == "wowforever":
        rows += successor_rows(catalog, rows)
    title = f"{client.capitalize()} spellbook, generated by tools/gen_classic_spellbook.py"
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / f"{client}.tsv").write_text("\n".join(catalog.tables.header(title) + rows) + "\n")
    print(client, "rows", len(rows))
    print(client, "spells per class", counts)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("cache", help="folder of the DB2 tables")
    parser.add_argument("clients", nargs="*", metavar="client", help=", ".join(CLASSES))
    arguments = parser.parse_args()
    unknown = set(arguments.clients) - set(CLASSES)
    if unknown:
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    for client in arguments.clients or CLASSES:
        generate(client, arguments.cache)


if __name__ == "__main__":
    main()
