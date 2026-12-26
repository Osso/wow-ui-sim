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


def class_spells(ability, line, class_id, names, attributes):
    # INFERRED: automatic acquisition, class mask, and non-hidden rows are
    # a baseline skill-line projection, not a native learned-spell snapshot.
    return sorted({int(row['Spell']) for row in ability
                   if row['SkillLine'] == line['ID'] and row['AcquireMethod'] == '2'
                   and int(row['ClassMask']) & (1 << (class_id - 1))
                   and not (int(row['Flags']) & 1)
                   and displayable_spell(row['Spell'], names, attributes)})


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


def append_class(output, arms, class_row, skills, abilities, specs, spec_spells, names, attributes):
    class_id = int(class_row['ID'])
    class_skill = next(row for row in skills if row['CategoryID'] == '7'
                       and row['DisplayName_lang'] == class_row['Name_lang'])
    base = class_spells(abilities, class_skill, class_id, names, attributes)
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


def record(id, row, names, subtexts, targets):
    fields = [json.dumps(names[id], ensure_ascii=False), json.dumps(subtexts.get(id, ''), ensure_ascii=False),
              row['SpellIconFileDataID'], row['SchoolMask'], targets.get(id, '0'), row['Attributes_9']]
    return f"    ({id}, record({', '.join(fields)})),"


def append_records(output, names, attributes, subtexts, targets):
    output.extend([
        'const fn record(name: &\'static str, subtext: &\'static str, icon_file_data_id: u32, school_mask: u32, '
        'implicit_target: u8, attributes_9: u32) -> SpellInfo {',
        '    SpellInfo { name, subtext, icon_file_data_id, school_mask, implicit_target, '
        'attributes_9: Some(attributes_9) }',
        '}', '', 'static RECORDS: &[(u32, SpellInfo)] = &['])
    output.extend(record(id, row, names, subtexts, targets)
                  for id, row in sorted(attributes.items(), key=lambda kv: int(kv[0])))
    output.extend(['];', '', '/// The record of a spell of a class skill line or a specialization.',
                   'pub(super) fn spell_record(spell_id: u32) -> Option<&\'static SpellInfo> {',
                   '    let index = RECORDS.binary_search_by_key(&spell_id, |(id, _)| *id).ok()?;',
                   '    Some(&RECORDS[index].1)', '}', ''])


def append_lookups(output, arms, levels):
    output.extend(["static CATALOGUES: &[(i32, i32, &[SkillLineData])] = &[", *arms, '];', '',
                   "pub(super) fn class_catalogue(class_id: i32, spec_index: i32) -> Option<&'static [SkillLineData]> {",
                   '    let mut class = CATALOGUES.iter().filter(|(id, _, _)| *id == class_id);',
                   '    let first = class.next()?;',
                   '    if first.1 == spec_index { return Some(first.2); }',
                   '    Some(class.find(|(_, index, _)| *index == spec_index).unwrap_or(first).2)',
                   '}', '', 'static LEVELS: &[(u32, u32)] = &['])
    output.extend(f'    ({id}, {level}),' for id, level in sorted(levels.items(), key=lambda kv: int(kv[0])) if level > 0)
    output.extend(['];', '', 'pub(super) fn learned_level(spell_id: u32) -> Option<u32> {',
                   '    let index = LEVELS.binary_search_by_key(&spell_id, |(id, _)| *id).ok()?;',
                   '    Some(LEVELS[index].1)', '}', ''])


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
    levels = {row['SpellID']: int(row['BaseLevel']) for row in rows(d / 'SpellLevels-class-spellbook-subset.csv')}
    subtexts = {row['ID']: row['NameSubtext_lang'] for row in rows(d / 'Spell-class-spellbook-subset.csv')}
    targets = {row['SpellID']: row['ImplicitTarget_0'] for row in rows(d / 'SpellEffect-class-spellbook-subset.csv')}
    output = ['//! Generated from Retail 12.1.5.70783 DB2 rows; membership INFERRED.',
              'use super::{SkillLineData, spell, passive, NEUTRAL_GENERAL_LINE, BLACKSMITHING_LINE, MINING_LINE};',
              'use crate::spells::SpellInfo;', '']
    arms = []
    for class_row in sorted(classes, key=lambda row: int(row['ID'])):
        if not 1 <= int(class_row['ID']) <= 13 or class_row['ID'] == '2':
            continue
        append_class(output, arms, class_row, skills, abilities, specs, spec_spells, names, attributes)
    append_lookups(output, arms, levels)
    append_records(output, names, attributes, subtexts, targets)
    args.output.write_text('\n'.join(output), encoding='utf-8')


if __name__ == '__main__':
    main()
