#!/usr/bin/env python3
"""Project the committed Retail garrison talent CSVs to the runtime catalog."""
import csv
import hashlib
import json
import sys
from collections import defaultdict
from pathlib import Path

# Optional argument: a data/blizzard/db2/<profile-build> directory; default is Retail.
ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / (sys.argv[1] if len(sys.argv) > 1 else 'data/blizzard/db2/retail-12.1.5.70783')
BUILD = DATA.name.split('-', 1)[1]
TABLES = (
    'GarrTalentTree', 'GarrTalent', 'GarrTalentRank', 'GarrTalentCost',
    'UiTextureKit', 'GarrAbility', 'GarrAbilityCategory', 'GarrAbilityEffect',
    'GarrMechanicType', 'GarrTalentSocketProperties',
)


def rows(table):
    with (DATA / f'{table}.csv').open(newline='', encoding='utf-8') as source:
        return {int(row['ID']): row for row in csv.DictReader(source)}


def index(rows_by_id, key):
    groups = defaultdict(list)
    for row in rows_by_id.values():
        groups[int(row[key])].append(row)
    return groups


def tree(row, kits):
    return dict(title=row['Title_lang'], textureKit=kits.get(int(row['UiTextureKitID']), {}).get('KitPrefix', ''),
                isClassAgnostic=int(row['ClassID']) == 0, isThemed=bool(int(row['Flags']) & 4),
                featureType=int(row['FeatureTypeIndex']), featureSubtype=int(row['FeatureSubtypeIndex']),
                currencyID=int(row['CurrencyID']) or None, treeType=int(row['GarrTalentTreeType']),
                garrisonType=int(row['GarrTypeID']), classID=int(row['ClassID']), uiOrder=int(row['UiOrder']))


def counters(effects, mechanics):
    for effect in effects:
        mechanic = mechanics.get(int(effect['GarrMechanicTypeID']))
        if mechanic and effect['AbilityAction'] == '0':
            yield dict(name=mechanic['Name_lang'], description=mechanic['Description_lang'],
                       icon=int(mechanic['IconFileDataID']), factor=float(effect['CombatWeightBase']) / 100)


def ability(row, categories, counters):
    flags = int(row['Flags'])
    return dict(id=int(row['ID']), name=row['Name_lang'], description=row['Description_lang'],
                icon=int(row['IconFileDataID']), isTrait=bool(flags & 1), isSpecialization=False,
                temporary=False, category=categories.get(int(row['GarrAbilityCategoryID']), {}).get('Name_lang'),
                counters=list(counters), isEmptySlot=False)


def socket(row):
    return dict(socketType=int(row['GarrTalentSocketType']), socketSubtype=int(row['GarrTalentSocketSubtype']))


def rank(row, cost_rows):
    costs = [dict(currencyType=int(r['CurrencyTypesID']), currencyQuantity=int(r['CurrencyQuantity']))
             for r in cost_rows if int(r['CurrencyTypesID']) > 0 and int(r['CurrencyQuantity']) > 0]
    if not cost_rows and int(row['ResearchCostCurrencyTypesID']) > 0 and int(row['ResearchCost']) > 0:
        costs = [dict(currencyType=int(row['ResearchCostCurrencyTypesID']), currencyQuantity=int(row['ResearchCost']))]
    return dict(index=int(row['Rank']), perkSpellID=int(row['PerkSpellID']),
                duration=int(row['ResearchDurationSecs']), costs=costs,
                goldCost=sum(int(r['MoneyQuantity']) for r in cost_rows) if cost_rows else int(row['ResearchGoldCost']))


def talent(row, ranks, abilities, sockets):
    return dict(treeID=int(row['GarrTalentTreeID']), name=row['Name_lang'], description=row['Description_lang'],
                icon=int(row['IconFileDataID']), tier=int(row['Tier']), uiOrder=int(row['UiOrder']),
                type=int(row['TalentType']), prerequisiteTalentID=int(row['PrerequisiteTalentID']) or None,
                ignoreTalent=bool(int(row['Flags']) & 4), ability=abilities.get(int(row['GarrAbilityID'])),
                socketInfo=sockets.get(int(row['GarrTalentSocketPropertiesID'])), ranks=ranks)


def project(data):
    kits = data['UiTextureKit']
    trees = {key: tree(row, kits) for key, row in data['GarrTalentTree'].items()}
    effects = index(data['GarrAbilityEffect'], 'GarrAbilityID')
    abilities = {key: ability(row, data['GarrAbilityCategory'], counters(effects[key], data['GarrMechanicType']))
                 for key, row in data['GarrAbility'].items()}
    sockets = {key: socket(row) for key, row in data['GarrTalentSocketProperties'].items()}
    costs = index({key: row for key, row in data['GarrTalentCost'].items() if row['CostType'] == '0'}, 'GarrTalentRankID')
    ranks = index(data['GarrTalentRank'], 'GarrTalentID')
    talents = {key: talent(row, [rank(r, costs[int(r['ID'])]) for r in ranks[key]], abilities, sockets)
               for key, row in data['GarrTalent'].items()}
    return dict(trees=trees, talents=talents)


def write_catalog():
    data = {table: rows(table) for table in TABLES}
    output = DATA / 'garrison-talent-catalog.json'
    output.write_text(json.dumps(project(data), ensure_ascii=False, separators=(',', ':')) + '\n', encoding='utf-8')
    provenance = dict(build=BUILD, locale='enUS', projection_sha256=digest(output), sources={})
    for table, records in data.items():
        path = DATA / f'{table}.csv'
        provenance['sources'][table] = dict(url=f'https://wago.tools/db2/{table}/csv?build={BUILD}',
                                           sha256=digest(path), rows=len(records))
    (DATA / 'garrison-talent-catalog.provenance.json').write_text(json.dumps(provenance, indent=2) + '\n')


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


if __name__ == '__main__':
    write_catalog()
