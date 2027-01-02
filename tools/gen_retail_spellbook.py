#!/usr/bin/env python3
"""Generate an inferred class spellbook from pinned Retail 70783 DB2 rows."""
import argparse
import csv
import json
from pathlib import Path


def rows(path):
    with path.open(newline='', encoding='utf-8-sig') as source:
        return list(csv.DictReader(source))


# Historical public spell attribute definitions use bit 6 for Passive and
# bit 7 for DoNotDisplay. Their application to Retail 70783 is INFERRED.
PASSIVE = 0x40
DO_NOT_DISPLAY = 0x80


def displayable_spell(spell_id, names, attributes):
    return (spell_id in names and spell_id in attributes
            and not int(attributes[spell_id]['Attributes_0']) & DO_NOT_DISPLAY)


# Learned at a level (2) or from a quest of the class (4). INFERRED: a player has done those quests.
LEARNED = ('2', '4')


def is_of_class(row, class_id):
    """A row without a class mask is for each class that has the skill line."""
    mask = int(row['ClassMask'])
    return mask == 0 or bool(mask & (1 << (class_id - 1)))


def class_rows(ability, line, class_id, names, attributes):
    # INFERRED: a baseline of what the server teaches, not a native learned-spell snapshot.
    # The client gives row flag 1 no effect on the book (clean room answer 686).
    return [row for row in ability
            if row['SkillLine'] == line['ID'] and row['AcquireMethod'] in LEARNED
            and is_of_class(row, class_id)
            and displayable_spell(row['Spell'], names, attributes)]


def race_mask(row):
    low, high = (int(row[f'RaceMasks_{part}']) & 0xffffffff for part in (0, 1))
    return low | high << 32


def spell_list(ids, attributes):
    # INFERRED: Attributes_0 bit 6 is the passive attribute.
    return ', '.join(f"{'passive' if int(attributes[str(id)]['Attributes_0']) & PASSIVE else 'spell'}({id})" for id in ids)


def line(name, icon, spec_id, off_spec, spells):
    spec = f'Some({spec_id})' if spec_id is not None else 'None'
    off = spec if off_spec else 'None'
    return f'SkillLineData {{ name: {json.dumps(name)}, icon_id: {icon}, spec_id: {spec}, off_spec_id: {off}, spells: & [{spells}] }}'


def specialization_spells(rows, spec, names, attributes):
    selected = sorted((row for row in rows if row['SpecID'] == spec['ID']),
                      key=lambda row: (int(row['DisplayOrder']), int(row['ID'])))
    return list(dict.fromkeys(int(row['SpellID']) for row in selected
                              if displayable_spell(row['SpellID'], names, attributes)))


def append_class(output, arms, races, class_row, skills, abilities, specs, spec_spells, names, attributes):
    class_id = int(class_row['ID'])
    class_skill = next(row for row in skills if row['CategoryID'] == '7'
                       and row['DisplayName_lang'] == class_row['Name_lang'])
    learned = class_rows(abilities, class_skill, class_id, names, attributes)
    base = sorted({int(row['Spell']) for row in learned})
    races.update({int(row['Spell']): race_mask(row) for row in learned if race_mask(row)})
    class_name = class_row['Name_lang']
    class_line = line(class_name, class_skill['SpellIconFileID'], None, False, spell_list(base, attributes))
    class_specs = sorted((row for row in specs if row['ClassID'] == class_row['ID'] and int(row['OrderIndex']) < 4),
                         key=lambda row: int(row['OrderIndex']))
    spec_rows = [(row, specialization_spells(spec_spells, row, names, attributes)) for row in class_specs]
    for active, _ in spec_rows:
        index = int(active['OrderIndex']) + 1
        label = f'CLASS_{class_id}_SPEC_{index}'
        output.append(f'static {label}: &[SkillLineData] = & [')
        output.extend(['    NEUTRAL_GENERAL_LINE,', f'    {class_line},'])
        ordered = sorted(spec_rows, key=lambda pair: pair[0]['ID'] != active['ID'])
        for spec, ids in ordered:
            ids = [id for id in ids if id not in base]
            output.append('    ' + line(spec['Name_lang'], spec['SpellIconFileID'], spec['ID'], spec['ID'] != active['ID'], spell_list(ids, attributes)) + ',')
        output.extend(['    BLACKSMITHING_LINE,', '    MINING_LINE,', '];', ''])
        arms.append(f'    ({class_id}, {index}, {label}),')


def append_lookups(output, arms, races, levels):
    output.extend(["static CATALOGUES: &[(i32, i32, &[SkillLineData])] = &[", *arms, '];', '',
                   "pub fn class_catalogue(class_id: i32, spec_index: i32) -> Option<&'static [SkillLineData]> {",
                   '    let mut class = CATALOGUES.iter().filter(|(id, _, _)| *id == class_id);',
                   '    let first = class.next()?;',
                   '    if first.1 == spec_index { return Some(first.2); }',
                   '    Some(class.find(|(_, index, _)| *index == spec_index).unwrap_or(first).2)',
                   '}', '', 'static LEVELS: &[(u32, u32)] = &['])
    output.extend(f'    ({id}, {level}),' for id, level in sorted(levels.items(), key=lambda kv: int(kv[0])) if level > 0)
    output.extend(['];', '', 'pub(super) fn learned_level(spell_id: u32) -> Option<u32> {',
                   '    let index = LEVELS.binary_search_by_key(&spell_id, |(id, _)| *id).ok()?;',
                   '    Some(LEVELS[index].1)', '}', '',
                   '/// The bits of `ChrRaces.PlayableRaceBit`. `None`: each race has the spell.',
                   'pub(super) fn race_mask(spell_id: u32) -> Option<u64> {',
                   '    let index = RACES.binary_search_by_key(&spell_id, |(id, _)| *id).ok()?;',
                   '    Some(RACES[index].1)', '}', '', 'static RACES: &[(u32, u64)] = &['])
    output.extend(f'    ({id}, {mask}),' for id, mask in sorted(races.items()))
    output.extend(['];', ''])


def append_hidden_talents(output, talents):
    ids = [row['SpellID'] for row in talents if int(row['Attributes_0']) & DO_NOT_DISPLAY]
    output.extend(['/// A talent spell without an item in the book.',
                   'pub(super) fn is_hidden_talent(spell_id: u32) -> bool {',
                   '    HIDDEN_TALENTS.binary_search(&spell_id).is_ok()', '}', '',
                   'static HIDDEN_TALENTS: &[u32] = &['])
    output.extend(f'    {id},' for id in sorted(ids, key=int))
    output.extend(['];', ''])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--input-dir', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    d = args.input_dir
    classes, skills, abilities, specs, spec_spells = [rows(d / f'{name}.csv') for name in
        ('ChrClasses', 'SkillLine', 'SkillLineAbility', 'ChrSpecialization', 'SpecializationSpells')]
    names = {row['ID']: row['Name_lang'] for row in rows(d / 'SpellName.csv')}
    attributes = {row['SpellID']: row for row in rows(d / 'SpellMisc-class-spellbook-subset.csv')}
    # A spell has its level in one of the two columns, or the same level in both.
    levels = {row['SpellID']: max(int(row['BaseLevel']), int(row['SpellLevel']))
              for row in rows(d / 'SpellLevels-class-spellbook-subset.csv')}
    output = ['//! Generated from Retail 12.1.5.70783 DB2 rows; membership INFERRED.',
              'use super::{SkillLineData, spell, passive, NEUTRAL_GENERAL_LINE, BLACKSMITHING_LINE, MINING_LINE};', '']
    arms, races = [], {}
    for class_row in sorted(classes, key=lambda row: int(row['ID'])):
        if not 1 <= int(class_row['ID']) <= 13:
            continue
        append_class(output, arms, races, class_row, skills, abilities, specs, spec_spells, names, attributes)
    append_lookups(output, arms, races, levels)
    append_hidden_talents(output, rows(d / 'SpellMisc-class-talent-subset.csv'))
    args.output.write_text('\n'.join(output), encoding='utf-8')


if __name__ == '__main__':
    main()
