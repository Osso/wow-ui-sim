#!/usr/bin/env python3
"""Write the talent data of WoW Forever from the Trait tables of the client.

Outputs, in crates/: sim-base/src/c_api/forever_talents/{catalog,currency_sources}.rs and
sim-combat/src/c_api/forever_talents/spell_catalog.rs, the raw texts of the talent spells. Each row of the
client is in the files; the order is that of the exports.
"""

import json
import re
from pathlib import Path
from urllib.error import HTTPError

from classic_db2 import Tables, cache_argument

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "crates/sim-base/src/c_api/forever_talents"
TEXTS = ROOT / "crates/sim-combat/src/c_api/forever_talents/spell_catalog.rs"
TYPES = ("TraitCondInfo", "TraitDefInfo", "TraitEdgeInfo", "TraitEntryInfo", "TraitNodeInfo", "TraitTreeInfo")
ENTRY = {"definition_id": "TraitDefinitionID", "max_ranks": "MaxRanks", "entry_type": "NodeEntryType",
         "sub_tree_id": "TraitSubTreeID"}
DEFINITION = {"spell_id": "SpellID", "override_icon": "OverrideIcon", "overrides_spell_id": "OverridesSpellID",
              "visible_spell_id": "VisibleSpellID"}
DEFINITION_TEXTS = {"override_name": "OverrideName_lang", "override_subtext": "OverrideSubtext_lang",
                    "override_description": "OverrideDescription_lang"}
CONDITION = {"cond_type": "CondType", "tree_id": "TraitTreeID", "granted_ranks": "GrantedRanks",
             "quest_id": "QuestID", "achievement_id": "AchievementID", "spec_set_id": "SpecSetID",
             "group_id": "TraitNodeGroupID", "node_id": "TraitNodeID", "entry_id": "TraitNodeEntryID",
             "currency_id": "TraitCurrencyID", "spent_amount": "SpentAmountRequired", "flags": "Flags",
             "required_level": "RequiredLevel"}
SOURCE = {"currency": "TraitCurrencyID", "amount": "Amount", "achievement": "AchievementID",
          "player_level": "PlayerLevel", "entry": "TraitNodeEntryID", "district_set": "SuperDistrictSetID"}


def rust_text(text):
    return json.dumps(text.replace("\r\n", "\n"), ensure_ascii=False)


def rust_list(items):
    return f"&[{', '.join(map(str, items))}]"


def record(name, **fields):
    return f"{name} {{ {', '.join(f'{key}: {value}' for key, value in fields.items())} }}"


def grouped(rows, key, value):
    groups = {}
    for row in rows:
        groups.setdefault(row[key], []).append(row[value])
    return groups


def in_order(tables, table):
    return sorted(tables.rows(table), key=lambda row: int(row["_Index"]))


def node_conditions(tables):
    """The server answers 400 for a table without rows. 1.60.1.71619 has none: its only condition of a node, 50984,
    is not in TraitCond any more."""
    try:
        return tables.rows("TraitNodeXTraitCond")
    except HTTPError as error:
        if error.code != 400:
            raise
        return []


def columns(row, names):
    return {field: row[column] for field, column in names.items()}


def tree_rows(tables):
    nodes = grouped(tables.rows("TraitNode"), "TraitTreeID", "ID")
    currencies = grouped(tables.rows("TraitTreeXTraitCurrency"), "TraitTreeID", "TraitCurrencyID")
    for row in tables.rows("TraitTree"):
        tree = row["ID"]
        yield tree, record("TraitTreeInfo", id=tree, first_node_id=row["FirstTraitNodeID"], flags=row["Flags"],
                           node_ids=rust_list(nodes.get(tree, [])), currency_ids=rust_list(currencies.get(tree, [])))


def node_rows(tables):
    entries = grouped(in_order(tables, "TraitNodeXTraitNodeEntry"), "TraitNodeID", "TraitNodeEntryID")
    groups = grouped(in_order(tables, "TraitNodeGroupXTraitNode"), "TraitNodeID", "TraitNodeGroupID")
    conditions = grouped(node_conditions(tables), "TraitNodeID", "TraitCondID")
    group_conditions = grouped(tables.rows("TraitNodeGroupXTraitCond"), "TraitNodeGroupID", "TraitCondID")
    edges = {}
    for row in tables.rows("TraitEdge"):
        edge = record("TraitEdgeInfo", id=row["ID"], source_node_id=row["LeftTraitNodeID"], edge_type=row["Type"],
                      visual_style=row["VisualStyle"])
        edges.setdefault(row["RightTraitNodeID"], []).append(edge)
    for row in tables.rows("TraitNode"):
        node = row["ID"]
        own_groups = groups.get(node, [])
        yield node, record(
            "TraitNodeInfo", id=node, tree_id=row["TraitTreeID"], pos_x=row["PosX"], pos_y=row["PosY"],
            node_type=row["Type"], flags=row["Flags"], sub_tree_id=row["TraitSubTreeID"],
            entry_ids=rust_list(entries.get(node, [])), cond_ids=rust_list(conditions.get(node, [])),
            edges=rust_list(edges.get(node, [])), group_ids=rust_list(own_groups),
            group_cond_ids=rust_list(cond for group in own_groups for cond in group_conditions.get(group, [])))


def plain_rows(tables, table, name, numbers, texts=None):
    for row in tables.rows(table):
        quoted = {field: rust_text(row[column]) for field, column in (texts or {}).items()}
        yield row["ID"], record(name, id=row["ID"], **columns(row, numbers), **quoted)


def catalog(tables):
    maps = {
        "TREE": ("TraitTreeInfo", tree_rows(tables)),
        "NODE": ("TraitNodeInfo", node_rows(tables)),
        "ENTRY": ("TraitEntryInfo", plain_rows(tables, "TraitNodeEntry", "TraitEntryInfo", ENTRY)),
        "DEFINITION": ("TraitDefInfo", plain_rows(tables, "TraitDefinition", "TraitDefInfo", DEFINITION, DEFINITION_TEXTS)),
        "COND": ("TraitCondInfo", plain_rows(tables, "TraitCond", "TraitCondInfo", CONDITION)),
    }
    lines = [f"//! Generated by tools/gen_forever_talents.py from the Trait tables of {tables.build}.", "",
             "use phf::{Map, phf_map};", *(f"pub use sim_data::traits::{name};" for name in TYPES)]
    for name, (kind, rows) in maps.items():
        lines += ["", f"pub static TRAIT_{name}_DB: Map<u32, {kind}> = phf_map! {{"]
        lines += [f"    {key}u32 => {value}," for key, value in rows]
        lines.append("};")
    return "\n".join(lines) + "\n"


def currency_sources(tables):
    fields = ["currency: u32", "amount: u32", "achievement: i32", "player_level: i32", "entry: u32",
              "district_set: u32"]
    lines = [f"//! Generated by tools/gen_forever_talents.py from TraitCurrencySource of {tables.build}.", "",
             "pub struct CurrencySource {", *(f"    pub {field}," for field in fields), "}", "",
             "pub(super) const SOURCES: &[CurrencySource] = &["]
    for row in tables.rows("TraitCurrencySource"):
        values = columns(row, SOURCE)
        lines += ["    CurrencySource {", *(f"        {key}: {value}," for key, value in values.items()), "    },"]
    return "\n".join([*lines, "];"]) + "\n"


def spell_texts(tables):
    texts = tables.by_id("Spell")
    spells = sorted({int(row["SpellID"]) for row in tables.rows("TraitDefinition")})
    lines = [f"//! Generated by tools/gen_forever_talents.py: the texts of the talent spells of {tables.build}.",
             "use phf::{Map, phf_map};", "", "pub(crate) static DESCRIPTIONS: Map<u32, &str> = phf_map! {"]
    described = [spell for spell in spells if texts.get(spell, {}).get("Description_lang")]
    lines += [f"    {spell}u32 => {rust_text(texts[spell]['Description_lang'])}," for spell in described]
    return "\n".join([*lines, "};"]) + "\n"


def main():
    tables = Tables("wowforever", cache_argument(__doc__))
    for path, text in ((BASE / "catalog.rs", catalog(tables)), (BASE / "currency_sources.rs", currency_sources(tables)),
                       (TEXTS, spell_texts(tables))):
        path.write_text(text)
        print(path.relative_to(ROOT), len(re.findall("\n", text)), "lines")


if __name__ == "__main__":
    main()
