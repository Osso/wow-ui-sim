#!/usr/bin/env python3
"""Generate data/spellbook/wrath.tsv, the class spells and abilities of the Wrath client.

Usage: python3 tools/gen_wrath_spellbook.py CACHE_DIR

An `L` row starts a spellbook tab: class ID (0 is General), name, icon.
An `S` row is one spell of that tab: ID, name, rank, icon file ID, level, race mask,
class mask, 1 for a passive spell, school mask, first target type, description.
A mask of 0 means all. A description with a value that we cannot compute is empty.

Talents and spells that a talent gives are not listed. INFERRED: a spell that shares
its name and rank with another one is a triggered copy if its ID is higher. The names
in INTERNAL are triggered or unused spells that the tables do not mark. Abilities of a
line without a talent tab are in General. Descriptions use zero attack and spell power.
"""

import re
import sys
from pathlib import Path

from classic_db2 import SpellText, Tables

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "data/spellbook/wrath.tsv"
CLASS_LINE, RACIAL_LINE, COMBAT_LINE = "7", "9", "6"
AUTO_ATTACK, MOUNTS_LINE = 6603, 777
LINES_WITHOUT_TAB = ("Lockpicking", "Runeforging")
PASSIVE, HIDDEN = 0x40, 0x80
GENERAL_ICON = "inv_misc_book_09"
POWER = re.compile(r"\$(?:AP|RAP|SPS|SPH|SPFR|SPFI|SPA|SPN|SP|MWB|mwb|MWS|mws|RWB|rwb|hnd)\b", re.I)
# Debuff of Judgement of Justice (ability 53407), old Seal of Righteousness (ability 21084).
INTERNAL_IDS = {20184, 20154}
INTERNAL_SUFFIXES = (" (Passive)", " Effect")
INTERNAL = {
    "Atrocity", "Blood Corruption", "Chilled", "Create Soulwell", "Focused", "Holy Vengeance",
    "Judgement of Blood", "Judgement of Corruption", "Judgement of Righteousness",
    "Judgement of Vengeance", "Judgement of the Martyr", "Lightwell Renew", "Mangle (Bear)",
    "Mangle (Cat)", "Mass Resurrection", "Moonkin Aura", "Pounce Bleed", "Stance Mastery",
    "Trap Launcher: Explosive Trap", "Greater Blessing of Sanctuary",
}


class Catalog:
    def __init__(self, cache):
        self.tables = Tables("wrath", cache)
        self.lines = self.tables.by_id("SkillLine")
        self.names = {key: row["Name_lang"] for key, row in self.tables.by_id("SpellName").items()}
        self.text = SpellText(self.tables)
        self.levels = {
            int(row["SpellID"]): int(row["SpellLevel"])
            for row in self.tables.rows("SpellLevels")
            if row["DifficultyID"] == "0"
        }
        talents = self.tables.rows("Talent")
        ranks = {int(talent[f"SpellRank_{i}"]) for talent in talents for i in range(9)}
        self.talent_names = {self.names.get(rank) for rank in ranks}
        self.abilities = self.tables.rows("SkillLineAbility")
        self.mounts = {int(row["Spell"]) for row in self.abilities if int(row["SkillLine"]) == MOUNTS_LINE}
        self.icons = read_icons()

    def attributes(self, spell):
        return int(self.text.misc[spell]["Attributes_0"])

    def is_listed(self, spell):
        name = self.names.get(spell, "")
        return (
            spell in self.text.misc
            and spell in self.text.spells
            and not self.attributes(spell) & HIDDEN
            and spell not in self.mounts | INTERNAL_IDS
            and name not in INTERNAL
            and not name.endswith(INTERNAL_SUFFIXES)
        )

    def icon(self, file_id):
        return self.icons.get(int(file_id), "INV_Misc_QuestionMark")

    def description(self, spell):
        raw = POWER.sub("0", self.text.spells[spell]["Description_lang"])
        text = self.text.resolve(spell, raw.replace("$<mult>", "1")).strip()
        if "$" in text:
            return ""
        text = text.replace("Lasts 0 sec.", "Lasts until cancelled.")
        return text.replace("\r", "").replace("\t", " ").replace("\n", "\\n")

    def spell_row(self, ability):
        spell = int(ability["Spell"])
        fields = [
            "S",
            spell,
            self.names[spell],
            self.text.spells[spell]["NameSubtext_lang"],
            self.text.misc[spell]["SpellIconFileDataID"],
            self.levels.get(spell, 1),
            int(ability["RaceMask"]),
            int(ability["ClassMask"]),
            int(bool(self.attributes(spell) & PASSIVE)),
            self.text.misc[spell]["SchoolMask"],
            self.text.effects.get((spell, 0), {}).get("ImplicitTarget_0", 0),
            self.description(spell),
        ]
        return "\t".join(map(str, fields))

    def tab(self, class_id, name, icon, abilities):
        chosen = {}
        for ability in sorted(abilities, key=lambda row: int(row["Spell"])):
            spell = int(ability["Spell"])
            if self.is_listed(spell):
                rank = self.text.spells[spell]["NameSubtext_lang"]
                key = (self.names[spell], rank, ability["RaceMask"], ability["ClassMask"])
                chosen.setdefault(key, ability)
        if not chosen:
            return []
        rows = [self.spell_row(ability) for ability in chosen.values()]
        return ["\t".join(["L", str(class_id), name, icon])] + rows


def read_icons():
    """File ID to icon name, from the repository listfile."""
    icons = {}
    for line in (ROOT / "data/wow-ui-sim-listfile.csv").read_text().splitlines():
        file_id, _, path = line.partition(";")
        if path.startswith("interface/icons/") and file_id.isdigit():
            icons[int(file_id)] = Path(path).stem
    return icons


def general_abilities(catalog):
    def is_general(row):
        line = catalog.lines.get(int(row["SkillLine"]), {})
        category, spell = line.get("CategoryID"), int(row["Spell"])
        racial = category == RACIAL_LINE and "Racial" in line["DisplayName_lang"] and int(row["RaceMask"])
        combat = category == COMBAT_LINE and catalog.names.get(spell) in ("Dodge", "Block", "Parry")
        no_tab = category == CLASS_LINE and line["DisplayName_lang"] in LINES_WITHOUT_TAB
        return spell == AUTO_ATTACK or racial or combat or no_tab

    return [row for row in catalog.abilities if is_general(row)]


def class_abilities(catalog, class_id):
    """Class abilities by skill line. A name in two lines stays where it is learned first."""
    found = {}
    for row in catalog.abilities:
        line, spell = int(row["SkillLine"]), int(row["Spell"])
        info = catalog.lines.get(line, {"CategoryID": "", "DisplayName_lang": ""})
        is_class_line = info["CategoryID"] == CLASS_LINE and info["DisplayName_lang"] not in LINES_WITHOUT_TAB
        if int(row["ClassMask"]) == 1 << (class_id - 1) and is_class_line and spell in catalog.levels:
            if catalog.names.get(spell) not in catalog.talent_names:
                found.setdefault(catalog.names.get(spell), []).append((catalog.levels[spell], line, row))
    lines = {}
    for rows in found.values():
        home = min(rows, key=lambda entry: entry[:2])[1]
        lines.setdefault(home, []).extend(row for _, line, row in rows if line == home)
    return lines


def main():
    catalog = Catalog(sys.argv[1])
    rows = catalog.tab(0, "General", GENERAL_ICON, general_abilities(catalog))
    for class_id in (1, 2, 3, 4, 5, 6, 7, 8, 9, 11):
        lines = class_abilities(catalog, class_id)
        for line in sorted(lines, key=lambda key: catalog.lines[key]["DisplayName_lang"]):
            info = catalog.lines[line]
            icon = catalog.icon(info["SpellIconFileID"])
            rows += catalog.tab(class_id, info["DisplayName_lang"], icon, lines[line])
    header = catalog.tables.header("Wrath spellbook, generated by tools/gen_wrath_spellbook.py")
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text("\n".join(header + rows) + "\n")
    print("rows", len(rows), "without description", sum(row.endswith("\t") for row in rows))


if __name__ == "__main__":
    main()
