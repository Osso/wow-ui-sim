#!/usr/bin/env python3
"""Project the automatic class abilities of the pinned Camelot starting fixture."""
import argparse
import csv
import hashlib
import json
from pathlib import Path

BUILD = '1.60.1.70707'
# The class-specific category-7 lines are identified by their exclusive positive
# class masks and display names in SkillLine and SkillLineAbility.
CLASS_LINES = {1: (26, 256, 257), 2: (594, 267, 184), 3: (50, 51, 163),
               4: (253, 38, 39), 5: (56, 613, 78), 7: (373, 374, 375),
               8: (6, 8, 237), 9: (354, 355, 593), 11: (134, 573, 574)}


def read_rows(path):
    with path.open(encoding='utf-8-sig', newline='') as source:
        return list(csv.DictReader(source))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def starter_ids(abilities, misc, names, class_id):
    lines = CLASS_LINES[class_id]
    mask = 1 << (class_id - 1)
    result = set()
    for row in abilities:
        spell = row['Spell']
        if (int(row['SkillLine']) in lines and int(row['ClassMask']) == mask
                and row['AcquireMethod'] == '2' and not int(row['Flags']) & 1
                and spell in misc and spell in names and not int(misc[spell]['Attributes_0']) & 0x80):
            result.add(spell)
    return sorted(result, key=int)


def emit_catalogue(output, class_id, name, icon, ids, misc):
    spells = ', '.join(f"{'passive' if int(misc[id]['Attributes_0']) & 0x40 else 'spell'}({id})" for id in ids)
    output.extend([f'static CLASS_{class_id}: &[SkillLineData] = &[', '    NEUTRAL_GENERAL_LINE,',
                   '    SkillLineData {', f'        name: {json.dumps(name)},', f'        icon_id: {icon},',
                   '        spec_id: None,', '        off_spec_id: None,', f'        spells: &[{spells}],',
                   '    },', '    BLACKSMITHING_LINE,', '    MINING_LINE,', '];', ''])


def emit_catalogues(classes, skills, abilities, names, misc):
    output = ['//! INFERRED starter membership from pinned Camelot 1.60.1.70707 rows.',
              'use super::{SkillLineData, spell, NEUTRAL_GENERAL_LINE, BLACKSMITHING_LINE, MINING_LINE};', '']
    ids_by_class = {}
    for row in classes:
        class_id = int(row['ID'])
        ids = starter_ids(abilities, misc, names, class_id)
        ids_by_class[class_id] = ids
        emit_catalogue(output, class_id, row['Name_lang'], skills[str(CLASS_LINES[class_id][0])]['SpellIconFileID'], ids, misc)
    output.extend(["pub(super) fn class_catalogue(class_id: i32) -> Option<&'static [SkillLineData]> {", '    match class_id {'])
    output.extend(f'        {id} => Some(CLASS_{id}),' for id in ids_by_class)
    output.extend(['        _ => None,', '    }', '}', ''])
    return output, sorted({spell for ids in ids_by_class.values() for spell in ids}, key=int)


def write_subset(path, rows):
    with path.open('w', newline='', encoding='utf-8') as target:
        writer = csv.DictWriter(target, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    classes = read_rows(args.input / 'ChrClasses.csv')
    skills = {r['ID']: r for r in read_rows(args.source / 'SkillLine.csv')}
    abilities = read_rows(args.input / 'SkillLineAbility.csv')
    names = {r['ID']: r['Name_lang'] for r in read_rows(args.input / 'SpellName.csv')}
    misc = {r['SpellID']: r for r in read_rows(args.input / 'SpellMisc.csv') if r['DifficultyID'] == '0'}
    levels = read_rows(args.input / 'SpellLevels.csv')
    output, ids = emit_catalogues(classes, skills, abilities, names, misc)
    output.extend(["pub(super) fn metadata(spell_id: u32) -> Option<(&'static str, u32)> {", '    match spell_id {'])
    output.extend(f'        {id} => Some(({json.dumps(names[id])}, {misc[id]["SpellIconFileDataID"]})),' for id in ids)
    output.extend(['        _ => None,', '    }', '}', ''])
    args.output.write_text('\n'.join(output), encoding='utf-8')
    for name, subset in [('SpellName', [{'ID': id, 'Name_lang': names[id]} for id in ids]),
                         ('SpellMisc', [misc[id] for id in ids]),
                         ('SpellLevels', [r for r in levels if r['SpellID'] in ids])]:
        write_subset(args.source / f'{name}-starter-spellbook-subset.csv', subset)
    sources = {}
    for name in ['ChrClasses', 'SkillLineAbility', 'SpellName', 'SpellMisc', 'SpellLevels']:
        sources[name] = {'url': f'https://wago.tools/db2/{name}/csv?build={BUILD}', 'sha256': digest(args.input / f'{name}.csv')}
    sources['SkillLine'] = {'url': f'https://wago.tools/db2/SkillLine/csv?build={BUILD}', 'sha256': digest(args.source / 'SkillLine.csv')}
    (args.source / 'starter-spellbook-provenance.json').write_text(json.dumps({'build': BUILD, 'sources': sources,
        'policy': 'INFERRED: exclusive class mask, automatic acquisition 2, category-7 class lines and displayable flags. Starter fixture only; trainer and learned rank progression are not modeled. SpellLevels subset records level evidence.'}, indent=2)+'\n')

if __name__ == '__main__':
    main()
