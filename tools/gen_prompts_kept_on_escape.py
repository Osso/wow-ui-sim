"""Generate data/blizzard/prompts_kept_on_escape.txt: the PTR spells for which
`C_Spell.GetConfirmationPromptHideOnEscape` gives false.

The first Apply Aura effect of a spell with the aura type 394 or 469 decides: its second misc value is not 0
(clean-room answer 646). INFERRED: the order of the effects is their index.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/prompts_kept_on_escape.txt"
APPLY_AURA = "6"
PROMPT_AURAS = ("394", "469")


def kept_spells(rows):
    first = {}
    for row in sorted(rows, key=lambda row: int(row["EffectIndex"])):
        if row["Effect"] == APPLY_AURA and row["EffectAura"] in PROMPT_AURAS:
            first.setdefault(int(row["SpellID"]), row["EffectMiscValue_1"])
    return sorted(spell for spell, value in first.items() if value != "0")


def main():
    tables = Tables("ptr", cache_argument(__doc__))
    spells = kept_spells(tables.rows("SpellEffect"))
    header = tables.header("Spells whose confirmation prompt stays open on Escape")
    OUTPUT.write_text("\n".join([*header, *map(str, spells)]) + "\n")


if __name__ == "__main__":
    main()
